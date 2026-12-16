# Documentation tools

The independent [agent-docs skill](../../../skills/agent-docs/SKILL.md)
packages the Lore documentation practices used by agent-spec. The portable
command also works in a folder that has only Markdown files.

| Check | What to review |
| --- | --- |
| Built-in Chinese docs lint | Full-width spaces, encoding damage and unresolved draft markers in prose |
| Relative links | Local files in ordinary inline Markdown links |
| Harper | English spelling and grammar |
| markdownlint-cli2 | Heading levels, lists, fences and tables |
| lychee | Internal anchors and external destinations |

Run `bash scripts/docs-lint.sh` at the repository root to check the handbook,
guides, standards and skills with available tools. Use `--external off` to
stay offline. CI passes `--external required --harper-advisory`. All three
external tools must run. English prose findings are advisory for these
bilingual pages. Local checks, structural errors and broken links block
publication.

For a single page, run `skills/agent-docs/scripts/agent-docs check README.md`.
See the [review checklist](../../../skills/agent-docs/references/review.md)
for limits and exit codes.
