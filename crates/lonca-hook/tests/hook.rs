//! Runs the real `lonca-hook.exe` against a pipe owned by the test.

mod support;

use std::fs;
use std::process::{Command, Output};
use std::sync::Barrier;
use std::thread;
use std::time::{Duration, Instant};

use interprocess::local_socket::{GenericNamespaced, ListenerOptions, prelude::*};
use serde_json::{Value, json};
use support::{Expected, Sandbox, Scenario};

const CLAUDE_CODE: &str = "CLAUDE_CODE";
const EVENT: &str = r#"{
  "hook_event_name": "PreToolUse",
  "tool_name": "Bash",
  "tool_input": { "command": "echo hi" }
}"#;

/// Answers one event with `answer` and returns what the hook sent and how it ended.
fn exchange(answer: &str) -> (Value, Output) {
    let sandbox = Sandbox::new();
    let requests = sandbox.serve(vec![answer.to_owned()]);
    let output = sandbox.run_hook(CLAUDE_CODE, EVENT);
    (support::sent(&requests).unwrap(), output)
}

fn assert_no_decision(output: &Output) {
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}

#[test]
fn closed_lonca_gives_no_decision() {
    let started = Instant::now();
    assert_no_decision(&Sandbox::new().run_hook(CLAUDE_CODE, EVENT));
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn busy_lonca_gives_no_decision() {
    let sandbox = Sandbox::new();
    let pipe = sandbox.pipe.as_str();
    let _listener = ListenerOptions::new()
        .name(pipe.to_ns_name::<GenericNamespaced>().unwrap())
        .create_sync()
        .unwrap();
    // Takes the only free instance; the listener never accepts, so no other one appears.
    let _first =
        LocalSocketStream::connect(pipe.to_ns_name::<GenericNamespaced>().unwrap()).unwrap();

    let started = Instant::now();
    assert_no_decision(&sandbox.run_hook(CLAUDE_CODE, EVENT));
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn unreadable_event_gives_no_decision() {
    assert_no_decision(&Sandbox::new().run_hook(CLAUDE_CODE, "not json"));
}

#[test]
fn forwards_the_event_and_applies_no_decision() {
    let (request, output) =
        exchange("{\"v\":1,\"outcome\":\"NO_DECISION\",\"reason\":null,\"stop\":false}\n");
    assert_no_decision(&output);
    assert_eq!(request["v"], 1);
    assert_eq!(request["agent_kind"], "CLAUDE_CODE");
    assert_eq!(request["hook_event"], "PreToolUse");
    assert_eq!(request["event_id"].as_str().unwrap().len(), 36);
    assert_eq!(request["messaging"], Value::Null);
    assert_eq!(
        request["payload"],
        serde_json::from_str::<Value>(EVENT).unwrap()
    );
}

#[test]
fn other_protocol_version_gives_no_decision() {
    let (_, output) = exchange("{\"v\":2,\"outcome\":\"DENIED\",\"reason\":null,\"stop\":false}\n");
    assert_no_decision(&output);
}

#[test]
fn decision_that_cannot_be_applied_blocks() {
    let (_, output) = exchange("{\"v\":1,\"outcome\":\"DENIED\",\"reason\":null,\"stop\":false}\n");
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn plays_every_fixture_scenario() {
    let mut played = 0;
    for agent in ["claude-code", "codex", "copilot"] {
        let Ok(versions) = fs::read_dir(support::fixtures().join(agent)) else {
            continue;
        };
        for version in versions {
            for file in fs::read_dir(version.unwrap().path()).unwrap() {
                let path = file.unwrap().path();
                if path
                    .extension()
                    .is_some_and(|extension| extension == "json")
                {
                    println!("{}", path.display());
                    let agent_kind = agent.to_uppercase().replace('-', "_");
                    support::play(&Sandbox::new(), &agent_kind, &support::load(&path));
                    played += 1;
                }
            }
        }
    }
    assert!(played > 0, "no scenario was found");
}

/// One step per session id, each answered and expected as given.
fn scenario(steps: &[(&str, &str, i32)]) -> Scenario {
    let steps = steps.iter().map(|(session, outcome, exit_code)| {
        json!({
            "event": { "hook_event_name": "PreToolUse", "session_id": session },
            "answer": { "v": 1, "outcome": outcome, "reason": null, "stop": false },
            "expect": { "exit_code": exit_code, "stdout": null }
        })
    });
    serde_json::from_value(json!({ "source": "docs", "steps": steps.collect::<Vec<_>>() })).unwrap()
}

#[test]
#[should_panic(expected = "step 2: exit code")]
fn player_notices_a_wrong_answer() {
    let scenario = scenario(&[("a", "NO_DECISION", 0), ("a", "DENIED", 0)]);
    support::play(&Sandbox::new(), CLAUDE_CODE, &scenario);
}

#[test]
#[should_panic(expected = "step 1: stdout")]
fn player_notices_missing_output() {
    let mut scenario = scenario(&[("a", "NO_DECISION", 0)]);
    scenario.steps[0].expect = Expected {
        exit_code: 0,
        stdout: Some(json!({ "continue": false })),
    };
    support::play(&Sandbox::new(), CLAUDE_CODE, &scenario);
}

/// Each side gets other answers, so a mixed-up event or answer fails one of them.
#[test]
fn simultaneous_sandboxes_do_not_affect_each_other() {
    let start = Barrier::new(2);
    let sides = [
        scenario(&[("a", "NO_DECISION", 0); 5]),
        scenario(&[("b", "DENIED", 2); 5]),
    ];
    thread::scope(|scope| {
        for side in &sides {
            scope.spawn(|| {
                let sandbox = Sandbox::new();
                start.wait();
                support::play(&sandbox, CLAUDE_CODE, side);
            });
        }
    });
}

/// R8 and "Geliştirme güvenliği": nothing a test starts can find the real user's folders.
#[test]
fn sandbox_hides_the_real_user_folder() {
    let sandbox = Sandbox::new();
    let mut command = Command::new("powershell");
    sandbox.apply(&mut command);
    // The last one asks Windows itself, as Tauri does for the data folder.
    let output = command
        .args([
            "-NoProfile",
            "-Command",
            "$env:USERPROFILE; $env:LOCALAPPDATA; $env:APPDATA; $env:TEMP; \
             $env:CLAUDE_CONFIG_DIR; $env:CODEX_HOME; $env:COPILOT_HOME; \
             [Environment]::GetFolderPath('LocalApplicationData')",
        ])
        .output()
        .unwrap();
    let folders = String::from_utf8(output.stdout).unwrap();
    assert_eq!(folders.lines().count(), 8, "{folders}");
    for folder in folders.lines() {
        assert!(
            std::path::Path::new(folder).starts_with(&sandbox.home),
            "{folder} is outside the sandbox"
        );
    }

    let home = sandbox.home.clone();
    drop(sandbox);
    assert!(!home.exists());
}
