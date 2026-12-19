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
  w.eval(doc.querySelector("script:not([type])").textContent);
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
  click('.top [data-lang="zh"]');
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

const report = () => JSON.parse(fs.readFileSync("examples/pool/ael.sample.json","utf8"));

test("first visit distinguishes an empty folder, an unreadable source and a discovered AEL report", t => {
  const root = fs.mkdtempSync(path.join(tmpdir(), "first-run-"));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const read = () => load(t,execFileSync(cli, ["status","--dashboard","--output","-"],
    { cwd:root, encoding:"utf8" }));
  const empty = read();
  assert.match(empty.text(".empty"), /agent-spec init demo/);
  empty.click('.top [data-lang="zh"]');
  assert.match(empty.text(".empty"), /agent-spec init demo --lang zh/);
  assert.deepEqual(fs.readdirSync(root), []);
  fs.mkdirSync(path.join(root,"milestones"));
  const file = path.join(root,"milestones","bad.md");
  fs.writeFileSync(file,"# Bad");
  const broken = read();
  assert.match(broken.text("#warnings"),/bad\.md/);
  assert.doesNotMatch(broken.text(".empty"),/agent-spec init/);
  fs.unlinkSync(file);
  fs.writeFileSync(path.join(root,"tasks.md"),"- [ ] Deliver");
  fs.mkdirSync(path.join(root,".agent-spec/ael"),{recursive:true});
  const source = path.join(root,".agent-spec/ael/report.json");
  fs.writeFileSync(source,JSON.stringify(report()));
  const mixed = read();
  assert.equal(mixed.text(".report-count"),"AEL reports: 1");
  assert.equal(mixed.text(".ring"),"0%");
  mixed.click(".report-count");
  assert.equal(mixed.count(".ael-report"),1);
  fs.writeFileSync(source,"invalid");
  const failed = read();
  failed.click('.top [data-lang="zh"]');
  assert.match(failed.text(".report-count"),/AEL 来源错误 1/);
  failed.click(".report-count");
  assert.match(failed.text("#warnings"),/report\.json/);
});

async function downloadSnapshot(w, click) {
  let blob;
  w.URL.createObjectURL = file => { blob = file; return "blob:export"; };
  w.HTMLAnchorElement.prototype.click = () => {};
  click(".export");
  const reader = new w.FileReader();
  return new Promise(resolve => {
    reader.onload = () => resolve(reader.result);
    reader.readAsText(blob);
  });
}

test("one dashboard separates examples, remembers the workspace and exports just the visible source", async t => {
  const {poll,w,click,find,text,count} = load(t,snapshot(t),true);
  const next = JSON.parse(text("#snapshot"));
  const sample = JSON.parse(execFileSync(cli,["status","--dashboard","--code","examples/pool",
    "--tasks","dashboard.json","--ael-report","ael.sample.json","--format","json"])).projects[0];
  next.examples = [sample,{...sample,name:"Controls",groups:[],ael_reports:[...sample.ael_reports,...sample.ael_reports]}];
  w.fetch = async () => ({ok:true, json:async () => structuredClone(next)});
  await poll();
  assert.equal(count(".task"),6);
  assert.equal(count(".nav-item.example"),2);
  assert.equal(text(".ring"),"33%");
  const real = await downloadSnapshot(w,click);
  assert.ok(!real.includes("ael.sample.json"));
  assert.equal(load(t,real).count(".task"),6);
  click('.nav-item[aria-label="client"]');
  click(".tab:nth-child(2)");
  const q = find("#query");
  q.value = "Announce";
  q.dispatchEvent(new w.Event("input"));
  click('.example[aria-label="pool"]');
  assert.equal(count(".task"),8);
  assert.equal(text(".nav-item .nav-count"),"6");
  assert.match(text(".example-note"),/Excluded from workspace totals/);
  click('.tab[aria-label="AEL assurance"]');
  assert.equal(count(".ael-report"),1);
  const exported = await downloadSnapshot(w,click);
  assert.ok(!exported.includes("Announce"));
  const offline = load(t,exported);
  assert.equal(offline.text("#stamp"),"Sample project");
  assert.equal(offline.count(".example"),0);
  assert.equal(offline.count(".ael-report"),1);
  click('.example[aria-label="Controls"]');
  assert.equal(count(".ael-report"),2);
  click('.top [data-lang="zh"]');
  next.projects[1].groups[0].items[0].text = "Announce update";
  next.examples[1].ael_reports.pop();
  await poll();
  assert.equal(count(".ael-report"),1);
  assert.match(text(".example-note"),/不计入工作区进度/);
  click(".back-workspace");
  assert.equal(find("#query").value,"Announce");
  assert.equal(count(".card"),1);
  assert.equal(text(".card .task-title"),"Announce update");
  click('.example[aria-label="Controls"]');
  click('.nav-item[aria-label="API"]');
  assert.equal(count(".example-note"),0);
  assert.equal(count(".task"),2);
  click('.tab[aria-label="AEL 保障"]');
  assert.equal(count(".ael-report"),0);
});

