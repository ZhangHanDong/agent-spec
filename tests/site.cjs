// Development only. See docs/releasing.md for the isolated jsdom setup.
"use strict";
const { JSDOM, VirtualConsole } = require("jsdom");
const { readFileSync, existsSync, mkdtempSync, rmSync, cpSync, writeFileSync } = require("node:fs");
const path = require("node:path");
const { tmpdir } = require("node:os");
const { test } = require("node:test");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const cli = path.resolve(process.env.AGENT_SPEC_BIN || "target/debug/agent-spec");
function pool(t) {
  const dir = mkdtempSync(path.join(tmpdir(), "pool-example-"));
  t.after(() => rmSync(dir, { force: true, recursive: true }));
  for (const file of ["Cargo.toml", "Cargo.lock", "milestones", "src"]) {
    cpSync(path.join("examples/pool", file), path.join(dir, file), { recursive: true });
  }
  return dir;
}
function hasChapter(href) {
  return existsSync(path.join("book/src", path.basename(href, ".html") + ".md"));
}
const read = (file) => readFileSync(file, "utf8");

function load(t, page, lang, section = "") {
  const errors = [];
  const logs = new VirtualConsole();
  logs.on("jsdomError", (err) => errors.push(err.message));
  const dom = new JSDOM(read("docs/" + page + ".html"), {
    url: "https://site.example/agent-spec/" + page + ".html?lang=" + lang + "#" + section,
    runScripts: "outside-only",
    virtualConsole: logs,
  });
  const { window: w } = dom,
    doc = w.document;
  w.HTMLElement.prototype.scrollIntoView = () => {};
  w.scrollTo = () => {};
  t.after(() => {
    w.close();
    assert.deepEqual(errors, []);
  });
  for (const script of doc.querySelectorAll("script[src]")) {
    w.eval(read("docs/" + script.getAttribute("src")));
  }
  const find = (sel) => {
    const el = doc.querySelector(sel);
    assert.ok(el, sel);
    return el;
  };
  const click = (sel) => find(sel).click();
  const text = (sel) => find(sel).textContent.trim();
  const all = (sel) => Array.from(doc.querySelectorAll(sel));
  return { w, all, doc, click, find, text };
}

