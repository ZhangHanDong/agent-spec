#!/usr/bin/env bash
# Produce the offline preview and the same files for GitHub Pages.
set -euo pipefail
cd "$(dirname "$0")/.."
bash scripts/build-book.sh

python3 - <<'PY'
from pathlib import Path
from shutil import copy2, copytree, make_archive
from tempfile import TemporaryDirectory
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