// Use the same wording as the actual AEL producer, with no local receipts needed.
function statusReport() {
  const source = fs.readFileSync("scripts/formal/system.k","utf8");
  const ael = report();
  const run = ael.assurance;
  const claim = run.claims[0];
  const [first] = claim.obligations;
  const statement = source.match(/ael\.Invariant\("trustworthy_status"\)[^}]*statement = "([^"]+)"/)[1];
  const rules = [...source.matchAll(/impl\.Obligation\("([^"]+)"\) \{\s*property = "([^"]+)"/g)];
  claim.claim = "invariant.trustworthy_status";
  claim.statement = statement;
  claim.obligations = rules.map(([,id,property], index) => {
    const o = structuredClone(first);
    Object.assign(o, {id,property});
    const check = o.scopes[0].checks[0];
    Object.assign(check, {method:"integration_test",verifier:"symbol:tests/status.rs#"+id,observations:[index]});
    return o;
  });
  run.observations = claim.obligations.map(o => {
    const entry = structuredClone(run.observations[0]);
    const {method,verifier} = o.scopes[0].checks[0];
    Object.assign(entry.record, {claim:claim.claim,obligation:o.id,method,verifier});
    return entry;
  });
  run.claims = [claim];
  Object.assign(run.coverage, {claims:1,obligations:2,scopes:2,supported_scopes:2,evaluated_scopes:2,
    critical_gaps:0,stale_records:0});
  run.passed = true;
  return ael;
}

async function importReport(ui, value) {
  const input = ui.find("input[type=file]");
  Object.defineProperty(input,"files",{value:[{name:"report.json",text:async()=>JSON.stringify(value)}]});
  await input.onchange();
}

test("AEL explains the self-hosted obligations and keeps the actual rule accessible", async t => {
  const ui = load(t,snapshot(t));
  const {doc,click,text,count,find,w} = ui;
  const input = statusReport();
  await importReport(ui,input);
  assert.deepEqual([...doc.querySelectorAll(".ael-obligation h4")].map(h=>h.textContent),[
    "Stale evidence cannot pass acceptance","Skipped tests do not count as passes"]);
  click('.top [data-lang="zh"]');
  assert.match(text(".ael-statement h3"), /过期.*跳过/);
  assert.deepEqual([...doc.querySelectorAll(".ael-obligation h4")].map(h=>h.textContent),[
    "证据过期后不得通过验收","跳过的测试不得计入通过数"]);
  for (const o of input.assurance.claims[0].obligations) {
    assert.ok(text(".ael-original").includes(o.property));
    assert.ok(text(".ael-claim").includes(o.id));
  }
  assert.equal(text(".ael-verdict"),"AEL 通过");
  const search = find("#query");
  // Search text unique to the titles and explanations, outside the claim itself.
  for (const term of ["不得计入通过数","三项中两项通过","Stale evidence","A single skipped test",
    "fresh","skip","does not exist"]) {
    search.value = term;
    search.dispatchEvent(new w.Event("input"));
    assert.equal(count(".ael-claim"),term === "does not exist" ? 0 : 1);
  }
});

