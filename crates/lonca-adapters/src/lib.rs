//! Reads agent-specific event formats.

use lonca_core::channel::AgentKind;
use serde_json::Value;

/// Name of the event in the agent's own words, e.g. `PreToolUse`.
pub fn hook_event(agent: AgentKind, payload: &Value) -> Option<String> {
    text(agent, payload, "hook_event_name")
}

/// Tool the event is about; `None` for events such as `SessionStart`.
pub fn tool_name(agent: AgentKind, payload: &Value) -> Option<String> {
    text(agent, payload, "tool_name")
}

fn text(agent: AgentKind, payload: &Value, claude_code_field: &str) -> Option<String> {
    match agent {
        AgentKind::ClaudeCode => payload.get(claude_code_field)?.as_str().map(str::to_owned),
        AgentKind::Codex | AgentKind::Copilot => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_claude_code_events() {
        let tool = json!({ "hook_event_name": "PreToolUse", "tool_name": "Bash" });
        assert_eq!(
            hook_event(AgentKind::ClaudeCode, &tool).as_deref(),
            Some("PreToolUse")
        );
        assert_eq!(
            tool_name(AgentKind::ClaudeCode, &tool).as_deref(),
            Some("Bash")
        );

        let session = json!({ "hook_event_name": "SessionStart" });
        assert_eq!(tool_name(AgentKind::ClaudeCode, &session), None);
    }

    #[test]
    fn ignores_malformed_payloads() {
        for payload in [json!(null), json!([]), json!({ "hook_event_name": 1 })] {
            assert_eq!(hook_event(AgentKind::ClaudeCode, &payload), None);
        }
    }
}
