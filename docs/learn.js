// A self-contained walkthrough of examples/pool. All strings in generated
// markup are local. URLs can only select a known lesson, example and language.
(() => {
  "use strict";
  const model = window.AgentSpecDemo;
  const by = id => document.getElementById(id);
  const url = new URL(location.href);
  let zh = url.searchParams.get("lang") !== "en";
  const t = (cn, en) => zh ? cn : en;
  const esc = s => String(s).replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
  const code = s => `<code>${esc(s)}</code>`;
  const arrow = `<svg viewBox="0 0 24 24" class="icon" aria-hidden="true"><path d="M4 12h15m-6-6 6 6-6 6"/></svg>`;
  const copyIcon = `<svg viewBox="0 0 24 24" class="icon" aria-hidden="true"><rect x="8" y="8" width="13" height="13" rx="2"/><path d="M15 5V4a1 1 0 0 0-1-1H4a1 1 0 0 0-1 1v10a1 1 0 0 0 1 1h1"/></svg>`;
  const fmt = n => String(n).padStart(2, "0");
  const steps = [
    ["spec", "写规格", "Define", "ch02-milestone"],
    ["binding", "绑测试", "Bind", "ch04-bindings"],
    ["verify", "做验收", "Verify", "ch01-first-run"],
    ["graph", "读证据", "Inspect", "ch07-graphs"],
    ["challenge", "找反例", "Challenge", "ch05-invariants"],
    ["skill", "选工具", "Choose", "ch03-skill"],
    ["assurance", "验证规则", "Assure", "ch10-formal"]
  ];
  const start = example => ({
    project: model.create(example), section: 1, key: 1, active: 8,
    graph: example === "callers" ? "refs" : "tasks", counter: "special",
    tests: [true, true, false], task: 0, evidence: model.fullEvidence(),
    experiment: ["tlc", "lean"].includes(example) ? example : "ael", unsafe: false
  });
  let state = start(url.searchParams.get("case"));
  let stage = 0;
  function action(name, value, label, enabled, style = "choice") {
    return `<button type="button" class="${style}" data-do="${name}" data-value="${value}"${
      enabled === undefined ? "" : ` aria-pressed="${enabled}"`}>${label}</button>`;
  }
  const copyBtn = id => action("copy", id, copyIcon + t("复制", "Copy"), undefined, "copy");
  const group = (title, contents) => `<div class="group-title">${title}</div><div class="toggles" role="group" aria-label="${title}">${contents}</div>`;
  const legend = (label, value) => `<div class="panel-bar"><strong>${label}</strong><span>${value}</span></div>`;
  const hint = text => `<p class="annotation">${text}</p>`;
  function chip(verdict) {
    const names = {pass:t("通过","Pass"),fail:t("失败","Fail"),skip:t("跳过","Skip"),uncertain:t("不确定","Uncertain"),
      stale:t("已过期","Stale"),pending:t("待确认","Pending"),reviewed:t("已确认","Reviewed"),
      verified:t("已通过","Verified"),failed:t("失败","Failed"),incomplete:t("未完成","Incomplete")};
    const icon = {pass:"✓", verified:"✓", reviewed:"✓", fail:"×", failed:"×", stale:"↻", pending:"○", skip:"–"};
    return `<span class="chip ${verdict}">${icon[verdict] || "!"} ${names[verdict]}</span>`;
  }
  function intro(title, text, controls, note="") {
    const c = steps[stage];
    by("lesson-intro").innerHTML = `<p class="eyebrow"><span>${fmt(stage + 1)} / 07</span><span>${t("交互教程", "Interactive guide")}</span></p>
      <h1 tabindex="-1" id="title">${title}</h1><p class="lead">${text}</p>${controls}
      ${note ? `<p class="aside-note">${note}</p>` : ""}`;
    by("read").href = `book/${c[3]}.html`;
  }
  function scene(markup, className="") {
    by("scene").className = "canvas " + className;
    by("scene").innerHTML = markup;
  }
  const local = (cmd, context) => {
    const open = by("local").querySelector("details")?.open || false;
    by("local").innerHTML = `<details ${open?"open":""}><summary>${t("在本地复现", "Try it locally")}</summary>
      <p>${context}</p><div class="cmd"><pre id="command">${esc(cmd)}</pre>${copyBtn("command")}</div></details>`;
  };
  const base = "agent-spec ";
  const pool = " capacity --code examples/pool";
  const fromRepo = () => t("在 2.0 仓库根目录使用安装好的 CLI。网页演示中的改动不会写到本地。", "Run the installed CLI at the root of the 2.0 checkout. Browser changes stay on this page.");
  const checkLabel = i => i===0 ? t("第 8 个能进入", "Admit #8") : i===1 ? t("第 9 个被拒绝", "Reject #9") : t("人工确认提示文案","Review the message");
  const keys = () => group(t("选择一条验收项","Select a check"), model.checks.map((check,i)=>
    action("key",i,checkLabel(i),state.key===i)).join(""));
  const manual = () => {
    const current = state.project.manual;
    return `<div class="manual">${action("manual", current === "none" ? "pending" : "none",
      current === "none" ? t("＋ 加一项人工复核", "+ Add a human review") : t("− 移除人工项", "− Remove review"),undefined,"plain")}
      ${current !== "none" ? action("manual",current==="pending"?"reviewed":"pending",current==="pending" ? t("模拟人工勾选", "Simulate sign-off") : t("撤回勾选","Undo sign-off"),undefined,"plain") : ""}</div>`;
  };

  function spec() {
    const project = state.project;
    const parts = [
      [t("目标","Goal"), t("用户会得到什么？","What should the user get?"),
       t("用一句话说明结果。连接池最多容纳 8 个连接。实现方案留给 Agent。","State the outcome. The pool holds up to eight connections. Leave implementation choices to the agent.")],
      [t("验收","Acceptance"), t("怎样才能证明做到了？","What would prove it works?"),
       t("两个边界各有一个名字。第 8 个能进入，第 9 个会被拒绝。测试可以分别推翻这两条承诺。","Name each boundary. The eighth gets in. The ninth stays out. A test can challenge each promise separately.")],
      [t("相关文档","References"), t("到哪里核对细节？","Where can I check the details?"),
       t("链接能指向实现、设计稿或接口约定。链接只供查阅，改动外部文档后还要主动复核。","Point to the implementation, design or API. Links guide a reviewer. Recheck external documents separately when they change.")]
    ];
    const sections = model.spec(project).split("\n\n");
    intro(t("怎样才算完成？","What does “done” mean?"),
      t("人来写下承诺，Agent 选择实现和检查。评审时沿着证据找缺口。点选下面三段，看看哪些信息值得保留。","You define the promise. The agent chooses how to build and test it. Follow the evidence at review time. Explore the three sections."),
      `<div class="part-list">${parts.map(([name,detail],i)=>action("section", i, `<span>${fmt(i+1)}</span><span><b>${name}</b><small>${detail}</small></span>${arrow}`,state.section===i,"part")).join("")}</div>`,
      t("一次交付只写一份 Markdown。修复不改变目标的小错误，通常沿用已有规格。","One Markdown file per milestone. Reuse it for fixes that preserve the promise."));
    scene(`${legend("milestones/capacity.md",copyBtn("spec-source"))}
      <div class="desk">
        <div class="sheet">
          <div class="sheet-title"><span>#</span> Pool capacity</div>
          ${sections.slice(1).map((s,i)=>action("section", i, `<span class="md-label">${esc(s.split("\n")[0])}</span><span>${esc(s.split("\n").slice(1).join("\n"))}</span>`,state.section===i,"md-section")).join("")}
          <textarea id="spec-source" readonly hidden rows="13" aria-label="${t("复制里程碑原文","Copy the milestone text")}">${esc(model.spec(project))}</textarea>
        </div>
      </div>
      <div class="caption">${hint(project.manual==="none" || state.section!==1 ? parts[state.section][2] :
        t("提示文案留给人判断。打勾只能完成这条人工项。它还会修改规格，需要重新验证自动项。","A person reviews the message. A tick closes only that item. It changes the spec, so run the automated checks again."))}${manual()}</div>`,"paper-scene");
    local('agent-spec init capacity --name "Pool capacity"',t("在自己的项目根目录创建模板。已有同名文件时命令会保留原文。可加 --lang zh。","Create a template at your own project root. Existing files are preserved. Add --lang zh for Chinese headings."));
  }

  function binding() {
    if (state.key >= model.checks.length) state.key = 1;
    const project = state.project, i = state.key, check = model.checks[i];
    const options = [["bound","正常","Bound"],["missing","删掉注释","Missing"],["ignored","忽略","Ignored"],["duplicate","重复绑定","Duplicate"]];
    const mode = i === 0 ? "bound" : project.binding;
    const messages = {
      bound:t("键来自文件名和验收项。函数名可以不同，验证程序会查找真实的测试目标。","The key combines the filename and check. The function name may differ. The runner locates the compiled test target."),
      missing:t("没有注释指向 ninth。即使函数还在，下一次验证也会显示 skip。","No marker points to ninth. Even if the test exists, the next run will show skip."),
      ignored:t("找到了测试，但它没有执行。下一次验证会显示 skip。","The test is present but ignored. The next run will show skip."),
      duplicate:t("两个测试都声称负责 ninth。绑定不唯一，下一次验证会显示 uncertain。","Two tests claim the same key. The next run will report uncertain rather than guessing.")
    };
    const source = [
      mode==="missing" ? "" : "// @spec: capacity/" + check.key,
      "#[test]",mode==="ignored"?"#[ignore]":"",`fn ${check.test}() {`,
      `    let allowed = admits(${check.active});`,`    assert!(${check.expected?"":"!"}allowed);`,"}"
    ].filter(Boolean).join("\n");
    intro(t("验收项怎样绑定测试？","Which test checks this promise?"),
      t("切换验收项，沿着键找到对应的 Rust 函数。试着改坏 ninth 的绑定，看看即将缺少什么证据。","Choose a check to trace its key to a Rust function. Break the ninth binding to see what evidence would be missing."),
      keys()+group(t("调整 ninth 的绑定","Change the ninth binding"),options.map(([id,cn,en])=>action("binding",id,t(cn,en),project.binding===id)).join("")),
      t("每个键只绑定一个测试。多个键可以共享一次测试执行。","One test per key. Multiple keys can share a single test run."));
    scene(`${legend("capacity.md", fmt(i+1)+" / 02")}
      <div class="trace">
        <div class="ticket"><span class="key">${check.key}</span> ${check.label}</div>
        <div class="connector ${mode==="bound"?"":"unlinked"}"><i></i>${mode==="missing" ? t("没有绑定","No binding"): "capacity/"+check.key}</div>
        <div class="code-window"><div>src/lib.rs <span>${mode==="duplicate"?t("2 个绑定","2 bindings"):t("库测试","Library test")}</span></div>
          <pre><mark>${esc(mode==="missing"?"":source.split("\n")[0])}</mark>${esc(mode==="missing"?source:source.slice(source.indexOf("\n")))}</pre>
          ${mode==="duplicate"?`<pre class="duplicate">// @spec: capacity/ninth\n#[test] fn another_check() { assert!(!admits(8)); }</pre>`:""}
        </div>
        <div class="predicate"><span>active = ${check.active}</span>${arrow}<strong>${check.expected?t("应当允许", "Expect true"):t("应当拒绝", "Expect false")}</strong></div>
      </div><div class="caption">${hint(messages[mode])}</div>`);
    local(`cargo test --manifest-path examples/pool/Cargo.toml --lib -- tests::${check.test} --exact`,
      t("在仓库根目录单独运行这个 Rust 测试，确认实际执行了 1 项。单跑 Cargo 不会写入里程碑记录。","Run this Rust test at the repo root and check that one test ran. Cargo alone does not write a milestone receipt."));
  }


  function summary(view) {
    return `<span class="sum">${chip(view.state)}<strong>${view.passed}/${view.items.length} ${t("测试通过","passed")}</strong>${view.reviewed?` · ${view.reviewed} ${t("已复核","reviewed")}`:""}</span>`;
  }
  function serverBoard() {
    const n = state.active, rule = state.project.rule, p = model.probe(rule, n);
    const label = t(`已有 ${n} 个连接，第 ${n+1} 个${p.actual?"被接收":"被拒绝"}`,`${n} active. Request ${n+1} is ${p.actual?"accepted":"rejected"}.`);
    const verdict = p.actual === p.expected;
    const columns = Array.from({length: 9},(_,i)=>{
      const incoming = i === n;
      const kind = incoming ? (verdict ? (p.actual?"arrive":"block") : "bug") : i<n?"busy":"empty";
      const x = i*58 + (i===8 ? 19 : 0) + 18;
      return `<g class="tower ${kind}" transform="translate(${x} 42)">
          <path class="face" d="M0 14h31v88H0Z"/>
          <path class="edge" d="M31 14 47 2v88l-16 12Z"/>
          <path class="cap" d="M0 14 16 2h31L31 14Z"/>
          ${kind!=="empty"&&kind!=="block"?'<path class="grill" d="M7 24h17M7 29h17M7 34h17"/><circle cx="15" cy="89" r="3.5"/>':""}
          ${incoming?`<path class="signal" d="M21 -30v16m-7-7 7 7 7-7"/><path class="signal" d="${p.actual?"M7 60l6 6 11-14":"m8 51 15 15m0-15L8 66"}"/>`:""}
          <text x="16" y="127" text-anchor="middle">${fmt(i+1)}</text></g>`;
    }).join("");
    return `<div class="lab-board"><div class="board-header"><span>${t(`已占用 ${n} / 8`,`${n} / 8 active`)}</span>
        <strong class="${verdict?"":"alarm"}">${t(`第 ${n+1} 个 · ${p.actual?"放行":"拒绝"}`,`#${n+1} · ${p.actual?"admitted":"rejected"}`)}</strong></div>
        <svg class="servers" role="img" aria-label="${label}" viewBox="0 0 565 193">
          <defs><linearGradient id="lit" x1="0" y1="0" x2="0" y2="1"><stop stop-color="#e6ffaf"/><stop offset="1" stop-color="#9fd863"/></linearGradient></defs>
          <path d="M6 37V27h11M460 27h11v10M6 174v10h11M460 184h11v-10" stroke="#9bb9aa" fill="none"/>
          ${columns}
        </svg>
        <div class="probe-result">${code(`admits(${n}) = ${p.actual}`)}<span class="${verdict?"":"alarm"}">${verdict?t("符合预期","As expected"):t(`错误，应为 ${p.expected}`,`Mismatch, expected ${p.expected}`)}</span></div></div>`;
  }
  function verify() {
    const project = state.project, v = model.view(project);
    const rules = Object.keys(model.rules).slice(0,3).map(id=>action("rule",id,code(model.rules[id].code),project.rule===id)).join("");
    const reason = {
      stale:t("输入已改变，旧记录过期。再验证一次才能知道实际结果。","Inputs changed. The old receipt is stale. Verify to learn which checks still pass."),
      incomplete:t("有测试缺失、被忽略或绑定冲突。先回到绑定页修复 ninth。","A test is missing, ignored or ambiguous. Repair the ninth binding."),
      failed:t("发现了反例。点失败项查看证据，或恢复严格条件后再验证。","A counterexample. Inspect the failed check, or restore the strict limit and verify again."),
      verified:t("两条边界都通过。把 < 改成 <=，再看验收记录会发生什么。","Both boundaries pass. Try <= instead of < and watch the receipt change."),
      pending:project.receipt ? t("自动检查通过，还需要人确认文案。","The tests passed. The message still needs human review.") : t("先验证当前条件，再改一行代码，观察原来的证据。","Verify first. Then change one line and check the old receipt.")
    };
    intro(t("第 9 个能进来吗？","Try an input. Then verify."),
      t("拖动滑块，看看下一位能否进入。点击验证会检查固定的两个边界，和滑块停在哪里无关。","Move the slider to try a request. Verify always tests the same two boundaries, regardless of the slider."),
      group(t("改变实现","Edit the admission rule"),rules)+
      `<label class="range-label" for="active">${t("当前连接数","Active connections")}<output id="active-n">${state.active}</output></label>
       <input id="active" type="range" min="0" max="8" step="1" value="${state.active}">
       <div class="range-ends"><span>0</span><span>8</span></div>
       <div class="run-box">${action("verify","",`<span>▷</span> ${t(project.runs?"重新验证":"验证这份规格",project.runs?"Verify again":"Verify checks")}`,undefined,"primary")}<small>${t("模拟验证次数","Simulated runs")} · ${project.runs}</small></div>`,
       reason[v.state]);
    const result = v.items.map((item,i)=>action("inspect",i,`<span>${item.key ? code(item.key):"<b>☐</b>"}${checkLabel(i)}</span>${chip(item.verdict)}${arrow}`,undefined,"out-row")).join("");
    const fix = (project.binding !== "bound" || project.rule !== "correct") ? action("restore","",t("恢复原测试和实现","Restore code and tests"),undefined,"plain") : "";
    scene(`<div id="probe">${serverBoard()}</div>
      <div class="results"><div class="result-top"><b>${t("验收记录","Receipt")}</b>${summary(v)}</div>${result}
        <div class="result-tail">${project.manual!=="none"?manual():""}${fix}</div>
      </div>`,"runner");
    local(`agent-spec verify${pool}\nagent-spec status${pool}\nagent-spec report${pool}`, fromRepo());
  }
  function itemHint(item){
    const p = state.project;
    if (!item.key) return t("人工项直接读取 Markdown 的复选框。只有人能确认提示文案。","Manual items read the checkbox in Markdown. Only a person can review the message.");
    if(item.verdict === "stale") return t("输入变化使两个自动项一起过期。旧的测试结果不再算通过。","Both test results expired after an input changed. The old pass no longer counts.");
    if(item.verdict === "pending") return t("还没有本次验收记录。点击验证收集证据。","No receipt yet. Verify to collect evidence.");
    if(item.verdict === "skip") return p.binding==="ignored" ? t("测试被忽略，没有执行。","This test was ignored.") : t("找不到匹配的测试。","There is no matching test.");
    if(item.verdict === "uncertain") return t("两个测试匹配同一个键，无法确定绑定。","Two tests claim the same key. The binding is ambiguous.");
    const actual = model.probe(p.rule,item.active).actual;
    return `${code("tests::"+item.test)}<br>${code(`admits(${item.active}) = ${actual}`)} · ${t("预期","expected")} ${code(item.expected)}`;
  }
  function graph() {
    const p = state.project, v = model.view(p), mode = state.graph;
    const tabs = [["tasks","任务图","Tasks"],["modules","模块图","Modules"],["refs","调用者","Callers"]];
    const detail = {
      tasks:t("实线连接目标和验收项。点选节点查看这次结果对应的断言。","Follow the lines from a milestone to its checks. Pick a node to inspect the assertion."),
      modules:t("从 Rust 入口读直接声明的模块。虚线表示验收记录提供的测试文件位置。","Read direct module declarations from a Rust entry point. A dotted line marks an observed test location."),
      refs:t("来自原始示例的 SCIP 索引快照。反向查找一个符号的调用者，决定该回看哪些测试。","A SCIP snapshot of the original example. Find callers of a symbol to decide which tests merit review.")
    };
    const captions = {
      tasks:t("查看进度或报告只读记录，不会增加验证次数。","Status and report only read the receipt. The run count stays the same."),
      modules:t("模块声明只告诉你文件结构。测试位置来自已有记录，不能由文件名猜测。","Declarations show structure. Test locations come from the receipt, never from guessing a filename."),
      refs:t("查调用者需要匹配的语义索引。图里没有边也不能断言没人调用它。","Caller references need a matching semantic index. Missing edges cannot rule out callers.")
    };
    intro(t("结论从哪里来？","Follow the evidence."),
      t("同一份结果可以换个角度读。先看哪项没过，再看文件结构和调用关系。","Review the same run from different angles. Find an open check, its source file and its callers."),
      group(t("想看什么？","Choose a view"),tabs.map(([id,cn,en])=>action("graph",id,t(cn,en),mode===id)).join(""))+
      `<div class="readout">${summary(v)}<span>${t("模拟验证次数","Simulated runs")} · ${p.runs}</span></div>
      <div class="jump-row">${action("go","verify",t("回到验收实验","Open verification"),undefined,"plain")}${!p.receipt || v.state==="stale" ? action("verify","",t("现在验证","Verify now"),undefined,"compact"):""}</div>`,captions[mode]);
    const selected = Math.min(state.key, v.items.length-1);
    const item = v.items[selected];
    let tree, extra;
    if(mode==="tasks") {
      tree = `<div class="tree-root">Pool capacity ${chip(v.state)}</div>
        <div class="branches" style="--children:${v.items.length}">${v.items.map((c,i)=>action("key",i,`<b>${checkLabel(i)}</b>${chip(c.verdict)}`,selected===i,"leaf")).join("")}</div>`;
      extra = `<b>${esc(item.key?"capacity/"+item.key:t("人工复核","Human review"))}</b><p>${itemHint(item)}</p>`;
    } else if(mode==="modules") {
      const hasSource = v.items.some(x=>["pass","fail"].includes(x.verdict));
      tree = `<div class="tree-root">Pool capacity ${chip(v.state)}</div>
        <div class="link-line dotted">${t("验收记录","Receipt")}</div>
        <div class="leaf standalone">${hasSource?"src/lib.rs":t("暂时没有测试位置","No current test evidence")}</div>
        <div class="declaration">${code("src/lib.rs")}${arrow}<small>mod</small>${arrow}${code("tests")}</div>`;
      extra = `<b>src/lib.rs</b><p>${t("这个例子把测试放在同一文件的 tests 模块中。上方虚线查看记录，实线读取源码。","Tests live in the tests module of the same file. The dotted edge reads the receipt. The solid edge reads the source.")}</p>`;
    } else {
      const focus = selected===0 ? 0 : 1;
      tree = `<div class="reverse"><div class="branches">${model.checks.map((c,i)=>action("key",i,code(c.test+"()"),focus===i,"leaf")).join("")}</div>
        <div class="tree-root">pool::admits</div></div>`;
      extra = `<b>SCIP · src/lib.rs:${focus ? 20 : 13}</b><p>${code(model.checks[focus].test+"()")} → ${code("admits("+model.checks[focus].active+")")}</p>`;
    }
    scene(`${legend(tabs.find(a=>a[0]===mode)[zh?1:2],mode==="refs"?"rust-atlas refs":"agent-spec graph")}<div class="graph-paper">
      <div class="tree">${tree}</div></div><div class="inspector">${extra}</div>
      <div class="caption">${hint(detail[mode])}</div>`);
    const commands = {
      tasks:`agent-spec graph${pool}\nagent-spec report${pool}`,
      modules:`agent-spec graph${pool} --kind architecture`,
      refs:'rust-atlas build --code examples/pool --scip "$SCIP_INDEX"\nrust-atlas refs pool::admits --code examples/pool'
    };
    local(commands[mode],mode==="refs"? t("先安装 rust-atlas。将 SCIP_INDEX 指向同一份 examples/pool 源码的语义索引。","Install rust-atlas and set SCIP_INDEX to a semantic index of the same examples/pool source.") : fromRepo());
  }


  function challenge() {
    const ids = ["correct","short","inclusive","special"];
    const labels = [t("第 8 个","Admit #8"),t("第 9 个","Reject #9"),t("单调性","Monotonicity")];
    const fields = ["eighth","ninth","monotone"];
    const names = [t("原条件","Original"),t("少放一个","One too few"),t("多放一个","One too many"),t("给 12 开例外","Exception at 12")];
    const rule = state.counter;
    const result = model.challenge(rule);
    const caught = id => fields.some((k,i)=>state.tests[i]&&!model.challenge(id)[k]);
    const total = ids.slice(1).filter(caught).length;
    const any = state.tests.some(Boolean);
    const detail = !any ? t("没有启用的测试，任何变异都能漏过去。","With no active tests, every mutation slips through.")
      : rule==="correct" ? t("这是正确实现。所选测试应全部通过。","The original implementation passes all selected checks.")
      : rule==="special" ? (state.tests[2] ?
        t("已有 11 个时拒绝，已有 12 个时却放行。相邻的两个输入推翻了单调性。","Eleven active connections block entry, yet twelve admit another. This adjacent pair disproves monotonic rejection.") :
        t("只测 7 和 8，发现不了 12 的例外。打开单调性测试，看看 11 和 12。","Checking only 7 and 8 misses the exception at 12. Enable monotonicity and compare 11 with 12."))
      : rule==="short" ? t("只有 7 个连接时就拒绝了下一位。第 8 个连接的正例可以发现这个错误。","Seven active connections already block the next request. The eighth test catches this.")
      : t("已有 8 个连接时仍接受请求。拒绝第 9 个的反例能抓住这个等号。","Eight active connections still allow entry. The ninth test catches the extra equals sign.");
    intro(t("测试能发现哪些错？","Would your tests catch it?"),
      t("在独立副本中改变实现，保留原承诺。勾选测试，再点表格里的某个变异，观察哪个输入暴露了问题。","Change the code in a separate copy. Keep the promise fixed. Toggle tests, then pick a mutation to find a counterexample."),
      `<div class="switch-list">${labels.map((label,i)=>action("suite",i,`<span class="check-box">${state.tests[i]?"✓":""}</span><span><b>${label}</b><small>${[t("已有 7 个时放行","Allow when 7 are active"),t("已有 8 个时拒绝","Reject when 8 are active"),t("一旦拒绝，增加占用数仍拒绝","Once full, more load cannot admit anyone")][i]}</small></span>`,state.tests[i],"switch")).join("")}</div>`,
      t("只比较三个具体的错误，看看还漏掉什么。这里的结果不会改变上个实验的记录。","We try three specific faults. This exercise leaves the previous receipt alone."));
    const table = ids.map((id,row)=>{
      const values = model.challenge(id);
      return action("mutant",id,`<span>${names[row]}</span>${fields.map((key,i)=>{
        const enabled = state.tests[i];
        return `<span class="cell ${enabled ? values[key]?"good":"bad":"off"}">${!enabled?"—":values[key]?t("通过","Pass"):t("失败","Fail")}</span>`;
      }).join("")}`,rule===id,"matrix-row");
    }).join("");
    const strip = Array.from({length:14},(_,n)=>{
      const {actual,expected}=model.probe(rule,n);
      const selected = state.tests[0] && n===7 || state.tests[1] && n===8 || state.tests[2] && (result.first===n || result.first+1===n);
      return `<span class="unit ${actual?"yes":"no"} ${actual!==expected?"oops":""} ${selected?"hit":""}"><small>${n}</small><b>${actual?"✓":"×"}</b></span>`;
    }).join("");
    scene(`${legend(t("变异实验","Mutation experiment"),`<b>${total}/3 ${t("个错误被发现","mutations caught")}</b>`)}
      <div class="matrix">
        <div class="matrix-row matrix-top"><span>${t("选择实现","Implementation")}</span>${labels.map(x=>`<span>${x}</span>`).join("")}</div>${table}
      </div>
      <div class="sample-strip">
        <div class="probe-result">${code(model.rules[rule].code)}<b>${rule==="correct"?t("基线","Baseline"):caught(rule)?t("已捕获","Caught"):t("漏过","Missed")}</b></div>
        <div class="strip">${strip}</div>
        <p>${t("已有连接数 · ✓ 放行 / × 拒绝 · 红色表示行为错误","Active count · ✓ accept / × reject · red marks a wrong answer")}</p>
      </div><div class="caption">${hint(detail)}</div>`);
    local('cargo test --manifest-path "$practice/Cargo.toml" --lib -- tests::rejection_is_monotone --exact',
      t("先按手册第 5 章准备 practice 副本，加入单调性测试。它枚举 0 至 32 与后一位相邻的输入对。","Use the practice copy and the extra test in chapter 5. It compares each input from 0 through 32 with its successor."));
  }

  function skill() {
    const routes = [
      ["看看进度","Show progress","只读","Read only","status","查看已有记录","Read the receipt",
        "不重新跑测试。如果证据已过期，说明需要复验。","No tests run. A stale result calls for a new verification.",
        "agent-spec status"+pool, "ch06-evidence","graph"],
      ["修复错误","Fix a bug","承诺没变","Same promise","verify","沿用原验收项","Reuse the existing checks",
        "复现第 9 个连接被放行的问题，修复后用原测试验收。","Reproduce the ninth request slipping through. Fix it and rerun the original checks.",
        "agent-spec verify"+pool, "ch04-bindings","verify"],
      ["新增目标","New outcome","新承诺","New promise","init","一份新里程碑","One new milestone",
        "可配置上限改变了交付目标。先说明默认值和合法范围，再写验收项。","A configurable limit needs agreed defaults and valid ranges. Record the outcome and checks.",
        'agent-spec init configurable-limit --name "Configurable pool limit"', "ch02-milestone","spec"],
      ["查调用者","Find callers","跨模块影响","Code impact","rust-atlas","查语义引用","Trace semantic references",
        "模块图不够时，先准备与源码匹配的 SCIP，再查 refs。此操作不产生验收证据。","If a module map falls short, use a matching SCIP index. A reference graph cannot prove a check passed.",
        'rust-atlas build --code examples/pool --scip "$SCIP_INDEX"\nrust-atlas refs pool::admits --code examples/pool', "ch08-atlas","graph"],
      ["已有 AEL 规则","Existing AEL","长期约束","Durable rule","AEL","复用已有验收计划","Use the reviewed plan",
        "native 范围内带文件路径的 Rust 测试交给 agent-spec，最终由 AEL 判断。无需再写一份 Markdown。","For file-qualified native Rust tests, agent-spec reports evidence and AEL decides. No duplicate Markdown.",
        '"$AEL_BIN" assurance --evidence-schema\nagent-spec verify --ael "$AEL_BIN"', "ch09-ael","assurance"],
      ["检查操作顺序","Check ordering","时序","Interleavings","TLA+","枚举编辑时机","Explore edit timing",
        "在最后一次检查与保存之间修改代码，旧结果会被误报通过吗？用有限状态模型找反例。","What if code changes between the last check and the save? Look for a counterexample in a bounded model.",
        "scripts/formal/check.py --local fresh", "ch10-formal","assurance"],
      ["证明计数规则","Prove a rule","任意长度","Any length","Lean","检查所有有限列表","Reason over finite lists",
        "证明只要包含跳过项就不能通过。另用 Rust 测试确认实现与模型一致。","Prove a skipped item rules out acceptance. Rust tests separately check how the implementation behaves.",
        "scripts/formal/check.py --local skip", "ch10-formal","assurance"],
      ["写一份指南","Write a guide","面向读者","For readers","agent-docs","独立做文档评审","Review the documentation",
        "只需 Python 即可起草和检查 Markdown。先确定读者，再核对示例、本地链接与渲染效果。","Use Python to draft and check Markdown. Identify the reader, then check examples, links and the rendered page.",
        "agent-docs check README.md", "ch12-docs","documentation"],
      ["跟进多个项目","Track projects","只读","Read only","status --dashboard","打开进度看板","Open the dashboard",
        "在「示例」中选择 pool，点开「需关注」查看受阻原因。示例独立计数。要把其他项目计入工作区，请用 --project DIR。",
        "Choose pool under Examples and open Needs attention to inspect the blocker. Examples have their own totals. Use --project DIR to count another project in the workspace.",
        "target/debug/agent-spec status --dashboard --lang "+t("zh","en")+" --entry src/milestone/main.rs --example examples/pool",
        "ch06-evidence","dashboard"]
    ];
    const r = routes[state.task], index = zh ? 0 : 1;
    intro(t("这次该用什么工具？","Which tool fits this task?"),
      t("选一句你会说的话。入口技能先找已有承诺，再选择足以回答问题的检查。","Pick a request. The entry skill looks for an existing promise, then selects a check that can answer your question."),
      `<div class="route-list">${routes.map((x,i)=>action("task",i,x[index],state.task===i,"route")).join("")}</div>`,
      t("这里演示 Skill 的选择逻辑。真实任务由你的 Agent 结合项目约定判断。","This models the skill’s guidance. Your agent decides in the context of your project."));
    by("read").href = `book/${r[10]}.html`;
    const requirements = [
      t("在仓库根目录查看连接池示例。","From the repository root."),
      t("在仓库根目录验证修复后的示例。","Use the fixed example at the repository root."),
      t("从你自己的项目根目录创建里程碑。","Run in the root of your own project."),
      t("用 --atlas 安装，设置当前示例的 SCIP_INDEX。","Install with --atlas. Supply the example’s current SCIP_INDEX."),
      t("在已审查的 AEL 项目里使用本地 AEL_BIN。","Set AEL_BIN to the trusted AEL build in a reviewed project."),
      t("在本仓库使用 JDK、TLC、Python 3 和 Cargo，配置 TLA2TOOLS。","Use JDK, TLC, Python 3 and Cargo here. Set TLA2TOOLS."),
      t("在本仓库使用 Lean、Python 3 和 Cargo。","Use Lean, Python 3 and Cargo in this repository."),
      t("在仓库根目录用 --docs-only 单独安装文档工具。确保 ~/.local/bin 已加入 PATH。","Install with --docs-only and add ~/.local/bin to PATH. Run from the repository root."),
      t("在 RC3 仓库根目录运行 cargo build --locked。执行下方命令后，打开终端显示的本机地址。",
        "Run cargo build --locked at the root of the RC3 checkout. Run the command below and open the printed local URL.")
    ];
    const command = r[9];
    const lang = zh ? "zh" : "en";
    const links = {
      documentation: [`index.html?lang=${lang}#documentation`,t("选择文档读者","Choose a reader")],
      dashboard: [`dashboard.html?lang=${lang}`,t("打开看板示例","Try the dashboard")]
    };
    const link = links[r[11]];
    const jump = link ? `<a class="plain" href="${link[0]}">${link[1]}${arrow}</a>` :
      action("follow",r[11],t("打开对应实验","Open experiment")+arrow,undefined,"plain");
    scene(`${legend(t("Agent 如何选择","How the agent chooses"),"skills/agent-spec")}
      <div class="decision-map">
        <div class="prompt"><b>$agent-spec</b> ${r[index]}</div>
        <div class="route-wire"></div>
        <div class="router"><img src="mark.svg" alt="" width="27" height="27"><b>agent-spec</b><span>${r[2+index]}</span></div>
        <div class="route-wire"></div>
        <div class="destination"><b>${r[4]}</b><span>${r[5+index]}</span></div>
      </div>
      <div class="caption">${hint(r[7+index])}${jump}</div>`);
    local(command,requirements[state.task]);
  }


  function assurance() {
    const tab = state.experiment;
    const e = state.evidence, a = model.assess(e);
    const sections = [["ael","AEL"],["tlc","TLA+"],["lean","Lean"]];
    const tabs = group(t("切换实验","Experiment"), sections.map(([id,name])=>action("experiment",id,name,id===tab)).join(""));
    if(tab === "ael") {
      const choices = [
        ["rust","两个 Rust 集成测试","Two Rust tests"],["tlc","TLC 检查和变异","TLC and its mutation"],
        ["lean4","Lean 证明","Lean proof"],["mutations","Lean 变异记录","Lean mutation result"],["drift","改动已记录指纹的配置","Change a pinned config"]
      ];
      const switches = choices.map(([id,cn,en])=>action("evidence",id,`<span class="check-box">${e[id]?"✓":""}</span>${t(cn,en)}`,e[id],"switch")).join("");
      intro(t("测试都过了，还缺什么？","Tests passed. Is that enough?"),
        t("换到 agent-spec 自身的规则。AEL 要求两条关键义务都有独立证据。取消一项，观察哪条规则失去支持。","Now test agent-spec itself. The example AEL plan needs independent evidence for two obligations. Remove a record to see what loses support."),
        tabs+`<div class="switch-list evidence-picks">${switches}</div>`);
      const msg = e.drift ? t("配置发生漂移。旧证据无法支持当前版本，应先复核验证器。","The verifier changed. Review the pinned configuration before relying on old evidence.") :
        a.supported===2 ? t("同一版本的四条记录齐全，两项义务均获支持。试着去掉 Lean 的变异记录。","Four records from one revision support both checks. Try removing the Lean mutation result.") :
        !e.mutations && e.lean4 ? t("证明仍在，但缺少「把跳过算通过」的变异结果。缺证据与发现反例是两种结论。","The proof remains, but the skip mutation record is missing. Missing evidence is different from a counterexample.") :
        t("只有这项规则要求的全部证据齐备，才能支持它。仅有 Rust 测试，两项都不够。","Each obligation needs every required record. Rust tests alone satisfy neither obligation.");
      function gate(name, description, valid, claims) {
        return `<div class="gate"><div class="gate-heading"><b>${name}</b><span>${description}</span></div>
          <div class="gate-lines">${claims.map(([present,label])=>`<span class="${present?"on":"off"}">${present?"✓":"−"} ${label}</span>`).join("")}</div>
          <div class="wire"></div><strong class="gate-verdict ${valid?"ok":""}">${e.drift?t("待复核","Drift"):valid?t("✓ 证据完整","✓ Supported"):t("缺证据","Missing evidence")}</strong></div>`;
      }
      scene(`${legend("AEL / trustworthy_status","scope · native")}
        <div class="gates">
          <div class="gate-pair">
            ${gate("fresh",t("旧记录不能过关","Reject stale results"),a.fresh,[[e.rust,"Rust"],[e.tlc,"TLC"],[e.tlc,t("变异","Mutation")]])}
            ${gate("skip",t("跳过不能算通过","A skip cannot pass"),a.skip,[[e.rust,"Rust"],[e.lean4,"Lean"],[e.lean4&&e.mutations,t("变异","Mutation")]])}
          </div>
          <div class="join"></div>
          <div class="conclusion ${a.supported===2?"complete":""}">${e.drift?"drift/verifier-modified":`<b>${a.supported}/2</b> ${t("项义务获得支持","obligations supported")}`}</div>
        </div>
        <div class="caption">${hint(msg)}<div class="manual">${action("preset","rust",t("只保留 Rust","Only Rust"),undefined,"plain")}${action("preset","all",t("恢复完整证据","All evidence"),undefined,"plain")}</div></div>`);
      local('cargo build --locked --bin agent-spec\nbash scripts/check-ael-formal.sh "$AEL_BIN"',t("本例取自 scripts/formal/system.k。真实验收由指定的 AEL 程序判定。按手册附录 B 准备工具和 AEL_BIN。","Based on scripts/formal/system.k. AEL decides the real result. See appendix B for prerequisites and AEL_BIN."));
      by("read").href="book/appendix-b-walkthroughs.html";
      return;
    }
    const tlc=tab==="tlc", bad=state.unsafe;
    const rule = tlc ? t("读状态时核对指纹","Recheck on read") : t("跳过不计入通过","Exclude skips");
    const broken = tlc ? t("省略读取校验","Omit the recheck") : t("跳过也算通过","Count skips as passes");
    intro(tlc?t("修改恰好发生在保存前呢？","What if an edit slips in?"):t("一个跳过项能让验收通过吗？","Can a skipped test pass?"),
      tlc?t("一次成功运行，至多一次改变指纹的编辑。对照读取前后，理解为什么只在保存前检查还不够。","One successful run and at most one edit. Compare the read rules to see why checking just before saving falls short."):
      t("用最小列表 [skip] 挑战计数规则。真实证明覆盖任意长度的有效结果列表，前提是计数不溢出。","Challenge the count with [skip]. The actual proof covers valid finite lists, assuming no counter overflow."),
      tabs+group(t("改变一条规则","Change one rule"),action("unsafe","no",rule,!bad)+action("unsafe","yes",broken,bad)),
      tlc?t("TLC 在两种配置下各得到 9 个状态、12 条转换。这里只展示其中一条路径。","TLC found 9 states and 12 transitions in each configuration. This shows just one path."):
      t("Lean 检验数学模型。集成测试另行核对 Rust 实现。","Lean checks the mathematical model. Integration tests check its Rust implementation."));
    const trace = tlc ? [
      ["Finish",t("最后一次核对，输入相同","Last check. Inputs match.")],
      ["Edit",t("源码发生改变","Source changes.")],
      ["Publish",t("保存旧快照的结果","Save the previous snapshot.")],
      ["Read",bad?t("省略核对，直接计数","Use counts without checking."):t("比较当前输入与记录","Compare current inputs to the receipt.")]
    ] : [
      ["[skip]",t("共有一项，未过期","One item, current evidence.")],
      ["pass",bad?t("跳过也计数，得到 1","The skip counts as 1."):t("跳过不计数，得到 0","The skip contributes 0.")],
      ["reviewed",t("人工确认项为 0","No manual approvals.")],
      ["total",bad?"1 + 0 = 1":"0 + 0 ≠ 1"]
    ];
    scene(`${legend(tlc?"TLA+ / Freshness":"Lean / Acceptance",tlc?"NoStalePass":"rejectsSkip")}
      <div class="proof">${trace.map(([key,value],i)=>`<div class="proof-step"><span>${fmt(i+1)}</span>${code(key)}<div>${value}</div></div>`).join("")}
        <div class="conclusion ${!bad?"complete":""}">${bad?t("× 误报通过 · verified","× False pass · verified") : tlc ? t("✓ 识别过期 · stale","✓ Out of date · stale") : t("✓ 不予通过 · incomplete","✓ Blocked · incomplete")}</div>
      </div><div class="caption">${hint(bad?t("这个改动破坏了不变量，反例说明检查有用。","The mutation breaks the invariant. The counterexample shows why the check matters."):t("试着切换到错误规则，保持输入相同，观察结论是否改变。","Switch to the broken rule with the same inputs and compare the result."))}</div>`);
    local("scripts/formal/check.py --local "+(tlc?"fresh":"skip"), t("在仓库根目录运行。外部工具要求见手册第 10 章。","Run in the project root. See chapter 10 for tool requirements."));
  }

  const pages = [spec, binding, verify, graph, challenge, skill, assurance];
  function render() {
    pages[stage]();
    const detail = steps[stage];
    document.title=`${detail[zh?1:2]} · ${t("交互教程","Interactive guide")} · agent-spec 2.0 RC3`;
  }
  function layout() {
    const language = zh?"zh":"en";
    const home = `index.html?lang=${language}`;
    document.documentElement.lang=zh?"zh-Hans":"en";
    by("home").href=home;
    by("guide").textContent=t("中文手册","Guide (中文)");
    by("skip").textContent=t("跳到实验区","Skip to experiment");
    by("install").href=home+"#start";
    by("install").textContent=t("安装","Install");
    by("language").textContent=t("EN","中文");
    by("language").lang=zh?"en":"zh-Hans";
    by("reset").textContent=t("重置实验","Reset");
    by("trail").setAttribute("aria-label",t("选择一个实验","Choose an experiment"));
    by("trail").innerHTML = steps.map(([id,cn,en],i)=>`<a href="#${id}" ${stage===i?'aria-current="step"':""}><span>${fmt(i+1)}</span>${t(cn,en)}</a>`).join("");
    by("prev").href=stage?"#"+steps[stage-1][0]:home;
    by("prev").innerHTML=arrow+(stage?t("上一个","Back"):t("返回首页","Home"));
    const next=steps[stage+1];
    by("next").href=next?"#"+next[0]:home+"#start";
    by("next").innerHTML=(next?t("下一步 · ","Next · ")+next[zh?1:2]:t("在本地试用","Try locally"))+arrow;
    by("read").textContent=t("阅读对应章节 ↗","Read the guide (中文) ↗");
    by("disclosure").textContent=t("浏览器模拟 · 不读取你的项目，也不运行 Cargo、AEL 或证明工具。各实验可单独体验。","Browser simulation · No project access, Cargo, AEL or proof tools. Explore these examples in any order.");
    document.querySelector('meta[name="description"]').content=t("动手验收一个连接池，理解 agent-spec 如何把目标、测试与证据连起来。","Explore milestones, Rust tests, evidence and agent skills in a hands-on pool example.");
    render();
  }
  function navigate(move) {
    const id=location.hash.slice(1);
    stage = Math.max(0,steps.findIndex(step=>step[0]===id));
    by("local").replaceChildren();
    layout();
    if(move) {
      by("title").focus({preventScroll:true});
      window.scrollTo({top:0,behavior:"instant"});
    }
  }
  let timer;
  function notice(text) {
    by("announcement").textContent=text;
    document.querySelector(".notice").textContent=text;
    clearTimeout(timer);
    timer=setTimeout(()=>document.querySelector(".notice").textContent="",2200);
  }
  async function copy(id) {
    const target=by(id);
    try {await navigator.clipboard.writeText(target.textContent);notice(t("已复制","Copied"));}
    catch {
      if (!target.isConnected) return;
      if (target.id === "spec-source") {
        // file:// and embedded browsers may deny clipboard permission.
        target.hidden=false;
        target.addEventListener("blur", () => { target.hidden=true; }, {once:true});
        target.focus();
        target.select();
      } else {
        const range=document.createRange();
        range.selectNodeContents(target);
        const selection=window.getSelection();
        selection.removeAllRanges();
        selection.addRange(range);
      }
      notice(t("已选中文本，请使用复制快捷键。","Selected. Use your copy shortcut."));
    }
  }
  document.addEventListener("input",event=>{
    if(event.target.id!=="active")return;
    state.active=Number(event.target.value);
    by("active-n").textContent=state.active;
    by("probe").innerHTML=serverBoard();
    by("announcement").textContent=by("probe").querySelector(".servers").getAttribute("aria-label");
  });
  document.addEventListener("click",event=>{
    const btn=event.target.closest("button[data-do]");
    if(!btn)return;
    const {do:kind,value:v}=btn.dataset;
    const p=state.project;
    switch(kind){
      case "copy":return copy(v);
      case "section":state.section=Number(v);break;
      case "manual":p.manual=v;state.section=1;break;
      case "key":state.key=Number(v);break;
      case "binding":p.binding=v;state.key=1;break;
      case "rule":p.rule=v;state.active=v==="short"?7:8;break;
      case "restore":p.rule="correct";p.binding="bound";state.active=8;break;
      case "verify":{
        const exit=model.verify(p);
        notice(t(`模拟验证 #${p.runs} · 退出码 ${exit}`,`Simulation #${p.runs} · exit ${exit}`));
        break;
      }
      case "inspect":state.key=Number(v);state.graph="tasks";location.hash="graph";return;
      case "graph":state.graph=v;break;
      case "suite":state.tests[Number(v)]=!state.tests[Number(v)];break;
      case "mutant":state.counter=v;break;
      case "task":state.task=Number(v);break;
      case "evidence":state.evidence[v]=!state.evidence[v];break;
      case "experiment":state.experiment=v;state.unsafe=false;break;
      case "unsafe":state.unsafe=v==="yes";break;
      case "preset":state.evidence=model.fullEvidence();if(v==="rust")Object.assign(state.evidence,{tlc:false,lean4:false,mutations:false});break;
      case "follow":
        if(v==="graph")state.graph=state.task===3?"refs":"tasks";
        if(v==="assurance"){state.experiment=({4:"ael",5:"tlc",6:"lean"})[state.task];state.unsafe=false;}
        location.hash=v;return;
      case "go":location.hash=v;return;
      default:return;
    }
    const keyboard=event.detail===0;
    render();
    if(keyboard) {
      const focus=document.querySelector(`[data-do="${kind}"][data-value="${v}"]`)||document.querySelector(`[data-do="${kind}"]`)||by("title");
      focus.focus({preventScroll:true});
    }
    const feedback=by("scene").querySelector(".annotation, .result-top, .inspector");
    if(feedback && kind!=="verify")by("announcement").textContent=feedback.textContent;
  });
  by("skip").addEventListener("click",event=>{
    event.preventDefault();
    by("title").focus();
  });
  by("language").addEventListener("click",()=>{
    zh=!zh;
    const next=new URL(location.href);
    next.searchParams.set("lang",zh?"zh":"en");
    if(/^https?:$/.test(location.protocol))history.replaceState(null,"",next);
    layout();
  });
  by("reset").addEventListener("click",()=>{
    if(/^https?:$/.test(location.protocol)){
      const next=new URL(location.href);
      next.searchParams.delete("case");
      history.replaceState(null,"",next);
    }
    state=start();layout();notice(t("已恢复初始条件","Experiment reset"));
  });
  window.addEventListener("hashchange",()=>navigate(true));
  navigate(false);
})();