test("AEL keeps matching localized gaps and methods across a language change", async t => {
  const ui = load(t,snapshot(t));
  await importReport(ui,report());
  for (const [term,lang] of [["缺少证据","zh"],["模型检查","en"],["Partially verified","zh"]]) {
    const input = ui.find("#query");
    input.value = term;
    input.dispatchEvent(new ui.w.Event("input"));
    assert.equal(ui.count(".ael-claim"),1);
    ui.click('.top [data-lang="'+lang+'"]');
    assert.equal(ui.count(".ael-claim"),1);
    assert.match(ui.text(".ael-statement"),/requirement.retry/);
    assert.equal(ui.text(".ael-check:nth-of-type(2) summary code"),"file:models/Retry.tla");
  }
});

test("AEL never assigns meaning by id alone, even for changed or hostile properties", async t => {
  const ui = load(t, snapshot(t));
  const input = statusReport();
  const claim = input.assurance.claims[0];
  const changed = "Reject spoiled fruit. </script><img src=x onerror=alert(1)>";
  claim.obligations[0].property = changed;
  claim.statement = "Check produce quality";
  await importReport(ui, input);
  ui.click('.top [data-lang="zh"]');
  assert.equal(ui.text(".ael-obligation h4"),changed);
  assert.equal(ui.text(".ael-statement h3"),claim.statement);
  assert.equal(ui.count('.ael-claim img'),0);
  assert.doesNotMatch(ui.text(".ael-claim"),/证据过期后不得通过验收/);
  assert.equal(ui.text(".ael-metric strong"),"2 / 2");
});

test("switching dashboard languages keeps the report, search, filter and disclosures", async t => {
  const html = execFileSync(cli,["status","--dashboard","--code","examples/pool","--lang","zh",
    "--tasks","dashboard.json","--ael-report","ael.sample.json","--output","-"],{encoding:"utf8"});
  const {w,doc,find,click,text,count} = load(t,html);
  click('.tab[aria-label="AEL 保障"]');
  const data = text("#snapshot");
  const filter = find("#filter"), query = find("#query");
  filter.value = "verified_within_scope";
  filter.dispatchEvent(new w.Event("change"));
  query.value = "第九个连接";
  query.dispatchEvent(new w.Event("input"));
  assert.equal(count(".ael-claim"),1);
  find(".ael-check").open = false;
  find(".ael-meta").open = true;
  find(".ael-original").open = true;
  for (const lang of ["en","zh"]) {
    click('.top [data-lang="'+lang+'"]');
    assert.ok(doc.documentElement.lang.startsWith(lang));
    assert.equal(find('.top [data-lang="'+lang+'"]').getAttribute("aria-pressed"),"true");
    assert.equal(find("#query").value,"第九个连接");
    assert.equal(find("#filter").value,"verified_within_scope");
    assert.equal(count(".ael-claim"),1);
    assert.equal(find(".ael-check").open,false);
    assert.equal(find(".ael-meta").open,true);
    assert.equal(find(".ael-original").open,true);
    assert.equal(text(".ael-obligation h4"),lang === "zh" ? "拒绝第九个连接" : "Reject the ninth connection");
    assert.equal(text(".ael-verdict"),lang === "zh" ? "AEL 未通过" : "AEL did not pass");
    assert.equal(text("#snapshot"),data);
  }
});

