# Fixtures

Agent events for tests. No test needs a real agent, account or internet.

## Layout

```
fixtures/
  <agent>/            claude-code, codex or copilot
    <version>/        agent version that sends this format, e.g. 2.1.335
      <scenario>.json played through the real lonca-hook.exe
      <other>/        anything that is not played, e.g. telemetry bodies
  <other>/            samples that do not belong to an agent, e.g. command-parsing
```

`cargo test -p lonca-hook` plays every `<agent>/<version>/*.json` file, so a new scenario needs no new test code. Other folders are left alone.

## Scenario

```json
{
  "source": "recorded",
  "steps": [
    {
      "event": { "hook_event_name": "PreToolUse" },
      "answer": { "v": 1, "outcome": "NO_DECISION", "reason": null, "stop": false },
      "expect": { "exit_code": 0, "stdout": null }
    }
  ]
}
```

- `source`: `recorded` from a real agent, or `docs` when written by hand from the agent's documentation.
- `event`: what the agent writes to the hook.
- `answer`: what Lonca answers on the pipe (`docs/08-api-contract.md`, "Hook kanalı").
- `expect`: what the agent gets back. `stdout` is the JSON the hook prints, or `null` for no output.

Steps are played in order, as one agent would send them.

## Before you add a file

Remove user names, paths, keys and conversation text. Use these placeholders:

| Instead of | Write |
|---|---|
| Home folder | `C:\Users\user`, `/home/user` |
| Project folder | `C:\work\project` (`C--work-project` in Claude Code's folder names) |
| Email address | anything `@example.com` |
| Key, token or password | `REDACTED` |

Then run `node scripts/check-fixtures.mjs`. Run it on the computer that recorded the events: only there does it know your user and computer name. It cannot recognise conversation text. CI runs it too and shows a warning for each finding.
