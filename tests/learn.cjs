// Run with node --test tests/learn.cjs. No DOM or npm packages are required.
"use strict";
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { rules, create, spec, view, verify, probe, challenge, fullEvidence, assess } =
  require("../docs/learn-model.js");

test("the walkthrough starts with the published milestone", () => {
  const file = path.join(__dirname, "../examples/pool/milestones/capacity.md");
  const p = create();
  assert.equal(spec(p), fs.readFileSync(file, "utf8").trimEnd());
  assert.equal(view(p).state, "pending");
  assert.equal(verify(p), 0);
  assert.equal(view(p).state, "verified");
  assert.equal(view(p).passed, 2);
  assert.equal(view(p).reviewed, 0);
});

test("links from the homepage and book preserve the example being reviewed", () => {
  const failed = create("ninth-fails");
  assert.deepEqual(view(failed).items.map(x => x.verdict), ["pass", "fail"]);
  assert.equal(failed.rule, "inclusive");
  assert.equal(failed.runs, 1);
  assert.equal(view(create("ninth-passes")).state, "verified");
  const stale = create("stale");
  assert.equal(view(stale).state, "stale");
  assert.equal(verify(stale), 1);
  assert.deepEqual(view(stale), view(failed));
  assert.deepEqual(create("unknown"), create());
});

test("a probe never verifies, edits expire both results, restoring exact inputs reuses the receipt", () => {
  const p = create();
  verify(p);
  p.rule = "inclusive";
  assert.deepEqual(probe(p.rule, 8), { actual: true, expected: false });
  assert.equal(view(p).state, "stale");
  assert.deepEqual(view(p).items.map(x => x.verdict), ["stale", "stale"]);
  assert.equal(view(p).passed, 0);
  assert.equal(p.runs, 1);
  p.rule = "correct";
  assert.equal(view(p).state, "verified");
  p.rule = "inclusive";
  assert.equal(verify(p), 1);
  assert.deepEqual(view(p).items.map(x => x.verdict), ["pass", "fail"]);
  assert.equal(p.runs, 2);
  p.rule = "short";
  assert.equal(verify(p), 1);
  assert.deepEqual(view(p).items.map(x => x.verdict), ["fail", "pass"]);
});

test("only observed Rust outcomes count as passes, and human review remains separate", () => {
  const p = create();
  for (const binding of ["missing", "ignored", "duplicate"]) {
    p.binding = binding;
    assert.equal(verify(p), 1);
    assert.equal(view(p).state, "incomplete");
    assert.equal(view(p).items[1].verdict, binding === "duplicate" ? "uncertain" : "skip");
    assert.equal(view(p).passed, 1);
  }
  p.rule = "short";
  verify(p);
  assert.equal(view(p).state, "failed");
  Object.assign(p, { rule: "correct", binding: "bound", manual: "pending" });
  assert.equal(verify(p), 1);
  assert.equal(view(p).state, "pending");
  p.manual = "reviewed";
  assert.equal(view(p).state, "stale");
  assert.equal(verify(p), 0);
  assert.equal(view(p).reviewed, 1);
  assert.equal(view(p).passed, 2);
});

test("the handbook mutations are detected by different tests", () => {
  for (const rule of ["correct", "inclusive", "short"]) {
    assert.equal(challenge(rule).monotone, true);
  }
  assert.equal(challenge("short").eighth, false);
  assert.equal(challenge("inclusive").ninth, false);
  assert.deepEqual(challenge("special"), {
    eighth: true, ninth: true, monotone: false, first: 11
  });
});

test("replay the evidence subsets in scripts/check-ael-formal.sh", () => {
  const complete = fullEvidence();
  assert.equal(assess(complete).supported, 2);
  assert.equal(assess({...complete, tlc: false, lean4: false}).supported, 0);
  assert.deepEqual(assess({...complete, mutations: false}), {fresh: true, skip: false, supported: 1});
  assert.equal(assess({...complete, drift: true}).supported, null);
});

// In CI, compare every editable verification state with the actual CLI.
// Keep the fast, dependency-free model tests available on their own.
if (process.env.AGENT_SPEC_BIN) {
  test("the CLI and the guide agree across 36 pool scenarios", t => {
    const { spawnSync } = require("node:child_process");
    const os = require("node:os");
    const root = fs.mkdtempSync(path.join(os.tmpdir(), "agent-spec-tour-"));
    t.after(() => fs.rmSync(root, { recursive: true, force: true }));
    for (const file of ["Cargo.toml", "Cargo.lock", "src/lib.rs", "milestones/capacity.md"]) {
      const dest = path.join(root, file);
      fs.mkdirSync(path.dirname(dest), { recursive: true });
      fs.copyFileSync(path.join(__dirname, "../examples/pool", file), dest);
    }
    const source = path.join(root, "src/lib.rs");
    const original = fs.readFileSync(source, "utf8");
    const project = create();
    const summarize = v => [v.state, v.passed, v.reviewed, v.items.map(i => [i.key, i.verdict])];
    const env = {...process.env, CARGO_NET_OFFLINE:"true"};
    delete env.CARGO_TARGET_DIR;
    function compare(action, exit) {
      const result = spawnSync(process.env.AGENT_SPEC_BIN,
        [action, "capacity", "--code", root, "--format", "json"], { env, encoding: "utf8" });
      const label = [action, project.rule, project.binding, project.manual].join(" / ");
      assert.equal(result.status, exit, label + " " + (result.error || result.stderr));
      assert.deepEqual(summarize(JSON.parse(result.stdout)), summarize(view(project)), label);
    }
    for (const rule of ["correct", "inclusive", "short"]) {
      for (const binding of ["bound", "missing", "ignored", "duplicate"]) {
        let lib = original.replace("active < 8", rules[rule].code);
        if (binding === "missing") lib = lib.replace("// @spec: capacity/ninth", "");
        if (binding === "ignored") lib = lib.replace("fn refuses_ninth", "#[ignore]\n    fn refuses_ninth");
        if (binding === "duplicate") {
          lib = lib.trimEnd().slice(0,-1) +
            "    // @spec: capacity/ninth\n    #[test] fn another_check() { assert!(!admits(8)); }\n}\n";
        }
        fs.writeFileSync(source, lib);
        for (const manual of ["none", "pending", "reviewed"]) {
          Object.assign(project, {rule, binding, manual});
          fs.writeFileSync(path.join(root, "milestones/capacity.md"), spec(project) + "\n");
          compare("status", 0);
          compare("verify", verify(project));
          compare("status", 0);
          compare("report", 0);
        }
      }
    }
  });
}
