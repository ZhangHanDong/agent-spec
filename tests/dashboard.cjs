// Exercise the page that the packaged CLI emits, including offline behavior.
"use strict";
const { test } = require("node:test");
const assert = require("node:assert/strict");
const { JSDOM, VirtualConsole } = require("jsdom");
const { execFileSync } = require("node:child_process");
const fs = require("node:fs");
const path = require("node:path");
const { tmpdir } = require("node:os");
const cli = path.resolve(process.env.AGENT_SPEC_BIN || "target/debug/agent-spec");

function snapshot(t) {
  const root = fs.mkdtempSync(path.join(tmpdir(), "dashboard-"));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  fs.mkdirSync(path.join(root, "milestones"));
  fs.mkdirSync(path.join(root, "client"));
  fs.writeFileSync(path.join(root, "tasks.md"),
    "# Delivery\n## Deploy\n- [!] Wait for approval\n- [-] Canary\n- [x] </script><img src=x onerror=alert(1)>");
  fs.writeFileSync(path.join(root, "client/tasks.md"), "# App\n- [ ] Announce");
  fs.writeFileSync(path.join(root, "milestones/api.md"),
    "# API\n## Goal\nKeep data.\n## Acceptance\n- `limit` Refuse overflow\n- [x] Reviewed by Pat\n## References\n- Guide");
  return execFileSync(cli, ["status", "--dashboard", "--output", "-", "--project", "client"],
    { cwd:root, encoding:"utf8" });
}

function load(t, html, live = false) {
  const errors = [];
  const dom = new JSDOM(html, {
    runScripts:"outside-only", pretendToBeVisual:true,
    virtualConsole:new VirtualConsole().on("jsdomError", e => errors.push(e.message)),
  });
  const w = dom.window, doc = w.document;
  w.scrollTo = () => {};
  if (!w.HTMLDialogElement.prototype.showModal) {
    w.HTMLDialogElement.prototype.showModal = function () { this.open = true; };
    w.HTMLDialogElement.prototype.close = function () { this.open = false; this.onclose(); };
  }
  let poll = null;
  w.setInterval = (fn, ms) => { assert.equal(ms,10000); poll = fn; };
  if (live) doc.documentElement.dataset.live = "true";
  w.eval(doc.scripts[1].textContent);
  assert.equal(!!poll, live);
  t.after(() => { w.close(); assert.deepEqual(errors, []); });
  const find = sel => { const el = doc.querySelector(sel); assert.ok(el, sel); return el; };
  return { w, doc, poll, find, click:sel => find(sel).click(),
    text:sel => find(sel).textContent, count:sel => doc.querySelectorAll(sel).length };
}

test("offline overview, filters and cards keep task provenance", t => {
  const {w,doc,find,click,text,count} = load(t, snapshot(t));
  assert.equal(count(".task"), 6);
  assert.equal(text(".ring"), "33%");
  assert.equal(text(".metric.complete strong"), "2");
  assert.equal(count('img[src="x"]'), 0);
  assert.equal(count("#refresh"), 0);
  click(".metric.attention");
  assert.equal(count(".task"), 1);
  assert.equal(text(".group-count"),"1 / 3");
  click(".task");
  assert.equal(text("#detail-title"), "Wait for approval");
  assert.match(text("#drawer"), /tasks\.md:3/);
  click("#drawer button");
  click(".matches button");
  click(".tab:nth-child(2)");
  assert.equal(count(".column"), 4);
  assert.equal(count(".card"), 6);
  assert.equal(count(".column.complete .card"), 1);
  assert.equal(count(".column.review .card"), 2);
  assert.equal(count('[data-stage="planned"] .card'),1);
  assert.equal(count('[data-stage="developing"] .card'),2);
  assert.equal(count('[data-stage="approved"] .card'),1);
  assert.match(text('[data-stage="awaiting"]'),/Checklist done/);
  assert.ok(text(".board").includes("</script><img"));
  const filter = find("#filter");
  filter.value = "reviewed";
  filter.dispatchEvent(new w.Event("change"));
  assert.equal(count(".card"), 1);
  assert.ok(text(".card").includes("Reviewed by Pat"));
  click(".foot-btn:last-child");
  assert.equal(doc.documentElement.lang,"zh-CN");
  assert.equal(text(".card .badge"),"人工确认");
  click('.nav-item[aria-label="API"]');
  assert.equal(count(".card"), 2);
  const search = find("#query");
  search.value = "limit";
  search.dispatchEvent(new w.Event("input"));
  assert.equal(count(".card"), 1);
  click(".card");
  assert.match(text("#drawer"), /agent-spec verify api/);
  click("#drawer button");
  click('.nav-item[aria-label="client"]');
  assert.equal(count(".card"), 1);
  assert.equal(text(".card .task-title"), "Announce");
});

test("refresh preserves the selected project and reports stale, partial and disconnected data", async t => {
  const {poll, w, find,click,text,count} = load(t, snapshot(t), true);
  const next = JSON.parse(text("#snapshot"));
  click('.nav-item[aria-label="API"]');
  w.fetch = async () => {throw new Error("server stopped");};
  await poll();
  assert.equal(find("#offline").hidden, false);
  assert.equal(count(".task"), 2);
  next.projects[0].groups[0].items[0].verdict = "stale";
  w.fetch = async route => {
    assert.equal(route,"/data.json");
    return {ok:true, json:async () => structuredClone(next)};
  };
  await poll();
  assert.equal(find("#offline").hidden, true);
  assert.equal(count(".task"), 2);
  assert.equal(text(".task .badge"), "Stale evidence");
  assert.equal(text(".ring"),"50%");
  next.projects[0].issues.push({path:"milestones/api.md",message:"broken"});
  await poll();
  assert.equal(text(".ring"),"—");
  assert.match(text(".warnings"), /broken/);
  assert.equal(text(".metric.attention strong"),"1");
});

