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

// A local report can only populate the AEL view. Keep the projection aligned
// with assurance.rs and discard unrecognized properties before re-export.
function readAssurance(path, input, zh) {
  function require(ok) {
    if (!ok) throw new Error(zh ? "需要完整的 AEL 保障报告或 ael-delivery/1 文件。"
      : "Expected a complete AEL assurance report or ael-delivery/1 file.");
  }
  const str = x => { require(typeof x === "string"); return x; };
  const bool = x => { require(typeof x === "boolean"); return x; };
  const count = x => { require(Number.isSafeInteger(x) && x >= 0); return x; };
  const list = (arr, fn) => { require(Array.isArray(arr)); return arr.map(fn); };
  const status = x => {
    require(["verified_within_scope","partially_verified","refuted","unverified","inconclusive","conflicting_evidence"].includes(x));
    return x;
  };
  const report = {path, context_match:null, selected_claims:[]};
  if (Object.hasOwn(input,"format")) {
    require(input.format === "ael-delivery/1" && input.task && input.report?.assurance &&
      input.task.revision === input.report.assurance.revision);
    report.selected_claims = list(input.task.claims,str);
    require(report.selected_claims.length && new Set(report.selected_claims).size === report.selected_claims.length);
    input = input.report;
  }
  report.status = str(input.status);
  report.diagnostics = list(input.diagnostics ?? [],d => ({message:str(d.message)}));
  const a = input.assurance;
  if (a == null) {
    require(input.status === "readonly_spec_blocked" || input.status === "evaluated" && report.diagnostics.length);
    return {...report,assurance:null};
  }
  require(input.status === "evaluated" && str(a.revision).trim() && a.coverage);
  const coverage = {undeclared_claims:count(a.coverage.undeclared_claims ?? 0)};
  for (const key of ["claims","obligations","scopes","evaluated_scopes","supported_scopes",
    "refuted_scopes","conflicting_scopes","critical_gaps","stale_records"]) coverage[key] = count(a.coverage[key]);
  const observations = list(a.observations, o => {
    const r = o.record, record = {};
    for (const k of ["claim","obligation","scope","method","verifier","result","producer"]) record[k] = str(r[k]);
    for (const k of ["artifact","reviewer"]) if (r[k] != null) record[k] = str(r[k]);
    if (r.mutations) record.mutations = Object.fromEntries(Object.entries(r.mutations).map(([k,v]) => [k,str(v)]));
    return {revision:str(o.revision),validity:str(o.validity),record};
  });
  const claims = list(a.claims, c => ({
    claim:str(c.claim), statement:str(c.statement), critical:bool(c.critical), status:status(c.status),
    assumptions:list(c.assumptions ?? [],str), challenged_assumptions:list(c.challenged_assumptions ?? [],str),
    declared_gaps:list(c.declared_gaps ?? [],str),
    obligations:list(c.obligations, o => ({
      id:str(o.id), property:str(o.property), critical:bool(o.critical), status:status(o.status),
      scopes:list(o.scopes, s => ({
        scope:str(s.scope),status:status(s.status),
        checks:list(s.checks, check => ({
          method:str(check.method), verifier:str(check.verifier), status:status(check.status),
          argument:str(check.argument ?? ""), independent_review:bool(check.independent_review ?? false),
          mutations:list(check.mutations ?? [],str),gaps:list(check.gaps,str),
          observations:list(check.observations, index => {
            const record = observations[count(index)]?.record;
            require(record && record.claim === c.claim && record.obligation === o.id && record.scope === s.scope &&
              record.verifier === check.verifier && record.method === check.method);
            return index;
          })
        }))
      }))
    }))
  }));
  const keys = new Set(claims.map(c => c.claim));
  const obligations = claims.flatMap(c => c.obligations);
  require(keys.size === claims.length && keys.size === coverage.claims &&
    obligations.length === coverage.obligations && obligations.flatMap(o => o.scopes).length === coverage.scopes &&
    coverage.supported_scopes <= coverage.evaluated_scopes && coverage.evaluated_scopes <= coverage.scopes &&
    report.selected_claims.every(id => keys.has(id)));
  report.assurance = {revision:a.revision,context:a.context == null ? null : str(a.context),
    require_complete:bool(a.require_complete), passed:bool(a.passed),coverage,claims,observations};
  return report;
}
