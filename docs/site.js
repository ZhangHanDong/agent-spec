// A local illustration of examples/pool. The browser never invokes a tool.
(() => {
  const one = selector => document.querySelector(selector);
  const each = (selector, fn) => document.querySelectorAll(selector).forEach(fn);
  const initialSpec = one("#snippet").innerHTML;
  const initialTitle = document.title;
  const description = one('meta[name="description"]');
  const initialDescription = description.content;
  const language = new URL(location.href).searchParams.get("lang");
  let zh = language === "zh" || (!language && navigator.language.startsWith("zh"));
  let broken = false;
  let view = "spec";
  let client = "cli";
  let addedTests = true;
  let fromZip = false;
  const localize = (en, cn) => zh ? cn : en;
  const translations = new Map();
  each("[data-zh]", el => translations.set(el, el.textContent));

  function lessonHref(page) {
    // Carry the example result into the two views where readers can inspect it.
    const receipt = page === "verify" || page === "graph"
      ? "&case=" + (broken ? "ninth-fails" : "ninth-passes") : "";
    return `learn.html?lang=${zh ? "zh" : "en"}${receipt}#${page}`;
  }

  function showExample() {
    document.body.classList.toggle("broken", broken);
    each("[data-dashboard]", el => {
      el.href = "dashboard.html?lang=" + (zh ? "zh" : "en") + (el.dataset.dashboard === "ael" ? "&view=ael" : "");
    });
    each("[data-lesson]", el => { el.href = lessonHref(el.dataset.lesson); });
    each("[data-rule]", el => el.setAttribute("aria-pressed", (el.dataset.rule === "inclusive") === broken));
    one("#request").textContent = broken ? localize("Admitted", "放行") : localize("Rejected", "拒绝");
    one(".outcome use").setAttribute("href", broken ? "#cross" : "#tick");
    one(".outcome span").textContent = (broken ? "1/2" : "2/2") + localize(" passed", " 通过");
    one(".hint").textContent = broken
      ? localize("Example · With 8 active, the ninth slips through.", "示例演示 · 已有 8 个连接，第 9 个仍被放行。")
      : localize("Interactive example · Change the rule to test connection 9.", "示例演示 · 切换条件，观察第 9 个连接。");
    each("[data-view]", el => el.setAttribute("aria-pressed", el.dataset.view === view));
    one("#filename").textContent = {
      spec: "milestones/capacity.md", test: "src/lib.rs", result: "agent-spec verify capacity" + (zh ? " --lang zh" : "")
    }[view];
    one("#alternate").textContent = broken
      ? localize("Restore the limit", "恢复正确条件")
      : localize("Try the broken rule", "试试错误条件");
    one("#test-evidence").hidden = view !== "result";
    const snippet = one("#snippet");
    if (view === "spec") {
      snippet.innerHTML = initialSpec;
    } else if (view === "test") {
      const rule = broken ? '<mark class="fail">active &lt;= 8</mark>' : '<mark>active &lt; 8</mark>';
      snippet.innerHTML = `<code>/// Whether a pool with this many active connections can accept one more.
<b>pub fn</b> admits(active: u32) -&gt; bool {
    ${rule}
}

#[cfg(test)]
<b>mod</b> tests {
    use super::admits;

    <b>// @spec: capacity/eighth</b>
    #[test]
    fn admits_eighth() {
        let allowed = admits(7);
        assert!(allowed);
    }

    <b>// @spec: capacity/ninth</b>
    #[test]
    fn refuses_ninth() {
        let allowed = admits(8);
        assert!(!allowed);
    }
}</code>`;
    } else {
      const headline = broken
        ? localize("Milestone failed · 1/2 confirmed · 1 open", "验收未通过 · 已确认 1/2 项，剩余 1 项")
        : localize("Milestone verified · 2/2 confirmed", "验收通过 · 已确认 2/2 项");
      const pass = localize("Test passed", "测试通过");
      const fail = localize("Test failed", "测试失败");
      const eighth = `  <mark>${pass}</mark> · Admit the eighth connection.`;
      const ninth = `  ${broken ? '<mark class="fail">'+fail+'</mark>' : '<mark>'+pass+'</mark>'} · Reject the ninth connection.`;
      const lines = ["<b>capacity  Pool capacity</b>", headline, ...(broken ? [ninth, eighth] : [eighth, ninth])];
      if (broken) lines.push("",
        localize("- Inspect the failing test before judging the behavior.", "- 查看失败测试，确认哪项行为不符合预期。"),
        localize("- From the project root, run ", "- 在项目根目录运行 ") + "`agent-spec verify capacity`");
      snippet.innerHTML = "<code>" + lines.join("\n") + "</code>";
    }
  }

  // Counts from AEL's two bundled Tokio delivery snapshots. Task and
  // project use different denominators. Neither snapshot is a live run.
  function showDelivery() {
    each("[data-delivery]", el => el.setAttribute("aria-pressed", (el.dataset.delivery === "after") === addedTests));
    one("#delivery-task").textContent = addedTests ? "4/4" : "2/4";
    one("#delivery-gaps").textContent = addedTests ? "20" : "21";
    one("#delivery-note").textContent = addedTests
      ? localize("The four selected cases have evidence. The project still has 20 critical gaps.",
                 "本次选中的四个场景都有了证据，整个项目仍有 20 个关键缺口。")
      : localize("Two of the four selected cases have evidence. The project has 21 critical gaps.",
                 "本次选中的四个场景有两个得到验证，整个项目有 21 个关键缺口。");
  }
  each("[data-delivery]", el => el.addEventListener("click", () => {
    addedTests = el.dataset.delivery === "after";
    showDelivery();
  }));

  function showDocumentation() {
    const pages = {
      "how-to": ["How-to", "操作指南", "Retry when the pool is full", "满员后怎样重试",
        "Release one connection. With seven active connections, retry the request. The new connection fills the last slot.",
        "先释放一个连接。确认当前连接数降到 7，再发送一次请求。请求成功后，连接数回到 8。"],
      reference: ["Reference", "参考手册", "Admission function", "连接准入函数",
        "admits(active: u32) returns a boolean. It returns true for 0 through 7 active connections and false for 8 or more.",
        "admits(active: u32) 返回布尔值。当前有 0 至 7 个连接时返回 true，有 8 个或更多连接时返回 false。"],
      internals: ["Internals", "内部实现", "Where the limit is enforced", "上限在哪里生效",
        "In src/lib.rs, admits compares the active count with 8. The caller passes the count before admission. Inspect both boundary tests when changing the limit.",
        "src/lib.rs 中的 admits 把接入前的连接数与 8 比较。调整上限时，一起检查最后一个空位和满员两种情况。"],
      tutorial: ["Tutorial", "教程", "Catch a boundary error", "找出边界错误",
        "Run the pool example with the original rule, then change < to <= in a copy. Verify again. Only the ninth request should fail its check.",
        "先用原始条件运行连接池示例，再到副本中把 < 改成 <=。重新验收，这次只有第九个请求的检查应当失败。"],
      explanation: ["Explanation", "原理说明", "Why the comparison is strict", "为什么用小于号",
        "The count describes the pool before the request. When eight connections are active, admitting one more would raise the total to nine.",
        "传进来的数字是这次请求之前的连接数。已有 8 个连接时再放行一个，总数就会变成 9。"],
      adr: ["Decision record", "架构决策记录", "Reject or queue requests", "拒绝还是排队",
        "Example decision for this model. Reject a request at capacity. A queue could smooth bursts but would introduce ordering and cancellation rules.",
        "示例决策是满员时直接拒绝。排队可以缓解突发请求，也会引入等待顺序和取消规则。"],
      "code-standard": ["Code standard", "编码规范", "Test both sides of a limit", "同时验证边界两侧",
        "For each capacity rule, test the last free slot and the first rejected request. With a limit of eight, use active counts of seven and eight.",
        "每条容量规则都要测试最后一个空位和首次拒绝。上限为 8 时，分别传入 7 和 8。"],
      landing: ["Landing page", "导览页", "Pool guide", "连接池指南",
        "Start with the boundary tutorial. For a full pool, follow the retry guide. To change the limit, read the implementation notes.",
        "首次使用先看边界实验。遇到满员请读重试指南。需要改动上限时，请看内部实现。"]
    };
    const kind = one("#reader").value;
    const [type, label, title, heading, body, example] = pages[kind];
    const filename = `docs/${kind}.md`;
    one("#doc-file").textContent = filename;
    one("#doc-kind").textContent = localize(type, label);
    one("#doc-heading").textContent = localize(title, heading);
    one("#doc-copy").textContent = localize(body, example);
    const codex = client === "claude" ? "" : " --codex";
    each("[data-doc-source]", el => el.setAttribute("aria-pressed", (el.dataset.docSource === "zip") === fromZip));
    const context = fromZip
      ? localize("Run in a folder containing the downloaded ZIP.", "在存放下载包的目录运行。")
      : localize("Run at the repository root.", "在仓库根目录运行。");
    one("#doc-explain").textContent = context + localize(
      " The first check flags draft markers. Fill the outline, check again and ask a reader to try it.",
      "模板初次检查会标出待填内容。补齐后再检查，并请读者跟做。");
    one("#doc-example").textContent = [
      ...(fromZip ? ["unzip agent-docs.zip", `bash agent-docs/scripts/install.sh${codex}`]
        : [`bash install-skills.sh${codex} --docs-only`]),
      'export PATH="$HOME/.local/bin:$PATH"',
      `agent-docs new ${kind} ${filename}${zh ? " --lang zh" : ""} --title "${localize(title, heading)}"`,
      `agent-docs check ${filename}`
    ].join("\n");
  }
  one("#reader").addEventListener("change", showDocumentation);
  each("[data-doc-source]", el => el.addEventListener("click", () => {
    fromZip = el.dataset.docSource === "zip";
    showDocumentation();
  }));

  let step = 0;
  function showProcess() {
    const path = [
      ["What must stay true?", "什么行为不能变？",
       "Write the visible outcome first. The pool must reject the ninth request even if the agent changes how slots are counted.",
       "先写用户能观察到的结果。Agent 可以换一种计数方式，但已有 8 个连接时仍须拒绝新请求。",
       "- `ninth` Reject the ninth connection.", "spec"],
      ["Which test could prove us wrong?", "哪个测试能推翻承诺？",
       "The key links the promise to a Rust assertion. Test the state just before the ninth request, with eight slots occupied.",
       "用键把承诺连到一条 Rust 断言。检查第 9 个请求到来之前的状态，此时 8 个名额已经用完。",
       "// @spec: capacity/ninth\n#[test]\nfn refuses_ninth() {\n    let allowed = admits(8);\n    assert!(!allowed);\n}", "binding"],
      ["What actually ran?", "实际检查了什么？",
       "Run the two bound tests. Ignored, missing or ambiguous tests leave a gap. A successful build alone cannot close it.",
       "运行绑定的两项测试。有测试被忽略、找不到或绑定冲突时，验收仍有缺口。仅凭构建成功无法确认行为。",
       "agent-spec verify capacity --code examples/pool", "verify"],
      ["Does the result still apply?", "这份记录还能用吗？",
       "The local receipt ties observed outcomes to the inputs. Edit the code and status marks old results stale until you verify the new version.",
       "本地记录把结果和当时的输入关联起来。修改源码后再看状态，旧证据会过期。要判断新版本的行为，需要重新验证。",
       ".agent-spec/milestones/capacity.json\nagent-spec status capacity --code examples/pool", "graph"],
      ["What still needs a human?", "人还需要判断什么？",
       "Review the failing assertion or an unconfirmed manual item. Reuse the existing report. Decide whether these tests protect the right promise.",
       "沿报告找到失败的断言和未确认的人工项，判断测试有没有守住真正重要的行为。读报告时无需再跑一遍。",
       "agent-spec report capacity --code examples/pool", "graph"]
    ];
    const [title, name, copy, text, sample, page] = path[step];
    each("[data-step]", el => el.setAttribute("aria-pressed", Number(el.dataset.step) === step));
    one("#map-title").textContent = localize(title, name);
    one("#map-copy").textContent = localize(copy, text);
    one("#map-example").textContent = sample;
    one("#map-link").dataset.lesson = page;
    one("#map-link").href = lessonHref(page);
    one("#map-link span").textContent = localize("Try this step", "动手试一试");
  }
  each("[data-step]", el => el.addEventListener("click", () => {
    step = Number(el.dataset.step);
    showProcess();
  }));

  function install() {
    showDocumentation();
    const cli = client === "cli";
    each("[data-client]", el => el.setAttribute("aria-pressed", el.dataset.client === client));
    const parallel = cli && one("#parallel").checked;
    const skillsOnly = !cli && one("#skillsOnly").checked;
    each(".options input", el => {
      el.disabled = cli ? el.id !== "parallel" : el.id === "parallel" ||
        (skillsOnly && ["withDocs","withAtlas"].includes(el.id));
      el.closest("label").hidden = el.disabled;
    });
    const withDocs = !skillsOnly && one("#withDocs").checked;
    const flags = [
      client === "codex" && "--codex",
      skillsOnly && "--skills-only",
      !skillsOnly && one("#withAtlas").checked && "--atlas",
      one("#withFormal").checked && "--formal",
      withDocs && "--docs"
    ].filter(Boolean);
    const bin = parallel ? '"$HOME/.agent-spec-v2/bin/agent-spec"' : "agent-spec";
    const lang = zh ? " --lang zh" : "";
    const commands = cli ? [
      parallel ? 'cargo install --locked --version 2.0.0 --root "$HOME/.agent-spec-v2" agent-spec'
        : "cargo install --locked agent-spec",
      bin + " --version",
      bin + " status" + lang,
      bin + " status --dashboard" + lang
    ] : [
      "git clone --branch v2.0.0 https://github.com/ZhangHanDong/agent-spec.git",
      "cd agent-spec",
      ["bash install-skills.sh", ...flags].join(" "),
      ...(withDocs ? ['export PATH="$HOME/.local/bin:$PATH"', "agent-docs check README.md"] : []),
      "agent-spec --version",
      ...(skillsOnly ? [] : ["agent-spec verify capacity --code examples/pool"])
    ];
    one("#commands").textContent = commands.join("\n");
    const directory = client === "codex" ? "~/.codex/skills" : "~/.claude/skills";
    one("#destination").textContent = cli
      ? localize("Run these commands in your project. Open the local URL printed by the CLI. Press Ctrl+C to stop.",
                 "在你的项目根目录运行这些命令。打开终端打印的本机地址，按 Ctrl+C 停止看板。")
      : localize(`Skills go to ${directory} by default. Restart your agent session to load them.`,
                 `技能默认安装到 ${directory}。重新打开 Agent 会话即可加载。`);
  }

  function translate() {
    document.documentElement.lang = zh ? "zh-Hans" : "en";
    document.title = localize(initialTitle, "agent-spec 2.0 · 一个里程碑，一份规格");
    description.content = localize(initialDescription, "用 Markdown 写下里程碑，绑定关键 Rust 测试，让 Agent 按需选择检查并展示验收证据。");
    translations.forEach((en, el) => { el.textContent = localize(en, el.dataset.zh); });
    each("[data-label-zh]", el => {
      el.dataset.labelEn ||= el.getAttribute("aria-label");
      el.setAttribute("aria-label", localize(el.dataset.labelEn, el.dataset.labelZh));
    });
    one("#language").textContent = localize("中文", "EN");
    one("#language").lang = localize("zh-Hans", "en");
    showExample();
    showProcess();
    showDelivery();
    install();
  }

  one("#language").addEventListener("click", () => {
    zh = !zh;
    translate();
    if (location.protocol === "https:" || location.protocol === "http:") {
      const url = new URL(location.href);
      url.searchParams.set("lang", zh ? "zh" : "en");
      history.replaceState(null, "", url);
    }
  });
  each("[data-rule]", el => el.addEventListener("click", () => {
    broken = el.dataset.rule === "inclusive";
    showExample();
  }));
  each("[data-view]", el => el.addEventListener("click", () => {
    view = el.dataset.view;
    showExample();
  }));
  one("#alternate").addEventListener("click", () => {
    broken = !broken;
    view = "result";
    showExample();
  });
  each("[data-client]", el => el.addEventListener("click", () => {
    client = el.dataset.client;
    install();
  }));
  each(".options input", el => el.addEventListener("change", install));

  let noticeTimer;
  each("[data-copy]", button => button.addEventListener("click", async () => {
    const target = document.getElementById(button.dataset.copy);
    const notice = one(".notice");
    try {
      await navigator.clipboard.writeText(target.textContent);
      notice.textContent = localize("Copied", "已复制");
    } catch {
      const range = document.createRange();
      range.selectNodeContents(target);
      const selection = window.getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      notice.textContent = localize("Text selected. Use your copy shortcut.", "已选中文本，请使用复制快捷键。");
    }
    clearTimeout(noticeTimer);
    noticeTimer = setTimeout(() => { notice.textContent = ""; }, 2600);
  }));

  function restoreSection() {
    const target = document.getElementById(location.hash.slice(1));
    if (target?.matches("details")) {
      target.open = true;
      target.scrollIntoView();
    }
  }
  translate();
  window.addEventListener("hashchange", restoreSection);
  restoreSection();
})();
