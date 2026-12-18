// Reports are independent evaluations. Never average coverage across revisions,
// treat a local file as a receipt, or follow a verifier or artifact path.
const aelText = JSON.parse(document.getElementById("ael-text").textContent);

// Obligation identifiers are local to their claim. A rule may change without a
// rename, so never reuse an explanation for a different property.
function obligationText(claim, obligation) {
  return aelText.rules.find(r => r.claim === claim.claim && r.id === obligation.id &&
    r.property === obligation.property);
}

function renderAssurance({box, select, projects, filter, query, t, el, span, icon}) {
  const translation = text => Object.hasOwn(aelText.zh,text) ? aelText.zh[text] : text;
  const authored = text => t(text,translation(text));
  const stateLabels = {
    verified_within_scope:["Verified in scope","范围内已验证"],
    partially_verified:["Partially verified","部分验证"],
    unverified:["Unverified","尚未验证"],
    inconclusive:["Inconclusive","证据不足"],
    refuted:["Refuted","发现反例"],
    conflicting_evidence:["Conflicting evidence","证据冲突"]
  };
  const gapLabels = {
    missing_evidence:["Missing evidence","缺少证据"],
    independent_review_required:["Independent review required","需要独立复核"],
    mutation_not_killed:["Mutation not killed","未证明能识别变异"],
    mutation_survived:["Mutation survived","变异存活"],
    challenged_assumption:["Challenged assumption","假设受到质疑"]
  };
  const methodLabels = {
    unit_test:["Rust unit test","Rust 单元测试"], integration_test:["Rust integration test","Rust 集成测试"],
    cargo_test:["Cargo test","Cargo 测试"], tlc:["TLA+ · TLC model check","TLA+ · TLC 模型检查"],
    lean4:["Lean 4 proof","Lean 4 证明"]
  };
  const localize = labels => Object.fromEntries(Object.entries(labels).map(([key,pair]) => [key,t(...pair)]));
  const states = localize(stateLabels), gaps = localize(gapLabels), methods = localize(methodLabels);
  const results = {supports:t("Supports","支持"),refutes:t("Refutes","反驳"),inconclusive:states.inconclusive};
  const mutations = {killed:t("Killed","已识别"),survived:t("Survived","存活"),inconclusive:states.inconclusive};
  const filters = {all:t("All claims","全部主张"), attention:t("Needs attention","需关注"),
    stale:t("Stale evidence","证据过期"),missing_evidence:gaps.missing_evidence,...states};
  select.replaceChildren();
  for (const [key,title] of Object.entries(filters)) {
    const item = el("option","",title);
    item.value = key;
    select.append(item);
  }
  select.value = filter;
  select.classList.toggle("filtered", filter !== "all");
  const label = (table,key) => Object.hasOwn(table,key) ? table[key] : key;
  const tag = (status, stale) => span("badge " + (stale ? "todo" :
    status === "verified_within_scope" ? "complete" : status === "partially_verified" ? "active" : "attention"),
    label(states,status));
  function code(text) {
    const node = el("code","");
    node.translate = false;
    // Prefer a line break at a path or identifier boundary. Keep copied text intact.
    for (const part of text.split(/(?<=[/#_])/)) {
      if (node.childNodes.length) node.append(document.createElement("wbr"));
      node.append(part);
    }
    return node;
  }
  const critical = () => span("ael-critical", t("Critical","关键"));
  const metric = (title,value,warn) => el("div", "ael-metric" + (warn ? " alert" : ""),
    span("muted",title),el("strong","",value));
  const details = (cls, title, body, open = false) => {
    const block = el("details",cls,el("summary","",icon("right"),...title),body);
    block.open = open;
    return block;
  };
  const needle = query.trim().toLowerCase();
  function matches(claim, report) {
    const checks = claim.obligations.flatMap(o => o.scopes.flatMap(s => s.checks));
    const evidence = checks.flatMap(c => c.observations.map(i => report.assurance.observations[i]));
    const stale = report.context_match === false || evidence.some(o => o.validity === "stale");
    if (filter === "attention" && !stale && claim.status === "verified_within_scope") return false;
    if (filter === "stale" && !stale) return false;
    if (filter === "missing_evidence" && !checks.some(c => c.gaps.includes(filter))) return false;
    if (Object.hasOwn(states,filter) && filter !== claim.status) return false;
    // Search both languages so switching the interface keeps the same results.
    return !needle || [report.path,report.assurance.revision,...stateLabels[claim.status],JSON.stringify(claim),
      translation(claim.statement),...claim.obligations.flatMap(o => {
        const rule = obligationText(claim,o);
        return rule ? [rule.zh,rule.en,rule.detail_zh,rule.detail_en] : [];
      }),
      ...checks.flatMap(c => [translation(c.argument || ""),...stateLabels[c.status],
        ...[label(methodLabels,c.method),...c.gaps.map(k => label(gapLabels,k))].flat()]),
      ...evidence.map(o => JSON.stringify(o.record))].some(text => text.toLowerCase().includes(needle));
  }
  function observation({record:r, validity, revision}) {
    const current = validity === "current";
    const line = el("div","ael-observation",
      span("ael-result " + (!current ? "todo" : r.result === "supports" ? "complete" : "attention"),
        icon(!current ? "time" : r.result === "supports" ? "complete" : "attention"),
        current ? label(results,r.result) : t("Stale","已过期") + " · " + label(results,r.result)),
      code(r.producer));
    if (r.reviewer) line.append(span("muted",t("Reviewer: ","复核人 ")+r.reviewer));
    if (!current) line.append(code(revision));
    for (const [key,value] of Object.entries(r.mutations || {})) {
      line.append(span("ael-mutation",key+" · "+label(mutations,value)));
    }
    if (r.artifact) line.append(code(r.artifact));
    return line;
  }
  function checkRow(check, run, stale) {
    const body = el("div","ael-check-body");
    if (check.argument) body.append(el("p","",authored(check.argument)));
    if (check.independent_review) body.append(el("p","muted",gaps.independent_review_required));
    if (check.mutations.length) body.append(el("p","muted",
      t("Required mutations · ","要求识别变异 · ") + check.mutations.join(", ")));
    for (const i of check.observations) body.append(observation(run.observations[i]));
    if (!check.observations.length) body.append(el("p","muted",t("No observations","尚无观测记录")));
    const summary = [span("ael-method",label(methods,check.method)),code(check.verifier),tag(check.status,stale)];
    if (check.gaps.length) summary.push(span("ael-gaps",
      check.gaps.map(g => label(gaps,g)).join(" · ")));
    return details("ael-check",summary,body,check.status !== "verified_within_scope" || !!needle);
  }
  function claimBlock(claim, report, first) {
    const stale = report.context_match === false;
    const summary = [el("div","ael-statement",el("h3","",authored(claim.statement)),code(claim.claim))];
    if (report.selected_claims.includes(claim.claim)) summary.push(span("ael-selected",t("Delivery","交付项")));
    if (claim.critical) summary.push(critical());
    summary.push(tag(claim.status,stale));
    const body = el("div","ael-claim-body");
    if (!claim.obligations.length) body.append(el("p","muted",t("No declared obligations","未声明验证义务")));
    for (const reason of claim.declared_gaps) body.append(el("p","ael-alert",reason));
    if (claim.assumptions.length) body.append(el("p","muted",
      t("Assumptions · ","假设 · ")+claim.assumptions.join(", ")));
    if (claim.challenged_assumptions.length) body.append(el("p","ael-alert",
      gaps.challenged_assumption+" · "+claim.challenged_assumptions.join(", ")));
    const original = el("div","ael-original-body",el("p","",code(claim.claim),claim.statement));
    original.translate = false;
    for (const o of claim.obligations) {
      const rule = obligationText(claim,o);
      const title = rule ? t(rule.en,rule.zh) : o.property.trim() || t("No rule description","未提供规则说明");
      const block = el("section","ael-obligation",el("div","ael-row",
        el("h4","",title),span("ael-rule-id",t("Obligation","验证义务"),code(o.id)),
        o.critical ? critical() : null,span("flex"),tag(o.status,stale)));
      if (rule) block.append(el("p","ael-explanation",t(rule.detail_en,rule.detail_zh)));
      original.append(el("p","",code(o.id),o.property));
      for (const scope of o.scopes) {
        block.append(el("div","ael-scope",span("muted",t("Scope","场景")),code(scope.scope),icon("right"),
          span("muted",states[scope.status])));
        for (const check of scope.checks) {
          block.append(checkRow(check,report.assurance,stale));
          if (check.argument) original.append(el("p","",code(check.method),check.argument));
        }
      }
      body.append(block);
    }
    body.append(details("ael-original",[span("",t("Original report text","查看报告原文"))],original));
    return details("ael-claim",summary,body,first || !!needle || claim.status !== "verified_within_scope");
  }

  function reportCard(name, report) {
    const run = report.assurance, stale = report.context_match === false;
    const verdict = !run ? t("Evaluation blocked","验证受阻") : stale ? t("Inputs changed","输入已变化")
      : run.passed ? t("AEL passed","AEL 通过") : t("AEL did not pass","AEL 未通过");
    const ok = !stale && run?.passed;
    const card = el("article","ael-report",el("div","ael-head",icon("ael"),
      el("div","ael-source",el("strong","",name),code(report.path)),span("flex"),
      span("ael-verdict badge " + (ok ? "complete" : "attention"),icon(ok ? "complete" : "attention"),verdict)));
    if (!run) {
      card.append(el("p","ael-note",report.status + " · " + t("No assurance verdict.","没有可用的保障判定。")));
      for (const d of report.diagnostics) card.append(el("p","ael-note",d.message));
      return card;
    }
    const c = run.coverage;
    const covered = metric(t("Supported scopes","已支持的场景"),c.supported_scopes + " / " + c.scopes);
    if (c.scopes) {
      const bar = el("progress","");
      bar.max = c.scopes;
      bar.value = c.supported_scopes;
      bar.setAttribute("aria-label",t("Supported scopes","已支持的场景"));
      covered.append(bar);
    }
    card.append(el("div","ael-metrics",covered,metric(t("Claims","主张"),c.claims),
      metric(t("Obligations","验证义务"),c.obligations),metric(t("Critical gaps","关键缺口"),c.critical_gaps,c.critical_gaps),
      metric(t("Stale records","过期记录"),c.stale_records,c.stale_records)));
    if (stale) card.append(el("p","ael-note ael-alert",t(
      "Rust inputs have changed. These results are historical. Run verification again.",
      "Rust 输入已变化。以下为历史结果，请重新验证。")));
    const context = report.context_match == null ? t("Imported report · inputs unchecked","导入报告 · 未核对本地输入")
      : stale ? t("Historical report","历史报告") : t("Rust inputs match","Rust 输入一致");
    const info = el("div","ael-info",
      el("p","",t("Revision · ","规格版本 · "),code(run.revision)),
      el("p","",t("Context · ","上下文 · "),code(run.context || "—")),
      el("p","",t("Evaluated scopes ","已评估场景 ")+c.evaluated_scopes+" · "+
        t("Refuted ","反例 ")+c.refuted_scopes+" · "+t("Conflicts ","证据冲突 ")+c.conflicting_scopes+" · "+
        t("Undeclared claims ","未声明义务的主张 ")+c.undeclared_claims),
      el("p","",t("The dashboard reads the report without checking the AEL specification or rerunning tests.",
        "看板只读报告，未重新检查 AEL 规格或运行测试。")));
    if (stale) info.prepend(el("p","",t("Original verdict · ","原报告判定 · ")+
      (run.passed ? t("Passed","通过") : t("Did not pass","未通过"))));
    for (const d of report.diagnostics) info.append(el("p","",d.message));
    card.append(details("ael-meta",[code(run.revision.slice(0,12)),span("",context),
      span("ael-policy",run.require_complete ? t("Complete coverage required","要求完整覆盖") : t("Critical coverage required","要求覆盖关键项"))],info));
    const claims = run.claims.filter(claim => matches(claim,report)).sort((a,b) =>
      Number(a.status === "verified_within_scope") - Number(b.status === "verified_within_scope"));
    if (!claims.length) card.append(el("p","ael-note",run.claims.length ?
      t("No matching claims","没有匹配的主张") : t("No claims declared","未声明主张")));
    claims.forEach((claim,i) => card.append(claimBlock(claim,report,i === 0)));
    return card;
  }

  box.replaceChildren();
  for (const p of projects) {
    for (const report of p.ael_reports || []) box.append(reportCard(p.name,report));
  }
  if (!box.childElementCount) {
    select.hidden = true;
    box.append(el("div","empty ael-empty",icon("ael"),el("h2","",t("No AEL report yet","暂无 AEL 保障报告")),
      el("p","",t("Run AEL verification or select a final report. Evidence bundles alone do not provide a verdict.",
        "运行 AEL 验证，或指定已有的最终报告。只有原始证据包时无法展示判定。")),
      el("code","",'agent-spec verify --ael "$AEL_BIN"'),
      el("code","","agent-spec status --dashboard --ael-report report.json")));
  }
}
