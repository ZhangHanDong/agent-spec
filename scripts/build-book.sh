#!/usr/bin/env bash
# Build the current handbook. Archived source stays outside the site.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd -P)"
site="$root/docs/book"
mdbook build "$root/book" --dest-dir "$site"
for page in "$site"/*.html; do
  sed -e 's|href="../../docs/learn.html|href="../learn.html|g' \
      -e 's|href="../../docs/index.html|href="../index.html|g' \
      "$page" > "$page.tmp"
  mv "$page.tmp" "$page"
done
grep -Fq 'href="../learn.html?lang=zh#spec"' "$site/index.html"
grep -Fq 'href="../index.html?lang=zh#documentation"' "$site/ch12-docs.html"
