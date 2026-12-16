// A deterministic illustration of the specific pool and assurance examples.
// No project files, commands or expressions are evaluated in the browser.
(() => {
  "use strict";
  const rules = {
    correct: { code: "active < 8", admit: n => n < 8 },
    inclusive: { code: "active <= 8", admit: n => n <= 8 },
    short: { code: "active < 7", admit: n => n < 7 },
    special: { code: "active < 8 || active == 12", admit: n => n < 8 || n === 12 }
  };
  const checks = [
    { key: "eighth", test: "admits_eighth", active: 7, expected: true, label: "Admit the eighth connection." },
    { key: "ninth", test: "refuses_ninth", active: 8, expected: false, label: "Reject the ninth connection." }
  ];

  function create(example) {
    const project = { rule: "correct", binding: "bound", manual: "none", receipt: null, runs: 0 };
    // Recreate only known examples. A URL supplies neither code nor verdicts.
    if (["ninth-passes", "ninth-fails", "stale"].includes(example)) {
      if (example === "ninth-fails") project.rule = "inclusive";
      verify(project);
      if (example === "stale") project.rule = "inclusive";
    }
    return project;
  }

  function spec(project) {
    const rows = checks.map(check => "- `" + check.key + "` " + check.label);
    if (project.manual !== "none") {
      rows.push("- [" + (project.manual === "reviewed" ? "x" : " ") + "] Review the rejection message.");
    }
    return ["# Pool capacity", "", "## Goal", "Limit the pool to eight connections.", "",
      "## Acceptance", ...rows, "", "## References", "- [Pool implementation](../src/lib.rs)"].join("\n");
  }

  // The real CLI digests the milestone, Rust inputs and build context. This
  // illustration exposes just the three inputs the reader can actually edit.
  const inputs = project => [project.rule, project.binding, project.manual].join("/");
  function view(project) {
    const { receipt, manual } = project;
    const stale = !!receipt && receipt.inputs !== inputs(project);
    const items = checks.map((check, i) => ({
      ...check, verdict: stale ? "stale" : receipt ? receipt.verdicts[i] : "pending"
    }));
    if (manual !== "none") items.push({key: null, verdict: manual, label: "Review the rejection message."});
    const count = v => items.filter(item => item.verdict === v).length;
    const passed = count("pass"), reviewed = count("reviewed");
    const state = stale ? "stale" : passed + reviewed === items.length ? "verified"
      : count("fail") ? "failed" : count("skip") || count("uncertain") ? "incomplete" : "pending";
    return {items, state, passed, reviewed};
  }

  function verify(project) {
    const verdicts = checks.map(check => {
      if (check.key === "ninth") {
        if (project.binding === "duplicate") return "uncertain";
        if (project.binding !== "bound") return "skip";
      }
      return rules[project.rule].admit(check.active) === check.expected ? "pass" : "fail";
    });
    project.runs += 1;
    project.receipt = { inputs: inputs(project), verdicts };
    return view(project).state === "verified" ? 0 : 1;
  }

  function probe(rule, active) {
    return { actual: rules[rule].admit(active), expected: active < 8 };
  }

  function challenge(rule) {
    const admit = rules[rule].admit;
    const first = Array.from({length: 33}, (_, i) => i).find(n => !admit(n) && admit(n + 1));
    return { eighth: admit(7), ninth: !admit(8), monotone: first === undefined, first };
  }

  // Model only the two explicitly declared checks of scripts/formal/system.k.
  // AEL is the real judge. Changing a bound config invalidates this comparison.
  const fullEvidence = () => ({rust: true, tlc: true, lean4: true, mutations: true, drift: false});
  function assess(evidence) {
    const {rust, tlc, lean4, mutations, drift} = evidence;
    const fresh = rust && tlc && !drift;
    const skip = rust && lean4 && mutations && !drift;
    return {fresh, skip, supported: drift ? null : Number(fresh) + Number(skip)};
  }
  const model = { checks, rules, create, spec, view, verify, probe, challenge, fullEvidence, assess };
  if (typeof module !== "undefined" && module.exports) module.exports = model;
  else window.AgentSpecDemo = model;
})();
