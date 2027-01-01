//! Plays agent events through the real `lonca-hook.exe`, away from the user's own files and pipe.
//! Used by the tests and by `benches/latency.rs`.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use interprocess::local_socket::{GenericNamespaced, ListenerOptions, prelude::*};
use lonca_core::channel::HookResponse;
use serde::Deserialize;
use serde_json::Value;

/// A user folder and a pipe name of its own; the folder is deleted at the end.
pub struct Sandbox {
    pub home: PathBuf,
    pub pipe: String,
}

impl Sandbox {
    pub fn new() -> Self {
        // Pipe names are shared by the whole computer, so the name must be unique there too.
        let pipe = format!("lonca-test-{}", uuid::Uuid::now_v7());
        let home = std::env::temp_dir().join(&pipe);
        for folder in ["AppData/Local", "AppData/Roaming", "Temp"] {
            fs::create_dir_all(home.join(folder)).unwrap();
        }
        Self { home, pipe }
    }

    /// Points a program at this sandbox. Windows derives the known folders, and with them Lonca's
    /// data folder, from `USERPROFILE`.
    pub fn apply(&self, command: &mut Command) {
        let local = self.home.join("AppData/Local");
        command
            .env("LONCA_DEV_PIPE", &self.pipe)
            .env("USERPROFILE", &self.home)
            .env("LOCALAPPDATA", &local)
            .env("APPDATA", self.home.join("AppData/Roaming"))
            .env("TEMP", self.home.join("Temp"))
            .env("TMP", self.home.join("Temp"))
            .env("WEBVIEW2_USER_DATA_FOLDER", local.join("WebView2"))
            .env("CLAUDE_CONFIG_DIR", self.home.join(".claude"))
            .env("CODEX_HOME", self.home.join(".codex"))
            .env("COPILOT_HOME", self.home.join(".copilot"));
    }

    pub fn run_hook(&self, agent_kind: &str, stdin: &str) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_lonca-hook"));
        self.apply(&mut command);
        let mut hook = command
            .arg(agent_kind)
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

    /// Stands in for Lonca: takes one connection per answer and passes on what each hook sent.
    pub fn serve(&self, answers: Vec<String>) -> Receiver<Value> {
        let name = self.pipe.as_str().to_ns_name::<GenericNamespaced>();
        let listener = ListenerOptions::new()
            .name(name.unwrap())
            .create_sync()
            .unwrap();
        let (sender, requests) = mpsc::channel();
        thread::spawn(move || {
            for answer in answers {
                let stream = listener.accept().unwrap();
                let mut line = String::new();
                BufReader::new(&stream).read_line(&mut line).unwrap();
                (&stream).write_all(answer.as_bytes()).unwrap();
                sender.send(serde_json::from_str(&line).unwrap()).unwrap();
            }
        });
        requests
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        // WebView2 processes release their profile shortly after the app ends.
        for _ in 0..20 {
            if fs::remove_dir_all(&self.home).is_ok() {
                return;
            }
            thread::sleep(Duration::from_millis(250));
        }
        eprintln!("could not delete {}", self.home.display());
    }
}

/// What a hook sent, if it reached the server. Called after the hook has ended.
pub fn sent(requests: &Receiver<Value>) -> Option<Value> {
    requests.recv_timeout(Duration::from_secs(5)).ok()
}

/// The format is described in `fixtures/README.md`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    #[serde(rename = "source")]
    _source: Source,
    pub steps: Vec<Step>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Source {
    Recorded,
    Docs,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub event: Value,
    pub answer: HookResponse,
    pub expect: Expected,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expected {
    pub exit_code: i32,
    /// The JSON the hook prints; `None` for no output.
    pub stdout: Option<Value>,
}

pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

pub fn load(path: &Path) -> Scenario {
    let text = fs::read_to_string(path).unwrap();
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Sends the events in order and checks what Lonca receives and what the agent gets back.
pub fn play(sandbox: &Sandbox, agent_kind: &str, scenario: &Scenario) {
    let answers = scenario.steps.iter();
    let requests = sandbox.serve(
        answers
            .map(|step| serde_json::to_string(&step.answer).unwrap() + "\n")
            .collect(),
    );
    for (index, step) in scenario.steps.iter().enumerate() {
        let number = index + 1;
        let output = sandbox.run_hook(agent_kind, &step.event.to_string());
        let request = sent(&requests)
            .unwrap_or_else(|| panic!("step {number}: the hook did not reach Lonca"));

        assert_eq!(request["agent_kind"], agent_kind, "step {number}");
        assert_eq!(request["payload"], step.event, "step {number}");
        assert_eq!(
            output.status.code(),
            Some(step.expect.exit_code),
            "step {number}: exit code"
        );
        let stdout = (!output.stdout.is_empty())
            .then(|| serde_json::from_slice::<Value>(&output.stdout).expect("stdout is not JSON"));
        assert_eq!(stdout, step.expect.stdout, "step {number}: stdout");
        // Claude Code shows stderr to the agent only when the hook blocks.
        assert_eq!(
            output.stderr.is_empty(),
            step.expect.exit_code == 0,
            "step {number}: stderr"
        );
    }
}
