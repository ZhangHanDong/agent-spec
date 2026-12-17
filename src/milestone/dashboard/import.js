// Browser-only import accepts plain task lists, never receipts or CLI verdicts.
// The UI tests compare both import paths on the same input.
function readChecklist(name, source, zh) {
  const invalid = () => {
    throw new Error(zh ? "请提供 Markdown 复选框或含 title、tasks 的 JSON 清单。"
      : "Expected Markdown checkboxes or a JSON list with title and tasks.");
  };
  if (/\.json$/i.test(name)) {
    let feed;
    try { feed = JSON.parse(source); } catch { invalid(); }
    const fields = (x, keys) => x && typeof x === "object" && Object.keys(x).every(k => keys.includes(k));
    const text = x => typeof x === "string" && x.trim() !== "";
    if (!fields(feed, ["title","tasks","modules"]) || !text(feed.title) || !Array.isArray(feed.tasks)) invalid();
    const ids = new Set();
    const items = feed.tasks.map(task => {
      if (!fields(task, ["id","text","status","detail","source","test"]) || !text(task.text)
          || !["todo","in_progress","blocked","done","review","accepted"].includes(task.status)) invalid();
      const row = {text:task.text, status:task.status};
      if (task.id != null) {
        if (!text(task.id) || ids.has(task.id)) invalid();
        ids.add(task.id);
        row.id = task.id;
      }
      for (const k of ["detail","source","test"]) {
        if (task[k] != null) {
          if (typeof task[k] !== "string") invalid();
          row[k] = task[k];
        }
      }
      return row;
    });
    const group = {path:name, kind:"json", title:feed.title, items};
    if ("modules" in feed) {
      if (!Array.isArray(feed.modules)) invalid();
      const names = new Set(feed.modules.map(m => m?.name));
      if (names.size !== feed.modules.length) invalid();
      const modules = feed.modules.map(m => {
        if (!fields(m, ["name","depends_on"]) || !text(m.name)) invalid();
        const deps = "depends_on" in m ? m.depends_on : [];
        if (!Array.isArray(deps) || !deps.every(name => names.has(name))) invalid();
        return {name:m.name, depends_on:deps};
      });
      if (modules.length) group.modules = modules;
    }
    return group;
  }
  if (!/\.md$/i.test(name)) invalid();
  const items = [];
  let title, section, fence, comment = false;
  const marks = {" ":"todo", x:"done", X:"done", "-":"in_progress", "~":"in_progress", "!":"blocked", "?":"review"};
  for (const [index, raw] of source.split(/\r?\n/).entries()) {
    const line = raw.trim();
    if (fence) {
      if (line.startsWith(fence) && [...line].every(c => c === fence[0])) fence = null;
      continue;
    }
    if (comment || line.startsWith("<!--")) {
      comment = !line.includes("-->");
      continue;
    }
    fence = line.match(/^(`{3,}|~{3,})/)?.[0];
    if (fence) continue;
    if (/^## (Acceptance|验收|验收标准)$/.test(line) && /^## (Goal|目标)\s*$/m.test(source)) {
      throw new Error(zh ? "请在项目目录运行 agent-spec status --dashboard 读取里程碑和验收依据。"
        : "Run agent-spec status --dashboard in the project to read a milestone and its evidence.");
    }
    if (line.startsWith("# ")) {
      title ??= line.slice(2).trim();
      section = null;
    } else if (line.startsWith("##")) {
      section = line.replace(/^#+\s*/, "");
    } else {
      const match = line.match(/^(?:[-*+]|\d+[.)])\s+\[([ xX~!?-])\]\*?\s+(.+)$/);
      if (!match) continue;
      const [, mark, text] = match;
      const status = mark === " " && text.startsWith("[BLOCKED]") ? "blocked"
        : marks[mark] === "done" && text.startsWith("[ACCEPTED]") ? "accepted" : marks[mark];
      items.push({text, status, line:index + 1, ...(section ? {section} : {})});
    }
  }
  if (!items.length) invalid();
  return {kind:"markdown", path:name, title:title || (/^tasks\.md$/i.test(name) ? name : name.slice(0,-3)), items};
}
