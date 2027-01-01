//! Measures how long an agent waits for a SAFE action (R52): the time from starting
//! `lonca-hook.exe` until it ends, with the real app on the other side of the pipe.
//! Run it with `pnpm latency`, which builds the app first.

#[path = "../tests/support/mod.rs"]
#[allow(dead_code)]
mod support;

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, Command};
use std::thread;
use std::time::{Duration, Instant};

use interprocess::local_socket::{GenericNamespaced, Stream, prelude::*};
use serde_json::json;
use support::Sandbox;

const CALLS: usize = 200;

struct App(Child);

impl Drop for App {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn main() {
    assert_eq!(percentile(&(1..=200).collect::<Vec<_>>(), 95), 190);

    let scenario =
        support::load(&support::fixtures().join("claude-code/2.1.335/safe-command.json"));
    let action = scenario
        .steps
        .iter()
        .find(|step| step.event["hook_event_name"] == "PreToolUse")
        .unwrap();
    let event = action.event.to_string();

    // A hook that never reaches Lonca ends the same way, only faster. So first make sure that this
    // hook delivers this event, then that the app answers before and after the measured calls.
    support::play(&Sandbox::new(), "CLAUDE_CODE", &scenario);

    let sandbox = Sandbox::new();
    let program = Path::new(env!("CARGO_BIN_EXE_lonca-hook")).with_file_name("lonca.exe");
    let mut command = Command::new(&program);
    sandbox.apply(&mut command);
    let mut app = App(command
        .spawn()
        .unwrap_or_else(|error| panic!("{}: {error}", program.display())));
    let started = Instant::now();
    while !answers(&sandbox.pipe) {
        assert!(app.0.try_wait().unwrap().is_none(), "Lonca ended early");
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "Lonca does not answer"
        );
        thread::sleep(Duration::from_millis(100));
    }
    // Lets the window finish loading, so its start is not part of the measurement.
    thread::sleep(Duration::from_secs(5));

    let mut times: Vec<Duration> = (0..CALLS)
        .map(|_| {
            let started = Instant::now();
            let output = sandbox.run_hook("CLAUDE_CODE", &event);
            let elapsed = started.elapsed();
            assert!(output.status.success());
            elapsed
        })
        .collect();

    assert!(answers(&sandbox.pipe), "Lonca stopped answering");

    times.sort();
    let milliseconds = |time: Duration| time.as_secs_f64() * 1000.0;
    println!("| Calls | p50 | p95 | Highest |");
    println!("|---|---|---|---|");
    println!(
        "| {CALLS} | {:.1} ms | {:.1} ms | {:.1} ms |",
        milliseconds(percentile(&times, 50)),
        milliseconds(percentile(&times, 95)),
        milliseconds(times[CALLS - 1]),
    );
}

/// Nearest rank: the smallest value that at least `percent` of all values do not exceed.
fn percentile<T: Copy>(sorted: &[T], percent: usize) -> T {
    sorted[(sorted.len() * percent).div_ceil(100) - 1]
}

fn answers(pipe: &str) -> bool {
    let exchange = || {
        let stream = Stream::connect(pipe.to_ns_name::<GenericNamespaced>()?)?;
        let request = json!({
            "v": 1, "event_id": "ready", "agent_kind": "CLAUDE_CODE", "hook_event": "SessionStart",
            "launch_id": null, "messaging": null, "payload": {}
        });
        (&stream).write_all(format!("{request}\n").as_bytes())?;
        let mut answer = String::new();
        BufReader::new(&stream).read_line(&mut answer)
    };
    exchange().is_ok_and(|length| length > 0)
}
