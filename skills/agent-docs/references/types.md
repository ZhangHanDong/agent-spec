# Choose a page by its reader

Start with a question a reader would actually ask. Use the first column as
the `kind` argument to `agent-docs new`. These outlines adapt the Lore
documentation conventions. They are editable Markdown.

| Kind | Reader's question | Essential content |
| --- | --- | --- |
| `tutorial` | How do I complete my first import? | A known starting state, one successful path, a visible result |
| `how-to` | How do I retry one file? | Prerequisites, actions, verification, a likely failure and recovery |
| `reference` | What does this option accept? | Names, types, defaults, valid values, output, errors and examples |
| `explanation` | Why do we retry a whole batch? | Problem, mechanism, alternatives and limits |
| `internals` | Where does a contributor change retry behavior? | Entry point, data flow, invariants and failure paths |
| `adr` | Why did we choose a queue? | Context, alternatives, actual decision and consequences |
| `code-standard` | How should new readers handle malformed input? | Rule, rationale, working example and justified exceptions |
| `landing` | Where should I start? | Routes by task, descriptive links and a short reading order |

For a small change, update the existing page. If a tutorial is growing a
long option table, keep one working example and link to a reference.
For an undecided ADR, mark the alternatives as proposals. Preserve a
project's decision records and approvals separately from editorial changes.
