# Writing for the next reader

Open with the result the reader can recognize. Say who acts. Use direct
instructions for steps and plain statements for behavior. Keep limitations
next to the claim they qualify.

## Commands and evidence

- Show the working directory and prerequisites before the first command.
- Include a small input, the command and the expected result. Explain what
  to do when the observed output differs.
- Verify option names, defaults and exit codes against a current build or
  the implementation. State the version if behavior varies.
- Distinguish observed behavior, design intent and an author's inference.
  A passing example establishes only what the example exercised.

## Structure and terminology

Use one descriptive H1 and sequential heading levels. Tag fenced code
blocks with the language. Use tables for comparisons and lookups. Give
repository-local links descriptive text and relative paths.

Follow local names. Otherwise use lowercase kebab-case filenames and
`YYYY-MM-DD-slug.md` for dated proposals. Define a recurring project term
once in a glossary and link its first substantial use. In a translation,
keep commands and IDs verbatim. Use the same translation for a given
concept throughout the guide.

For example, readers can act on “第九个请求被拒绝。释放一个连接后再试。”
Keep a status code or log line underneath so a maintainer can verify it.
