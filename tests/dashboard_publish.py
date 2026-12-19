"""Run both publishing paths against disposable projects and a local Git remote."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
BUILD = ROOT / "scripts/build-dashboard.sh"
PUSH = ROOT / "scripts/publish-gitcode-dashboard.sh"
BIN = Path(os.getenv("AGENT_SPEC_BIN", ROOT / "target/debug/agent-spec")).resolve()


class Publish(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory(prefix="agent spec publish ")
        self.addCleanup(work.cleanup)
        self.root = Path(work.name).resolve()
        self.repo = self.root / "source"
        self.repo.mkdir()
        self.site = self.root / "page"
        self.env = {k: v for k, v in os.environ.items()
                    if not k.startswith(("GIT_", "DASHBOARD_", "ATOMGIT_", "CARGO_TARGET_DIR"))}
        self.env.update(AGENT_SPEC_BIN=str(BIN), GIT_CONFIG_GLOBAL=os.devnull,
                        GIT_CONFIG_NOSYSTEM="1", GIT_ALLOW_PROTOCOL="file",
                        CARGO_NET_OFFLINE="true", RUNNER_TEMP=str(self.root))

    def command(self, *args, code=0, **env):
        p = subprocess.run(args, env={**self.env, **env}, cwd=self.repo,
                           capture_output=True, text=True, timeout=120)
        self.assertEqual(p.returncode, code, (p.stdout, p.stderr))
        return p.stdout.strip()

    def snapshot(self):
        self.assertEqual(list(self.site.iterdir()), [self.site / "index.html"])
        html = (self.site / "index.html").read_text()
        self.assertIn("connect-src 'none'", html)
        self.assertNotIn("PRIVATE", html)
        return json.loads(html.split('id="snapshot">')[1].split("</script>")[0])["projects"][0]

    def test_non_rust_project_without_code_execution(self):
        project = self.repo / "Sub Project"
        project.mkdir()
        (project / "tasks.md").write_text("- [x] Document")
        (project / "a list.md").write_text("- [ ] Review")
        (project / "b.md").write_text("- [!] Blocked")
        (project / ".env").write_text("PRIVATE")
        (project / "build.rs").write_text('compile_error!("Never build me");')
        shutil.copy(ROOT / "examples/pool/ael.sample.json", project / "report.json")
        self.command("bash", BUILD, self.site, DASHBOARD_ROOT="Sub Project", DASHBOARD_LANG="zh",
                     DASHBOARD_TASKS="a list.md\r\nb.md\n", DASHBOARD_AEL_REPORTS="report.json")
        data = self.snapshot()
        self.assertEqual(len(data["groups"]), 3)
        self.assertEqual(data["ael_reports"][0]["assurance"]["coverage"]["critical_gaps"], 1)
        self.assertFalse((project / "target").exists())
        self.command("bash", BUILD, self.site, code=2)
        self.assertEqual(self.snapshot(), data)

    def test_explicit_roadmap_uses_the_selected_project(self):
        project = self.repo / "Demo"
        (project / "milestones").mkdir(parents=True)
        pool = ROOT / "examples/pool"
        shutil.copy(pool / "milestones/capacity.md", project / "milestones/capacity.md")
        shutil.copy(pool / "roadmap.json", project / "release plan.json")
        self.command("bash", BUILD, self.site, DASHBOARD_ROOT="Demo",
                     DASHBOARD_ROADMAP="release plan.json")
        html = (self.site / "index.html").read_text()
        plan = json.loads(html.split('id="snapshot">')[1].split("</script>")[0])["roadmap"]
        self.assertEqual(plan["totals"]["tasks"], 1)
        self.assertEqual(plan["totals"]["delivered"], 0)
        self.assertFalse((project / ".agent-spec").exists())

    def test_invalid_inputs_stop_before_upload(self):
        (self.repo / "tasks.md").write_text("- [ ] Review")
        (self.repo / "outside").symlink_to(self.root, target_is_directory=True)
        for env in [dict(DASHBOARD_ROOT="outside"), dict(DASHBOARD_AEL_REPORTS="not-found.json"),
                    dict(DASHBOARD_ROADMAP="invalid.json"), dict(DASHBOARD_ROADMAP="../plan.json"),
                    dict(DASHBOARD_ROOT=".."), dict(DASHBOARD_VERIFY="x;touch injected"),
                    dict(DASHBOARD_TASKS="$(touch injected).md"), dict(DASHBOARD_LANG="fr")]:
            self.command("bash", BUILD, self.site, code=2, **env)
            self.assertFalse(self.site.exists())
            self.assertFalse((self.repo / "injected").exists())

    def test_red_milestone_is_published_without_hiding_failure(self):
        (self.repo / "Cargo.toml").write_text(
            '[package]\nname="demo"\nversion="1.0.0"\nedition="2021"\n[workspace]\n')
        (self.repo / "src").mkdir()
        (self.repo / "src/lib.rs").write_text(
            '// @spec: demo/red\n#[test]\nfn red() {panic!("PRIVATE trace");}')
        (self.repo / "milestones").mkdir()
        (self.repo / "milestones/demo.md").write_text(
            '# Demo\n## Goal\nTest\n## Acceptance\n- `red` Report failures\n## References\n- PRIVATE')
        check = self.root / "verification"
        self.command("bash", BUILD, self.site, check, DASHBOARD_VERIFY="demo")
        self.assertEqual(check.read_text().strip(), "failed")
        self.assertEqual(self.snapshot()["groups"][0]["state"], "failed")
        self.command("bash", BUILD, self.root / "without-status-file", code=1, DASHBOARD_VERIFY="demo")

    def test_site_only_replaces_index_and_never_force_pushes(self):
        url = "https://gitcode.com/demo/test-space.git"
        remote = self.root / "site.git"
        self.command("git", "init", "-q", "-b", "main")
        (self.repo / "space-config.yaml").write_text("sdk: static")
        (self.repo / "index.html").write_text("previous")
        self.command("git", "add", ".")
        self.command("git", "-c", "user.email=test@example.org", "-c", "user.name=CI",
                     "commit", "-qm", "init")
        self.command("git", "clone", "--bare", "-q", self.repo, remote)
        self.env.update(DASHBOARD_SITE_USER="fixture", DASHBOARD_SITE_TOKEN="PRIVATE",
                        DASHBOARD_SITE_URL=url, GIT_CONFIG_COUNT="1",
                        GIT_CONFIG_KEY_0=f"url.{remote.as_uri()}.insteadOf", GIT_CONFIG_VALUE_0=url)
        (self.repo / "tasks.md").write_text("- [x] Published")
        self.command("bash", BUILD, self.site)
        index = self.site / "index.html"
        for bad in ["https://gitcode.com@evil.example/a/b.git", "https://gitcode.com.evil.example/a/b.git",
                    "http://gitcode.com/a/b.git", "file:///tmp/test.git", "https://gitcode.com/../x.git"]:
            self.command("bash", PUSH, index, code=2, DASHBOARD_SITE_URL=bad)
        self.command("bash", PUSH, index, code=2, ATOMGIT_REPOSITORY="demo/test-space")
        self.command("bash", PUSH, index, code=2, DASHBOARD_SITE_BRANCH="-bad")
        self.command("bash", PUSH, index)
        self.assertIn("already up to date", self.command("bash", PUSH, index))
        git = ["git", "--git-dir", remote]
        self.assertEqual(self.command(*git, "rev-list", "--count", "main"), "2")
        self.assertEqual(self.command(*git, "show", "main:index.html"), index.read_text().strip())
        self.assertEqual(self.command(*git, "show", "main:space-config.yaml"), "sdk: static")
        self.assertEqual(self.command(*git, "diff", "--name-only", "main~", "main"), "index.html")


if __name__ == "__main__":
    unittest.main(verbosity=2)
