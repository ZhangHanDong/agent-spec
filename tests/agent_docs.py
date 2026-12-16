"""Exercise a copy of the skill outside the Rust workspace."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


class AgentDocs(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix="standalone docs ")
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name).resolve()
        self.project = self.root / "plain project"
        self.project.mkdir()
        self.skill = self.root / "agent-docs"
        shutil.copytree(Path(__file__).resolve().parents[1] / "skills/agent-docs", self.skill)
        self.bin = self.root / "bin"
        self.bin.mkdir()
        self.env = dict(HOME=str(self.root), PATH=str(self.bin), PYTHONUTF8="1")
        self.tool = self.skill / "scripts/agent-docs"

    def call(self, *args, code=0):
        result = subprocess.run([sys.executable, str(self.tool), *args],
                                cwd=self.project, env=self.env, capture_output=True, text=True)
        self.assertEqual(result.returncode, code, result)
        return result.stdout

    def report(self, *args, code=0):
        body = json.loads(self.call("check", "--json", *args, code=code))
        self.assertEqual(body["exit"], code)
        return body

    def test_create_draft_fill_and_recheck_each_type(self):
        for index, kind in enumerate("tutorial how-to reference explanation internals adr code-standard landing".split()):
            file = self.project / f"docs/{kind}.md"
            zh = index % 2
            self.call("new", kind, str(file), "--title", "试读", "--lang", "zh" if zh else "en")
            draft = file.read_text()
            self.assertTrue(draft.startswith("# 试读\n"))
            marker = "待定" if zh else "TODO"
            self.assertIn(marker, draft)
            self.assertGreaterEqual(draft.count("## "), 3)
            self.assertEqual(len(self.report(str(file), code=1)["findings"]), draft.count("## "))
            self.call("new", kind, str(file), "--title", "replacement", code=2)
            self.assertEqual(draft, file.read_text())
            file.write_text(draft.replace(marker, "Done."))
        self.assertEqual(self.report()["files"], 8)
        self.assertEqual(list(self.project.iterdir()), [self.project / "docs"])

    def test_local_links_and_prose(self):
        (self.project / "a b.md").write_text("Done")
        (self.project / "README.md").write_text(
            "[one](a%20b.md#ok) [two](<a b.md>) [remote](https://invalid.example/test)\n"
            "`TODO` `[example](gone.md)`\n~~~~sh\nTODO\n~~~\n[example](gone.md)\n~~~~\n"
            "`TBD` and 待定\n空　格\n损坏\ufffd\n[bad](missing.md#here)\n")
        report = self.report(code=1)
        self.assertEqual([(r["line"], r["rule"]) for r in report["findings"]], [
            (8, "zh-no-unresolved-placeholder"), (9, "zh-no-fullwidth-space"),
            (10, "zh-no-replacement-char"), (11, "missing-local-link")])
        self.assertEqual(report["findings"][-1]["message"], "missing.md")
        self.assertTrue(all(t["state"] == "disabled" for t in report["tools"]))
        self.assertIn("README.md:11", self.call("check", code=1))

    def test_paths_and_unreadable_inputs(self):
        self.assertIn("error", self.report(code=2))
        self.call("new", "adr", "oops.txt", "--title", "bad", code=2)
        self.call("new", "adr", "oops.md", "--title", "line\nbreak", code=2)
        for folder in ["docs", "docs/target", "docs/node_modules", "other"]:
            (self.project / folder).mkdir()
        (self.project / "docs/review-template.md").write_text("TODO\n")
        for folder in ["docs/target", "docs/node_modules", "other"]:
            (self.project / folder / "hidden.md").write_text("TODO\n")
        (self.project / "docs/nested").symlink_to(self.project / "other")
        self.assertEqual(self.report("docs", "docs/review-template.md")["files"], 1)
        self.assertIn("error", self.report("docs/nested", code=2))
        self.assertIn("error", self.report("missing", code=2))
        (self.project / "broken.md").write_bytes(b"\xff")
        self.assertIn("error", self.report("broken.md", code=2))

    def test_optional_external_checks_require_explicit_choice(self):
        path = self.project / "docs/x [1]; echo hello.md"
        path.parent.mkdir()
        path.write_text("A page.\n")
        self.assertEqual({t["state"] for t in self.report("--external", "available")["tools"]}, {"missing"})
        self.report("--external", "required", code=2)
        for name, rc in [("harper-cli", 1), ("markdownlint-cli2", 0), ("lychee", 0)]:
            tool = self.bin / name
            tool.write_text('#!/bin/sh\nprintf "%s\\n" "$@"\necho yes >> "$HOME/ran"\nexit ' + str(rc))
            tool.chmod(0o755)
        self.report()
        self.assertFalse((self.root / "ran").exists())
        rows = self.report("--external", "required", code=1)["tools"]
        self.assertEqual([r["state"] for r in rows], ["failed", "passed", "passed"])
        self.assertEqual([r["output"].splitlines()[-1] for r in rows],
                         [str(path), ":" + str(path), str(path)])
        self.assertEqual(self.report("--external", "required", "--harper-advisory")["tools"][0]["state"], "advisory")
        (self.bin / "harper-cli").write_text("#!/bin/sh\nexit 2\n")
        self.report("--external", "required", "--harper-advisory", code=1)

    def test_install_from_detached_copy(self):
        env = dict(self.env, PATH=os.environ["PATH"], CODEX_HOME=str(self.root / "codex home"))
        def install(code):
            result = subprocess.run(["bash", str(self.skill / "scripts/install.sh"), "--codex"],
                                    env=env, cwd=self.project, capture_output=True, text=True)
            self.assertEqual(result.returncode, code, result)
        install(0)
        install(0)
        self.tool = self.root / ".local/bin/agent-docs"
        self.assertTrue(os.access(self.tool, os.X_OK))
        dest = self.root / "codex home/skills/agent-docs"
        self.assertTrue((dest / "references/style.md").exists())
        self.tool.write_text("unrelated")
        install(2)
        self.assertEqual(self.tool.read_text(), "unrelated")
        self.tool.unlink()
        install(0)
        shutil.rmtree(self.skill)
        (self.project / "README.md").write_text("# Reader\n")
        self.assertEqual(self.report()["files"], 1)
        self.assertEqual((dest / "scripts/agent-docs").read_bytes(), self.tool.read_bytes())


if __name__ == "__main__":
    unittest.main()
