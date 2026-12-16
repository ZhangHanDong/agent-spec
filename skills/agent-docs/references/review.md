# Review a page before publication

1. Identify the reader, the question and the page's entry point. Follow
   incoming links from the README or navigation.
2. Match claims to the implementation or an explicit decision. Run safe
   examples in a disposable project. Record the exact result and any gaps.
3. Check heading order, language, glossary terms and code fences. Remove
   private paths, credentials, internal links and personal identifiers
   from public examples.
4. Run `agent-docs check` on the changed files. After a rename, check all
   relevant documentation directories for incoming links.
5. Render the page with the project's actual renderer. Inspect navigation,
   narrow screens, tables, code wrapping, diagrams and heading anchors.
   Report findings with a location and a proposed correction.

## What the command covers

With no paths, `check` uses existing `README.md`, `AGENTS.md`, `docs` and
`book/src`. Pass files or directories to set a different scope. Directory
scans skip symlinks and common build and dependency directories.

The offline checks cover UTF-8 damage, full-width spaces, draft markers
such as `TODO` and `待定` in prose, and straightforward inline relative
file links. A `*-template.md` can keep its draft markers. Use a renderer
or a link checker for anchors, complex Markdown and remote URLs.

For trusted projects, `--external available` also runs installed Harper,
markdownlint-cli2 and lychee. Review the project's tool configuration and
where links point before enabling network requests. `--external required`
reports missing tools as an error. `--harper-advisory` keeps English prose
findings visible without making them blocking.

Use `--json` for machine-readable results. Exit 0 means the requested
checks completed without blocking findings. Exit 1 means findings or a tool
failure. Exit 2 means invalid input, unreadable files or a missing required
tool. A clean report leaves factual and editorial review to the reader.