test("browser file import agrees with the CLI and cannot claim test evidence", async t => {
  const {w,doc,find,text,count,click} = load(t,snapshot(t));
  const root = fs.mkdtempSync(path.join(tmpdir(),"dashboard-files-"));
  t.after(() => fs.rmSync(root,{force:true,recursive:true}));
  const sources = {
    "tasks.md":"# Launch\n## Public\n- [ ] Open\n- [X] Done\n* [-] Updating\n1. [!] Blocked\n+ [ ]* Optional\n- [ ] [BLOCKED] API\n<!--\n- [x] Hidden\n-->\n```\n- [x] Sample\n```",
    "team.json":JSON.stringify({title:"CI",tasks:[{id:"A1",text:"Release",status:"in_progress",detail:"In staging"}]})
  };
  for (const [name,body] of Object.entries(sources)) fs.writeFileSync(path.join(root,name),body);
  const fromCLI = JSON.parse(execFileSync(cli,["status","--dashboard","--tasks","team.json","--format","json"],{cwd:root}));
  const groups = fromCLI.projects[0].groups;
  for (const {path:name,...rest} of groups) {
    const browserGroup = w.readChecklist(name, sources[name], false);
    assert.deepEqual(JSON.parse(JSON.stringify(browserGroup)), {path:name,...rest});
  }
  for (const status of ["pass","reviewed","verified","stale"]) {
    assert.throws(() => w.readChecklist("tasks.json", JSON.stringify({title:"A",tasks:[{text:"Pretend",status}]}), false));
  }
  assert.throws(() => w.readChecklist("milestone.md","# A\n## Goal\nA\n## Acceptance\n- [x] Manual\n## References",true));
  click(".tab:nth-child(4)");
  assert.equal(count(".task"), 0);
  const input = find("input[type=file]");
  Object.defineProperty(input,"files",{value:Object.entries(sources).map(([name,body]) => ({name,text:async()=>body}))});
  await input.onchange();
  assert.equal(text('.tab[aria-pressed="true"]'), "List");
  assert.equal(count(".task"), 7);
  assert.equal(text(".metric.complete strong"),"1");
  assert.equal(count(".project"),1);
  assert.ok(!text("#app").includes("Reviewed by Pat"));
  assert.equal(doc.querySelector("#refresh"),null);
});

test("evidence and architecture keep imported claims separate from verified results", async t => {
  const {find,click,text,count} = load(t,snapshot(t));
  const input = find("input[type=file]");
  const sample = fs.readFileSync("examples/pool/dashboard.json","utf8");
  Object.defineProperty(input,"files",{value:[{name:"dashboard.json",text:async()=>sample}]});
  await input.onchange();
  assert.equal(count(".task"),6);
  click(".tab:nth-child(2)");
  assert.equal(count('[data-stage="approved"] .card'),1);
  assert.match(text('[data-stage="approved"]'),/Accepted externally/);
  click(".tab:nth-child(3)");
  assert.ok(text(".proofs").includes("client/retry.ts:27"));
  assert.ok(text(".proofs").includes("retry_after_release"));
  assert.ok(!text(".proofs").includes("Test passed"));
  click(".tab:nth-child(4)");
  assert.equal(text(".current-node strong"),"Pool");
  assert.equal(count(".wires path"),4);
  click('.neighbor[aria-label="Client"]');
  assert.equal(text(".current-node strong"),"Client");
  assert.equal(count(".neighbor"),2);
  assert.equal(find("#filter").hidden,true);
  click(".open-count");
  assert.equal(count(".task"),4);
});

test("roadmap keeps one card per task and tracks the open ID after a mapping edit", async t => {
  const root = fs.mkdtempSync(path.join(tmpdir(), "roadmap-"));
  t.after(() => fs.rmSync(root, { recursive:true, force:true }));
  const plan = {
    version:1, phases:[{id:"ui",title:"Viewer",order:0}],
    tasks:["watch","control"].map(id => ({id,phase:"ui",title:id,status:"done",checks:["wifi"]})),
    checks:[{id:"wifi",title:"Pair two devices",status:"done"}],
  };
  const render = (...args) => {
    fs.writeFileSync(path.join(root,"plan.json"), JSON.stringify(plan));
    return execFileSync(cli, ["status","--dashboard","--roadmap","plan.json","--lang","en",...args],
      { cwd:root, encoding:"utf8" });
  };
  const {w,poll,click,text,find,count} = load(t,render("--output","-"),true);
  assert.equal(count(".task"),2);
  assert.match(text(".caption"), /Delivered 0\/2/);
  click(".tab:nth-child(3)");
  assert.equal(count(".proof"),1);
  click(".tab:nth-child(2)");
  const search = find("#query");
  search.value = "watch";
  search.dispatchEvent(new w.Event("input"));
  assert.equal(count(".card"),1);
  click(".card");
  assert.match(text("#drawer"), /Pair two devices/);
  plan.tasks[0].title = "Watch remotely";
  plan.tasks.reverse();
  plan.checks[0].status = "accepted";
  w.fetch = async () => ({ok:true, json:async () => JSON.parse(render("--format","json"))});
  await poll();
  assert.match(text(".caption"), /Delivered 2\/2/);
  assert.match(text("#drawer"), /Watch remotely/);
  assert.equal(count(".card"),1);
  assert.equal(find("#query").value,"watch");
});