test("AEL is independent of task progress, with scoped checks and evidence filters", async t => {
  const html = execFileSync(cli,["status","--dashboard","--code","examples/pool","--lang","en",
    "--tasks","dashboard.json","--ael-report","ael.sample.json","--output","-"],{encoding:"utf8"});
  const {w,find,count,click,text} = load(t,html);
  const fromCli = JSON.parse(text("#snapshot")).projects[0].ael_reports[0];
  const local = w.readAssurance("ael.sample.json",report(),false);
  assert.deepEqual(JSON.parse(JSON.stringify(local)),fromCli);
  const total = text(".ring");
  click('.tab[aria-label="AEL assurance"]');
  assert.equal(count(".task"),0);
  assert.equal(count(".summary"),0);
  assert.equal(count(".ael-claim"),2);
  assert.equal(text(".ael-verdict"),"AEL did not pass");
  assert.equal(text(".ael-metric strong"),"2 / 3");
  assert.match(text(".ael-claim"),/requirement.retry/);
  assert.match(text(".ael-claim"),/Missing evidence/);
  assert.match(text(".ael-claim"),/Stale · Supports/);
  assert.match(text(".ael-claim"),/forget_release · Killed/);
  const select = find("#filter"), query = find("#query");
  for (const state of ["stale","missing_evidence","partially_verified","verified_within_scope"]) {
    select.value = state;
    select.dispatchEvent(new w.Event("change"));
    assert.equal(count(".ael-claim"),1);
  }
  query.value = "Retry.tla";
  query.dispatchEvent(new w.Event("input"));
  assert.equal(count(".ael-claim"),0);
  select.value = "all";
  select.dispatchEvent(new w.Event("change"));
  assert.equal(count(".ael-claim"),1);
  click('.top [data-lang="zh"]');
  assert.match(text(".ael-claim"),/缺少证据/);
  click(".tab:first-child");
  assert.equal(text(".ring"),total);
  assert.equal(count(".task"),8);
  click(".nav-item:has(.i-ael)");
  assert.equal(text("h1"),"AEL 保障");
  click(".nav-item:has(.i-milestone)");
  assert.equal(count(".task"),2);
});

test("local AEL deliveries support offline export without trusting extra data or running markup", async t => {
  const {w,find,count,text,click} = load(t,snapshot(t));
  const task = {claims:["invariant.bounded"],revision:"sample-pool-v1",request:"SECRET request"};
  const delivery = {format:"ael-delivery/1",task,report:report()};
  const statement = '</script><img src="x" onerror="alert(1)">';
  delivery.report.assurance.claims[0].statement = statement;
  const input = find("input[type=file]");
  const blocked = {status:"readonly_spec_blocked",diagnostics:[{message:"Please review the pins"}]};
  const files = [delivery,blocked,{...delivery,task:{...task,revision:"different"}}]
    .map(file => ({name:"delivery.json",text:async()=>JSON.stringify(file)}));
  // With reports alone, the default view would hide a lost view selection.
  files.push({name:"tasks.md",text:async()=>"- [ ] Review retry results"});
  Object.defineProperty(input,"files",{value:files});
  await input.onchange();
  assert.equal(count(".ael-report"),2);
  assert.equal(count(".ael-selected"),1);
  assert.equal(count(".warning:not([hidden])"),1);
  assert.match(text(".ael-report:last-child"),/review the pins/);
  assert.equal(count('img[src="x"]'),0);
  assert.ok(text(".ael-report").includes(statement));
  click('.top [data-lang="zh"]');
  const source = await downloadSnapshot(w,click);
  assert.ok(!source.includes("SECRET request"));
  assert.ok(!source.includes(statement));
  const reopened = load(t,source);
  assert.equal(reopened.doc.documentElement.lang,"zh-CN");
  assert.equal(reopened.text("h1"),"AEL 保障");
  assert.equal(reopened.text(".ael-obligation h4"),"连接释放后允许重试");
  assert.equal(reopened.text(".ael-verdict"),"AEL 未通过");
  reopened.click('.top [data-lang="en"]');
  assert.equal(reopened.text(".ael-obligation h4"),"Allow a retry after a connection closes");
  assert.equal(reopened.text(".ael-verdict"),"AEL did not pass");
  assert.equal(reopened.count(".ael-report"),2);
  assert.ok(reopened.text(".ael-report").includes(statement));
  assert.equal(reopened.count('img[src="x"]'),0);
  assert.equal(reopened.count("#refresh"),0);
  reopened.click(".tab:first-child");
  assert.equal(reopened.count(".task"),1);
  assert.match(reopened.text(".task"),/Review retry results/);
  const broken = report();
  broken.assurance.observations[0].record.claim = "wrong";
  assert.throws(() => w.readAssurance("a.json",broken,false));
});

