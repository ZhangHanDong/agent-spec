#!/usr/bin/env bash
# Produce the offline preview and the same files for GitHub Pages.
set -euo pipefail
cd "$(dirname "$0")/.."
bash scripts/build-book.sh
python3 scripts/package-dashboard.py

python3 - <<'PY'
from pathlib import Path
from shutil import copy2, copytree, make_archive
from tempfile import TemporaryDirectory
from subprocess import check_output
from zipfile import ZipFile, ZIP_DEFLATED

docs = Path("docs")
target = Path("target")
target.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="site-", dir=target) as work:
    stage = Path(work)
    for name in ("index.html", "learn.html", "mark.svg", "site.css", "site.js",
                 "learn-model.js", "learn.css", "learn.js"):
        copy2(docs / name, stage / name)
    copytree(docs / "book", stage / "book")
    for provider in ("github", "gitcode"):
        name = f"agent-spec-dashboard-{provider}.zip"
        copy2(target / name, stage / name)
        copy2(target / name, docs / name)
    # Export exactly the checked-in examples. Never include local receipts or
    # discover extra workspace files in the downloadable public dashboard.
    with TemporaryDirectory(prefix="dashboard-") as fixture:
        sample = Path(fixture) / "pool"
        (sample / "milestones").mkdir(parents=True)
        for file in ("milestones/capacity.md", "dashboard.json", "ael.sample.json"):
            copy2(Path("examples/pool") / file, sample / file)
        page = check_output([
            "cargo", "run", "--quiet", "--locked", "--bin", "agent-spec", "--",
            "status", "--dashboard", "--code", str(sample), "--tasks", "dashboard.json",
            "--ael-report", "ael.sample.json",
            "--output", "-"
        ], text=True)
        page = page.replace('data-live="false"', 'data-live="false" data-demo="true"', 1)
        (stage / "dashboard.html").write_text(page, encoding="utf-8")
        copy2(stage / "dashboard.html", docs / "dashboard.html")
    skill = Path("skills/agent-docs")
    with ZipFile(stage / "agent-docs.zip", "w", ZIP_DEFLATED) as z:
        for name in ("SKILL.md", "agents/openai.yaml", "references/types.md",
                     "references/style.md", "references/review.md",
                     "scripts/agent-docs", "scripts/install.sh"):
            z.write(skill / name, "agent-docs/" + name)
        z.write("LICENSE", "agent-docs/LICENSE")
    copy2(stage / "agent-docs.zip", docs / "agent-docs.zip")
    make_archive(str(target / "agent-spec-site"), "zip", stage)
print("Open docs/index.html or unpack target/agent-spec-site.zip")
print("Standalone documentation tools in docs/agent-docs.zip")
PY
