//! Called by the agent for every event: forwards stdin to Lonca and answers with its decision.

mod owner;

use std::io::{self, BufRead, BufReader, Write};
use std::process::ExitCode;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use interprocess::ConnectWaitMode;
use interprocess::os::windows::named_pipe::{DuplexPipeStream, pipe_mode::Bytes};
use lonca_core::channel::{AgentKind, HookRequest, HookResponse, Outcome, VERSION};
use lonca_core::instance;
use serde_json::Value;

const CONNECT_TIMEOUT: Duration = Duration::from_millis(200);
/// The app answers by second 540 and the agent gives up at second 600.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(560);

fn main() -> ExitCode {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || sender.send(ask_lonca()));

    match receiver.recv_timeout(ANSWER_TIMEOUT) {
        // Only NO_DECISION exists so far. Passing over a decision could run a denied action, so block.
        Ok(Some(outcome)) if outcome != Outcome::NoDecision => {
            eprintln!("Lonca sent a decision that this lonca-hook version cannot apply.");
            ExitCode::from(2)
        }
        // No output and exit code 0 mean "no decision": the agent's own permissions apply.
        _ => ExitCode::SUCCESS,
    }
}

/// `None` when Lonca is closed or the exchange fails.
fn ask_lonca() -> Option<Outcome> {
    let agent_kind: AgentKind =
        serde_json::from_value(Value::String(std::env::args().nth(1)?)).ok()?;
    let payload: Value = serde_json::from_reader(io::stdin().lock()).ok()?;
    let request = HookRequest {
        v: VERSION,
        event_id: uuid::Uuid::now_v7().to_string(),
        agent_kind,
        hook_event: lonca_adapters::hook_event(agent_kind, &payload)?,
        launch_id: None,
        messaging: None,
        payload,
    };

    // `ConnectOptions` ignores the time limit on Windows, so the pipe is opened by its full path.
    let stream = DuplexPipeStream::<Bytes>::connect_by_path_with_wait_mode(
        format!(r"\\.\pipe\{}", instance::pipe_name()).as_str(),
        ConnectWaitMode::Timeout(CONNECT_TIMEOUT),
    )
    .ok()?;
    // While Lonca is closed, another user could create a pipe with this name.
    if !owner::is_current_user(&stream).ok()? {
        return None;
    }
    let mut line = serde_json::to_vec(&request).ok()?;
    line.push(b'\n');
    (&stream).write_all(&line).ok()?;

    let mut answer = String::new();
    BufReader::new(&stream).read_line(&mut answer).ok()?;
    let response: HookResponse = serde_json::from_str(&answer).ok()?;
    (response.v == VERSION).then_some(response.outcome)
}