test("AEL live refresh withdraws a stale pass and keeps errors scoped to the project", async t => {
  const {poll,w,find,text,count,click} = load(t,snapshot(t),true);
  click('.tab[aria-label="AEL assurance"]');
  assert.match(text(".ael-empty"),/--ael-report/);
  const next = JSON.parse(text("#snapshot"));
  const passed = report();
  const a = passed.assurance;
  a.claims = a.claims.slice(0,1);
  a.observations = a.observations.slice(0,1);
  Object.assign(a.coverage,{claims:1,obligations:1,scopes:1,evaluated_scopes:1,supported_scopes:1,critical_gaps:0,stale_records:0});
  a.passed = true;
  const local = w.readAssurance("latest.report.json",passed,false);
  local.context_match = true;
  next.projects[0].ael_reports = [local];
  next.projects[1].ael_issues = [{path:"report.json",message:"broken report"}];
  w.fetch = async() => ({ok:true,json:async()=>structuredClone(next)});
  await poll();
  assert.equal(text(".ael-verdict"),"AEL passed");
  assert.equal(find("#filter").hidden,false);
  assert.match(text("#warnings"),/broken report/);
  local.context_match = false;
  await poll();
  assert.equal(text(".ael-verdict"),"Inputs changed");
  assert.equal(count(".ael-verdict.complete"),0);
  click(".nav-item:has(.i-ael)");
  assert.ok(!text("#warnings").includes("broken report"));
  click('.nav-item[aria-label="client"]');
  assert.equal(count(".ael-report"),0);
  assert.match(text("#warnings"),/broken report/);
});

test("roadmap selections, examples and AEL keep their own data across refresh and export", async t => {
  const root = fs.mkdtempSync(path.join(tmpdir(), "roadmap-scope-"));
  t.after(() => fs.rmSync(root, {recursive:true,force:true}));
  const plan = {
    version:1, phases:[{id:"dev",title:"Develop",order:0},{id:"qa",title:"Review",order:1}],
    tasks:[{id:"a",phase:"dev",title:"Main work",status:"todo"},
      {id:"b",phase:"qa",title:"Other work",status:"accepted"}]
  };
  fs.writeFileSync(path.join(root,"main.json"),JSON.stringify(report()));
  const render = (...args) => {
    fs.writeFileSync(path.join(root,"plan.json"),JSON.stringify(plan));
    return execFileSync(cli,["status","--dashboard","--roadmap","plan.json","--lang","en",
      "--ael-report","main.json",...args],{cwd:root,encoding:"utf8"});
  };
  const {w,poll,click,text,find,count} = load(t,render("--output","-"),true);
  assert.equal(count(".task"),2);
  w.fetch = async () => ({ok:true,json:async () => JSON.parse(render("--format","json",
    "--example",path.resolve("examples/pool")))});
  await poll();
  click('.nav-item[aria-label="dev · Develop"]');
  assert.match(text(".caption"),/Delivered 0\/1/);
  const saved = load(t,await downloadSnapshot(w,click));
  assert.equal(saved.count(".task"),2);
  assert.equal(saved.count(".example"),0);
  assert.equal(JSON.parse(saved.text("#snapshot")).projects[0].ael_reports[0].path,"main.json");
  click(".nav-item.example");
  assert.equal(count(".task"),8);
  assert.equal(text(".nav-item .nav-count"),"2");
  const sample = load(t,await downloadSnapshot(w,click));
  const sampleData = JSON.parse(sample.text("#snapshot"));
  assert.ok(!("roadmap" in sampleData));
  assert.equal(sampleData.projects[0].name,"pool");
  click('.top [data-lang="zh"]');
  plan.tasks[0].status = "accepted";
  await poll();
  assert.equal(count(".task"),8);
  click(".back-workspace");
  assert.equal(text("h1"),"dev · Develop");
  assert.match(text(".caption"),/已交付 1\/1/);
  click(".nav-item:has(.i-ael)");
  assert.equal(count(".ael-report"),1);
  assert.match(text(".ael-report"),/main.json/);
  click('.nav-item[aria-label="全部阶段"]');
  assert.equal(count(".task"),2);
  assert.equal(find(".tab[aria-pressed=true]").textContent,"列表");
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
