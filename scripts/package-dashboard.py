#!/usr/bin/env python3
"""Create source-only workflow kits for projects without an upstream checkout."""
from pathlib import Path
import re
import subprocess
import tarfile
import tempfile
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo


ROOT = Path(__file__).resolve().parents[1]


def cli_sources():
    # Cargo resolves workspace inheritance and produces a standalone lockfile.
    with tempfile.TemporaryDirectory() as work:
        subprocess.run(["cargo", "package", "--locked", "--no-verify", "--allow-dirty",
                        "--target-dir", work, "-p", "agent-spec"], cwd=ROOT, check=True)
        packages = list((Path(work) / "package").glob("agent-spec-*.crate"))
        if len(packages) != 1:
            raise RuntimeError("Expected one CLI package")
        sources = {}
        with tarfile.open(packages[0]) as archive:
            for member in archive:
                name = member.name.split("/", 1)[-1]
                source = (name.startswith("src/") and name.endswith((".rs", ".js", ".html", ".css"))
                          or name == "src/milestone/dashboard/assurance-text.json")
                if member.isfile() and (source or name in ("LICENSE", "Cargo.lock", "Cargo.toml")):
                    sources[name] = archive.extractfile(member).read()
        # Do not bring the package's tests or their @spec bindings into the
        # consuming project. Keep the action outside any enclosing Cargo workspace.
        manifest = sources["Cargo.toml"].decode()
        manifest = re.sub(r"(?ms)^\[\[test\]\]\n.*?(?=^\[)", "", manifest)
        sources["Cargo.toml"] = (manifest + "\n[workspace]\n").encode()
        return sources


def package(provider, sources):
    github = provider == "github"
    template = "github-pages.yml" if github else "gitcode.yml"
    workflow = (ROOT / "examples/dashboard" / template).read_text()
    before = "uses: ZhangHanDong/agent-spec@" if github else "AGENT_SPEC_REPO: "
    after = "uses: ./.github/actions/agent-spec" if github else "AGENT_SPEC_REPO: bundled"
    workflow, changes = re.subn(re.escape(before) + r"\S+", after, workflow)
    if changes != 1:
        raise RuntimeError("Unexpected workflow template")
    folder = f".{provider}/actions/agent-spec"
    files = {f".{provider}/workflows/agent-spec-dashboard.yml": workflow.encode()}
    files.update({f"{folder}/{name}": data for name, data in sources.items()})
    tools = ["scripts/build-dashboard.sh", "action.yml" if github else "scripts/publish-gitcode-dashboard.sh"]
    for name in tools:
        files[f"{folder}/{name}"] = (ROOT / name).read_bytes()
    dest = ROOT / "target" / f"agent-spec-dashboard-{provider}.zip"
    dest.parent.mkdir(exist_ok=True)
    with ZipFile(dest, "w") as output:
        for name, data in sorted(files.items()):
            info = ZipInfo(name)
            info.external_attr = 0o100644 << 16
            output.writestr(info, data, compress_type=ZIP_DEFLATED)
    print(dest)


if __name__ == "__main__":
    sources = cli_sources()
    for platform in ("github", "gitcode"):
        package(platform, sources)
