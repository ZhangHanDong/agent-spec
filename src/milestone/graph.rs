use super::Result;
use super::evidence::{self, View};
use super::spec::Milestone;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Serialize)]
struct Node {
    label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    state: Option<&'static str>,
}

#[derive(Serialize, Default)]
pub struct Graph {
    nodes: Vec<Node>,
    edges: Vec<(usize, usize, &'static str)>,
}

impl Graph {
    fn node(&mut self, label: String, state: Option<&'static str>) -> usize {
        self.nodes.push(Node {
            label,
            state,
            source: None,
        });
        self.nodes.len() - 1
    }

    fn child(&mut self, parent: usize, label: String, relation: &'static str) {
        let child = self.node(label, None);
        self.edges.push((parent, child, relation));
    }

    pub fn mermaid(&self, lang: super::Language) -> String {
        let mut out = String::from("flowchart LR\n");
        for (index, node) in self.nodes.iter().enumerate() {
            let label = node
                .label
                .chars()
                .take(64)
                .map(|c| match c {
                    '"' => '”',
                    '<' => '‹',
                    '>' => '›',
                    '&' => '＆',
                    '#' => '＃',
                    '`' => '’',
                    '\\' => '／',
                    '%' => '％',
                    c if c.is_control() => ' ',
                    c => c,
                })
                .collect::<String>();
            let more = if node.label.chars().count() > 64 {
                "…"
            } else {
                ""
            };
            let state = node
                .state
                .map(|s| format!("{}｜", lang.label(s)))
                .unwrap_or_default();
            out.push_str(&format!("    N{index}[\"{state}{label}{more}\"]\n"));
            let style = match node.state {
                Some("verified" | "pass") => Some("fill:#EAF8F1,stroke:#348265,color:#124B3D"),
                Some("failed" | "fail") => Some("fill:#FFF0EC,stroke:#B64832,color:#742716"),
                Some("reviewed") => Some("fill:#EDF5FF,stroke:#477BB0,color:#244C78"),
                Some(_) => Some("fill:#FFF7DF,stroke:#AF771C,color:#754812"),
                None if index == 0 => Some("fill:#EAF1FF,stroke:#506DA7,color:#183465"),
                None => None,
            };
            if let Some(style) = style {
                out.push_str(&format!("    style N{index} {style}\n"));
            }
        }
        for (from, to, relation) in &self.edges {
            let arrow = if *relation == "evidence" {
                "-.->"
            } else {
                "-->"
            };
            out.push_str(&format!("    N{from} {arrow} N{to}\n"));
        }
        out
    }
}

pub fn tasks(view: &View<'_>) -> Graph {
    let mut graph = Graph::default();
    let parent = graph.node(view.title.to_owned(), Some(view.state));
    for item in &view.items {
        let child = graph.node(item.text.clone(), Some(item.verdict.label()));
        graph.edges.push((parent, child, "acceptance"));
    }
    graph
}

pub fn architecture(root: &Path, entry: Option<&Path>, spec: Option<&Milestone>) -> Result<Graph> {
    let mut graph = Graph::default();
    if let Some(spec) = spec {
        let view = evidence::read(root, spec, false)?;
        let parent = graph.node(view.title.to_owned(), Some(view.state));
        let files = view
            .items
            .iter()
            .filter_map(|i| i.source.as_deref())
            .collect::<BTreeSet<_>>();
        if files.is_empty() {
            graph.child(parent, "No current test evidence".into(), "evidence");
        }
        for file in files {
            graph.child(parent, file.into(), "evidence");
        }
    }
    modules(root, entry, &mut graph, false)?;
    Ok(graph)
}

/// Keep the small CLI diagram intact. The dashboard also shows explicit
/// sibling imports inside each directly declared module.
pub fn dependencies(root: &Path, entry: Option<&Path>) -> Result<Option<Graph>> {
    let mut graph = Graph::default();
    modules(root, entry, &mut graph, true)?;
    Ok((!graph.nodes.is_empty()).then_some(graph))
}

fn modules(root: &Path, entry: Option<&Path>, graph: &mut Graph, imports: bool) -> Result<()> {
    let entries = match entry {
        Some(file) => vec![file],
        None => [Path::new("src/lib.rs"), Path::new("src/main.rs")]
            .into_iter()
            .filter(|p| root.join(p).is_file())
            .collect(),
    };
    if entries.is_empty() && !imports {
        return Err("no Rust entry file. Use --entry <relative.rs>".into());
    }
    for relative in entries {
        let path = root.join(relative).canonicalize()?;
        if (imports && path != root.join(relative))
            || !path.is_file()
            || relative.is_absolute()
            || !path.starts_with(root)
            || path.extension().is_none_or(|e| e != "rs")
        {
            return Err("expected a Rust entry file inside the project".into());
        }
        let file = syn::parse_file(&std::fs::read_to_string(&path)?)
            .map_err(|e| format!("{}: {e}", relative.display()))?;
        let parent = graph.node(relative.display().to_string(), None);
        let modules: BTreeMap<_, _> = file
            .items
            .iter()
            .filter_map(|item| match item {
                syn::Item::Mod(m) => Some((m.ident.to_string(), m)),
                _ => None,
            })
            .collect();
        let limit = if imports { 128 } else { 12 };
        let mut indices = BTreeMap::new();
        for name in modules.keys().take(limit) {
            let index = graph.node(name.clone(), None);
            graph.edges.push((parent, index, "declares"));
            indices.insert(name.as_str(), index);
        }
        if modules.len() > limit {
            graph.child(
                parent,
                format!("… {} more modules", modules.len() - limit),
                "omitted",
            );
        }
        if imports {
            for (&name, &from) in &indices {
                let module = modules[name];
                let items = if let Some((_, items)) = &module.content {
                    graph.nodes[from].source = Some(relative.display().to_string());
                    items
                } else {
                    if module.attrs.iter().any(|attr| attr.path().is_ident("path")) {
                        continue;
                    }
                    let dir = relative.parent().unwrap_or(Path::new(""));
                    let Some(file) = [
                        dir.join(format!("{name}.rs")),
                        dir.join(name).join("mod.rs"),
                    ]
                    .into_iter()
                    .find(|f| root.join(f).is_file()) else {
                        continue;
                    };
                    let full = root.join(&file);
                    if full.canonicalize()? != full {
                        continue;
                    }
                    graph.nodes[from].source = Some(file.display().to_string());
                    &syn::parse_file(&std::fs::read_to_string(&full)?)
                        .map_err(|e| format!("{}: {e}", file.display()))?
                        .items
                };
                let mut used = BTreeSet::new();
                for item in items {
                    if let syn::Item::Use(u) = item {
                        imported(&u.tree, false, &mut used);
                    }
                }
                for dependency in used {
                    if let Some(&to) = indices.get(dependency.as_str())
                        && to != from
                    {
                        graph.edges.push((from, to, "imports"));
                    }
                }
            }
        }
    }
    Ok(())
}

// Resolve only use crate::sibling and use super::{sibling, ...} at this level.
// Bare names can be external crates. Globs and macro expansion are not inferred.
fn imported(tree: &syn::UseTree, rooted: bool, names: &mut BTreeSet<String>) {
    use syn::UseTree;
    match tree {
        UseTree::Group(group) => {
            for item in &group.items {
                imported(item, rooted, names);
            }
        }
        UseTree::Path(p) if !rooted && (p.ident == "crate" || p.ident == "super") => {
            imported(&p.tree, true, names)
        }
        UseTree::Path(p) if rooted => {
            names.insert(p.ident.to_string());
        }
        UseTree::Name(n) if rooted => {
            names.insert(n.ident.to_string());
        }
        UseTree::Rename(n) if rooted => {
            names.insert(n.ident.to_string());
        }
        _ => {}
    }
}
