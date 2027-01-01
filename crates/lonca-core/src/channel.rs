//! Hook channel messages (`docs/08-api-contract.md`, "Hook kanalı"): one JSON object per line.

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AgentKind {
    ClaudeCode,
    Codex,
    Copilot,
}

// No `Debug`: `payload` and `messaging` are raw and must not reach a log (R31).
#[derive(Serialize, Deserialize)]
pub struct HookRequest {
    pub v: u32,
    pub event_id: String,
    pub agent_kind: AgentKind,
    pub hook_event: String,
    pub launch_id: Option<String>,
    pub messaging: Option<Messaging>,
    pub payload: Value,
}

#[derive(Serialize, Deserialize)]
pub struct Messaging {
    pub socket: String,
    pub token: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Outcome {
    NoDecision,
    Allowed,
    Denied,
    Asked,
    Answered,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HookResponse {
    pub v: u32,
    pub outcome: Outcome,
    pub reason: Option<String>,
    pub stop: bool,
}

impl HookResponse {
    pub fn no_decision() -> Self {
        Self {
            v: VERSION,
            outcome: Outcome::NoDecision,
            reason: None,
            stop: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn request_matches_the_contract() {
        let contract = json!({
            "v": 1,
            "event_id": "0197",
            "agent_kind": "CLAUDE_CODE",
            "hook_event": "PreToolUse",
            "launch_id": null,
            "messaging": null,
            "payload": {}
        });
        let request: HookRequest = serde_json::from_value(contract.clone()).unwrap();
        assert_eq!(serde_json::to_value(request).unwrap(), contract);
    }

    #[test]
    fn response_matches_the_contract() {
        assert_eq!(
            serde_json::to_value(HookResponse::no_decision()).unwrap(),
            json!({ "v": 1, "outcome": "NO_DECISION", "reason": null, "stop": false })
        );
    }
}
