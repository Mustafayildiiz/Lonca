//! Runs the real `lonca-hook.exe` against a pipe owned by the test.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use interprocess::local_socket::{GenericNamespaced, ListenerOptions, prelude::*};
use serde_json::Value;

const EVENT: &str = r#"{
  "hook_event_name": "PreToolUse",
  "tool_name": "Bash",
  "tool_input": { "command": "echo hi" }
}"#;

/// Pipe names are shared by the whole computer, so parallel test runs need their own.
fn pipe(test: &str) -> String {
    format!("lonca-test-{test}-{}", std::process::id())
}

fn run_hook(pipe: &str, stdin: &str) -> Output {
    let mut hook = Command::new(env!("CARGO_BIN_EXE_lonca-hook"))
        .arg("CLAUDE_CODE")
        .env("LONCA_DEV_PIPE", pipe)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    hook.stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    hook.wait_with_output().unwrap()
}

/// Answers one connection with `answer` and returns what the hook sent and how it ended.
fn exchange(pipe: &str, answer: &'static str) -> (Value, Output) {
    let listener = ListenerOptions::new()
        .name(pipe.to_ns_name::<GenericNamespaced>().unwrap())
        .create_sync()
        .unwrap();
    let server = thread::spawn(move || {
        let stream = listener.accept().unwrap();
        let mut line = String::new();
        BufReader::new(&stream).read_line(&mut line).unwrap();
        (&stream).write_all(answer.as_bytes()).unwrap();
        serde_json::from_str(&line).unwrap()
    });
    let output = run_hook(pipe, EVENT);
    (server.join().unwrap(), output)
}

fn assert_no_decision(output: &Output) {
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}

#[test]
fn closed_lonca_gives_no_decision() {
    let started = Instant::now();
    assert_no_decision(&run_hook(&pipe("closed"), EVENT));
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn busy_lonca_gives_no_decision() {
    let pipe = pipe("busy");
    let _listener = ListenerOptions::new()
        .name(pipe.as_str().to_ns_name::<GenericNamespaced>().unwrap())
        .create_sync()
        .unwrap();
    // Takes the only free instance; the listener never accepts, so no other one appears.
    let _first =
        LocalSocketStream::connect(pipe.as_str().to_ns_name::<GenericNamespaced>().unwrap())
            .unwrap();

    let started = Instant::now();
    assert_no_decision(&run_hook(&pipe, EVENT));
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn unreadable_event_gives_no_decision() {
    assert_no_decision(&run_hook(&pipe("unreadable"), "not json"));
}

#[test]
fn forwards_the_event_and_applies_no_decision() {
    let (request, output) = exchange(
        &pipe("forward"),
        "{\"v\":1,\"outcome\":\"NO_DECISION\",\"reason\":null,\"stop\":false}\n",
    );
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
    let (_, output) = exchange(
        &pipe("version"),
        "{\"v\":2,\"outcome\":\"DENIED\",\"reason\":null,\"stop\":false}\n",
    );
    assert_no_decision(&output);
}

#[test]
fn decision_that_cannot_be_applied_blocks() {
    let (_, output) = exchange(
        &pipe("denied"),
        "{\"v\":1,\"outcome\":\"DENIED\",\"reason\":null,\"stop\":false}\n",
    );
    assert_eq!(output.status.code(), Some(2));
}
