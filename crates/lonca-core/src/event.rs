use serde::Serialize;
use ts_rs::TS;

/// What the temporary developer view shows. Carries no input or output: nothing is masked yet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ReceivedEvent {
    pub event_id: String,
    pub hook_event: String,
    pub tool_name: Option<String>,
    /// UTC milliseconds.
    pub received_at: i64,
}
