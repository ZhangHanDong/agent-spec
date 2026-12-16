//! Start at Cargo's actual test targets and follow declared Rust modules.
//! A matching filename or a test with the same leaf name is insufficient.
use super::Result;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Target {
    Lib,
    Bin(String),
    Integration(String),
}

pub struct Binding {
    pub target: Target,
    pub name: String,
    pub file: String,
    pub ambiguous: bool,
}

pub type Bindings = BTreeMap<String, Vec<Binding>>;

pub enum Selection {
    Marker(String),
    /// Index tests in selected files by exact file and libtest name.
    Symbols,
}

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}
#[derive(Deserialize)]
struct Package {
    manifest_path: PathBuf,
    targets: Vec<CargoTarget>,
}
#[derive(Deserialize)]
struct CargoTarget {
    name: String,
    kind: Vec<String>,
    src_path: PathBuf,
    test: bool,
}

pub fn resolve(root: &Path, selection: Selection, marked: &BTreeSet<PathBuf>) -> Result<Bindings> {
    let mut found = Bindings::new();
    if marked.is_empty() {
        return Ok(found);
    }
    let output = Command::new("cargo")
        .current_dir(root)
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--manifest-path",
            "Cargo.toml",
        ])
        .output()?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )
        .into());
    }
    let metadata: Metadata = serde_json::from_slice(&output.stdout)?;
    let package = metadata
        .packages
        .into_iter()
        .find(|p| p.manifest_path == root.join("Cargo.toml"))
        .ok_or("--code must point to a Cargo package")?;
    for t in package.targets.into_iter().filter(|t| t.test) {
        let target = match t.kind.first().map(String::as_str) {
            Some("lib" | "rlib" | "cdylib" | "staticlib" | "dylib" | "proc-macro") => Target::Lib,
            Some("bin") => Target::Bin(t.name),
            Some("test") => Target::Integration(t.name),
            _ => continue,
        };
        let Ok(entry) = t.src_path.strip_prefix(root) else {
            continue;
        };
        let Some(dir) = entry.parent() else { continue };
        let mut walk = Modules {
            root,
            marked,
            selection: &selection,
            declarations: BTreeMap::new(),
            annotated: vec![],
        };
        walk.file(entry, dir, "")?;
        for (key, name, file) in walk.annotated {
            found.entry(key).or_default().push(Binding {
                target: target.clone(),
                ambiguous: walk.declarations[&name] > 1,
                name,
                file,
            });
        }
    }
    Ok(found)
}

struct Modules<'a> {
    root: &'a Path,
    marked: &'a BTreeSet<PathBuf>,
    selection: &'a Selection,
    declarations: BTreeMap<String, usize>,
    annotated: Vec<(String, String, String)>,
}

impl Modules<'_> {
    fn file(&mut self, path: &Path, dir: &Path, module: &str) -> Result<()> {
        if !self.marked.contains(path) && !self.marked.iter().any(|p| p.starts_with(dir)) {
            return Ok(());
        }
        let file = self.root.join(path);
        if !file.is_file() || file.canonicalize()? != file {
            return Ok(());
        }
        let mut source = std::fs::read_to_string(&file)?;
        // Let syn associate the marker with the exact function. Examples in
        // strings or block comments stay inert.
        if let Selection::Marker(prefix) = self.selection {
            let raw = std::mem::take(&mut source);
            for line in raw.lines() {
                if line
                    .trim_start()
                    .strip_prefix("// ")
                    .is_some_and(|s| s.starts_with(prefix))
                {
                    source.push('/');
                    source.push_str(line.trim_start());
                } else {
                    source.push_str(line);
                }
                source.push('\n');
            }
        }
        let parsed = syn::parse_file(&source).map_err(|e| format!("{}: {e}", path.display()))?;
        self.items(&parsed.items, path, dir, module)
    }

    fn items(&mut self, items: &[syn::Item], path: &Path, dir: &Path, module: &str) -> Result<()> {
        for item in items {
            match item {
                syn::Item::Mod(m) => {
                    let child = dir.join(m.ident.to_string());
                    let prefix = format!("{module}{}::", m.ident);
                    if let Some((_, inline)) = &m.content {
                        self.items(inline, path, &child, &prefix)?;
                    } else if !m
                        .attrs
                        .iter()
                        .any(|a| a.path().is_ident("path") || a.path().is_ident("cfg_attr"))
                    {
                        let flat = child.with_extension("rs");
                        let file = if self.root.join(&flat).is_file() {
                            flat
                        } else {
                            child.join("mod.rs")
                        };
                        self.file(&file, &child, &prefix)?;
                    }
                }
                syn::Item::Fn(f) => {
                    // libtest reports the name, not which cfg branch supplied it.
                    // Include unmarked declarations when checking uniqueness.
                    let name = format!("{module}{}", f.sig.ident);
                    *self.declarations.entry(name.clone()).or_default() += 1;
                    if !f
                        .attrs
                        .iter()
                        .any(|a| a.path().segments.last().is_some_and(|s| s.ident == "test"))
                    {
                        continue;
                    }
                    let file = path.to_string_lossy().replace('\\', "/");
                    let Selection::Marker(prefix) = self.selection else {
                        if self.marked.contains(path) {
                            self.annotated.push((format!("{file}#{name}"), name, file));
                        }
                        continue;
                    };
                    for attr in &f.attrs {
                        if attr.path().is_ident("doc")
                            && let syn::Meta::NameValue(value) = &attr.meta
                            && let syn::Expr::Lit(expr) = &value.value
                            && let syn::Lit::Str(text) = &expr.lit
                            && let Some(key) = text.value().trim().strip_prefix(prefix)
                        {
                            self.annotated.push((
                                key.trim().to_owned(),
                                name.clone(),
                                file.clone(),
                            ));
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}
