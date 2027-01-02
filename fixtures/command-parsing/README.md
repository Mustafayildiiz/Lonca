# Command parsing samples

Malicious commands for Bash and PowerShell, and what tree-sitter made of them. The list covers every
technique in `docs/07-test-strategy.md`, "Kötü niyetli girdi". **Only parse these commands, never run them.**

Invisible and non-ASCII characters are written as JSON escapes (`\r`, `\u00a0`, `\u2019`), so they can be
reviewed and are not changed by line ending conversion.

| Field | Meaning |
|---|---|
| `technique` | The escape type from the test strategy |
| `command` | Raw text, as an agent would send it |
| `hidden_command` | The command the sample tries to get past the parser |
| `result` | What the tree says, see below |
| `parser_commands` | Command names in the tree, as raw text |
| `hidden_command_visible` | `hidden_command` is one of `parser_commands` |

| `result` | Rule |
|---|---|
| `error` | The tree has an error or a missing node |
| `ambiguous` | No error, but the tree shows something it cannot know: a command name that is not one plain word, a substitution, a variable, `--%`, or another shell that gets text to run |
| `resolved` | Everything else |

`resolved` with `hidden_command_visible: false` is a **silent miss**: the parser reports no problem, but the
real shell sees a command that is not in the tree. There are 13. In 12 of them only a harmless command
is left in the tree; in `powershell-unicode-no-break-space` the name is wrong, so it is an unknown command.
All 13 were confirmed without running them, with the PowerShell 5.1 parser (`Parser.ParseInput`) and `bash -n` (5.3).
