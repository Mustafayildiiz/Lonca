//! Feeds the temporary developer view; issue #22 removes it together with the view.

use std::time::{SystemTime, UNIX_EPOCH};

use lonca_core::channel::HookRequest;
use serde::Serialize;
use ts_rs::TS;

/// Carries no input or output: nothing is masked yet.
#[derive(Clone, Debug, Serialize, TS)]
#[ts(export)]
pub struct ReceivedEvent {
    pub event_id: String,
    pub hook_event: String,
    pub tool_name: Option<String>,
    /// UTC milliseconds.
    pub received_at: i64,
}

impl From<HookRequest> for ReceivedEvent {
    fn from(request: HookRequest) -> Self {
        Self {
            tool_name: lonca_adapters::tool_name(request.agent_kind, &request.payload),
            event_id: request.event_id,
            hook_event: request.hook_event,
            received_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_millis() as i64),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn keeps_the_tool_name_and_drops_its_input() {
        let request: HookRequest = serde_json::from_value(json!({
            "v": 1,
            "event_id": "0197",
            "agent_kind": "CLAUDE_CODE",
            "hook_event": "PreToolUse",
            "launch_id": null,
            "messaging": null,
            "payload": { "tool_name": "Bash", "tool_input": { "command": "echo SENTINEL" } }
        }))
        .unwrap();

        let event = ReceivedEvent::from(request);

        assert_eq!(event.hook_event, "PreToolUse");
        assert_eq!(event.tool_name.as_deref(), Some("Bash"));
        assert!(event.received_at > 0);
        assert!(!format!("{event:?}").contains("SENTINEL"));
    }
}