for (const lang of ["en", "zh"]) {
  test(lang + " · verify homepage against actual CLI, toggle and inspect evidence", (t) => {
    const { find, text, click, all, doc } = load(t, "index", lang);
    assert.ok(find("[data-dashboard]").href.endsWith("dashboard.html?lang=" + lang));
    assert.ok(find('[data-dashboard="ael"]').href.endsWith("dashboard.html?lang=" + lang + "&view=ael"));
    const offline = find("#dashboard a[download]");
    assert.equal(offline.download, "agent-spec-dashboard.html");
    assert.equal(offline.getAttribute("href"), "dashboard.html");
    for (const provider of ["github","gitcode"]) {
      const name = "agent-spec-dashboard-" + provider + ".zip";
      assert.equal(find(`#publish-dashboard a[download="${name}"]`).getAttribute("href"),name);
    }
    assert.equal(text("#snippet"), read("examples/pool/milestones/capacity.md").trim());
    click('[data-view="test"]');
    assert.equal(text("#snippet"), read("examples/pool/src/lib.rs").trim());
    click('[data-view="result"]');
    assert.equal(find("#test-evidence").hidden, false);
    const example = pool(t);
    for (const state of ["pass", "fail"]) {
      if (state === "fail") click("#alternate");
      if (state === "fail") {
        const input = path.join(example, "src/lib.rs");
        writeFileSync(input, read(input).replace("active < 8", "active <= 8"));
      }
      const output = spawnSync(cli, ["verify", "capacity", "--lang", lang], {
        cwd: example,
        encoding: "utf8",
        env: { ...process.env, CARGO_NET_OFFLINE: "true", CARGO_TARGET_DIR: path.join(example, "target") },
      });
      assert.equal(output.status, state === "pass" ? 0 : 1, output.stderr);
      const expected = output.stdout.trim();
      assert.equal(text("#snippet"), expected);
      assert.equal(find('[data-lesson="verify"]').href.includes("ninth-fails"), state === "fail");
      assert.ok(text("#test-evidence").includes("tests::refuses_ninth"));
    }
    click("#language");
    assert.equal(doc.documentElement.lang, lang === "zh" ? "en" : "zh-Hans");
    click("#language");
    click('[data-view="spec"]');
    assert.equal(find("#test-evidence").hidden, true);
    for (const el of all("[data-step]")) {
      el.click();
      assert.ok(text("#map-title"));
      assert.ok(find("#map-link").href.includes("lang=" + lang));
    }
  });
  test(lang + " · documentation examples create eight bilingual drafts without Rust", (t) => {
    const { w, find, text, click, all } = load(t, "index", lang);
    const tmp = mkdtempSync(path.join(tmpdir(), "agent-docs-"));
    t.after(() => rmSync(tmp, { force: true, recursive: true }));
    const picker = find("#reader");
    assert.equal(all("#reader option").length, 8);
    for (const option of all("#reader option")) {
      picker.value = option.value;
      picker.dispatchEvent(new w.Event("change"));
      const lines = text("#doc-example").split("\n");
      assert.equal(lines[0], "bash install-skills.sh --codex --docs-only");
      const file = "docs/" + option.value + ".md";
      assert.equal(text("#doc-file"), file);
      const args = [
        "new",
        option.value,
        file,
        ...(lang === "zh" ? ["--lang", "zh"] : []),
        "--title",
        text("#doc-heading"),
      ];
      assert.equal(lines[2], "agent-docs " + args.slice(0, -1).join(" ") + ' "' + args.at(-1) + '"');
      assert.equal(lines[3], "agent-docs check " + file);
      const result = spawnSync(path.resolve("skills/agent-docs/scripts/agent-docs"), args, {
        cwd: tmp,
        encoding: "utf8",
      });
      assert.equal(result.status, 0, result.stderr);
      assert.ok(read(path.join(tmp, file)).startsWith("# " + text("#doc-heading") + "\n"));
    }
    click('[data-doc-source="zip"]');
    assert.ok(
      text("#doc-example").startsWith("unzip agent-docs.zip\nbash agent-docs/scripts/install.sh --codex\n"),
    );
    click('[data-doc-source="repo"]');
    click('[data-client="claude"]');
    assert.ok(text("#doc-example").startsWith("bash install-skills.sh --docs-only\n"));
    click("#withDocs");
    click("#withAtlas");
    click("#withFormal");
    assert.ok(text("#commands").includes("--atlas --formal --docs"));
    click('[data-client="cli"]');
    const langFlag = lang === "zh" ? " --lang zh" : "";
    assert.equal(text("#commands"), [
      "cargo install --locked agent-spec",
      "agent-spec --version",
      "agent-spec status" + langFlag,
      "agent-spec status --dashboard" + langFlag,
    ].join("\n"));
    click("#parallel");
    const parallel = text("#commands").split("\n");
    assert.ok(parallel[0].includes('--root "$HOME/.agent-spec-v2"'));
    assert.ok(parallel.slice(1).every(c => c.startsWith('"$HOME/.agent-spec-v2/bin/agent-spec" ')));
    click('[data-client="codex"]');
    assert.ok(text("#commands").includes("--codex --atlas --formal --docs"));
    click("#skillsOnly");
    assert.ok(text("#commands").includes("--codex --skills-only --formal"));
    assert.doesNotMatch(text("#commands"), /--atlas|--docs|agent-spec verify/);
    click('[data-client="claude"]');
    assert.ok(text("#commands").includes("bash install-skills.sh --skills-only --formal"));
    click("#skillsOnly");
    assert.ok(text("#commands").includes("--atlas --formal --docs"));
    for (const [change, task, gaps] of [
      ["before", "2/4", "21"],
      ["after", "4/4", "20"],
    ]) {
      click('[data-delivery="' + change + '"]');
      assert.equal(text("#delivery-task"), task);
      assert.equal(text("#delivery-gaps"), gaps);
    }
  });
  test(lang + " · skill routes link to the guide, documentation and dashboard", (t) => {
    const { find, click, text, all } = load(t, "learn", lang, "skill");
    const routes = all('[data-do="task"]').map(button => button.dataset.value);
    assert.equal(routes.length, 9);
    for (const id of routes) {
      click('[data-do="task"][data-value="' + id + '"]');
      const chap = find("#read").getAttribute("href");
      assert.ok(hasChapter(chap), chap);
      if (text(".destination b") === "agent-docs") {
        assert.equal(text("#command"), "agent-docs check README.md");
        assert.ok(find(".caption a").href.endsWith("lang=" + lang + "#documentation"));
      }
    }
    assert.equal(text(".destination b"), "status --dashboard");
    assert.equal(find("#read").getAttribute("href"), "book/ch06-evidence.html");
    assert.ok(find(".caption a").href.endsWith("dashboard.html?lang=" + lang));
    const [binary, ...args] = text("#command").split(" ");
    assert.equal(binary, "target/debug/agent-spec");
    assert.deepEqual(args, ["status","--dashboard","--lang",lang,"--entry","src/milestone/main.rs","--example","examples/pool"]);
    const result = spawnSync(cli, [...args, "--format", "json"], { encoding:"utf8" });
    assert.equal(result.status, 0, result.stderr);
    const {projects, examples} = JSON.parse(result.stdout);
    assert.equal(projects.length, 1);
    assert.equal(examples.length, 1);
    assert.ok(projects[0].groups.some(g => g.id === "dashboard"));
    assert.ok(examples[0].groups.some(g => g.id === "capacity"));
    assert.equal(examples[0].ael_reports[0].path, "ael.sample.json");
  });
  test(lang + " · every chapter renders its initial scenario", (t) => {
    for (const stage of ["spec", "binding", "verify", "graph", "challenge", "assurance"]) {
      const { find, text, all } = load(t, "learn", lang, stage);
      assert.ok(text("#title").length > 2);
      assert.ok(find('[aria-current="step"]').href.endsWith("#" + stage));
      assert.ok(hasChapter(find("#read").getAttribute("href")));
    }
  });
}
