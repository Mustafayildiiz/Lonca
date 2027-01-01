//! Server side of the hook channel.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use interprocess::local_socket::tokio::Stream;
use interprocess::local_socket::{GenericNamespaced, ListenerOptions, tokio::prelude::*};
use interprocess::os::windows::local_socket::ListenerOptionsExt;
use interprocess::os::windows::security_descriptor::SecurityDescriptor;
use lonca_core::channel::{HookRequest, HookResponse, VERSION};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use widestring::u16cstr;

/// A hook that sends more gets no answer and falls back to NO_DECISION.
const MAX_REQUEST_BYTES: u64 = 16 * 1024 * 1024;

/// Opens the pipe for the current Windows user only and answers hooks in the background.
/// Fails when the name is taken, e.g. by a second Lonca. Needs a running tokio runtime.
pub fn serve(
    name: &str,
    handle: impl Fn(HookRequest) -> HookResponse + Send + Sync + 'static,
) -> io::Result<()> {
    // Protected list with one entry: full access for the owner (the user who started Lonca).
    // shortcut: an elevated Lonca is owned by Administrators, so hooks of a normal terminal cannot
    // connect; use the user's SID if running elevated is ever supported.
    let owner_only = SecurityDescriptor::deserialize(u16cstr!("D:P(A;;GA;;;OW)"))?;
    let listener = ListenerOptions::new()
        .name(name.to_ns_name::<GenericNamespaced>()?)
        .security_descriptor(owner_only)
        .create_tokio()?;
    let handle = Arc::new(handle);

    tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok(stream) => {
                    let handle = handle.clone();
                    tokio::spawn(async move {
                        if let Err(error) = answer(&stream, &*handle).await {
                            eprintln!("hook connection failed: {}", error.kind());
                        }
                    });
                }
                Err(error) => {
                    eprintln!("hook pipe cannot accept: {error}");
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        }
    });
    Ok(())
}

async fn answer(stream: &Stream, handle: &impl Fn(HookRequest) -> HookResponse) -> io::Result<()> {
    let mut line = Vec::new();
    BufReader::new(stream.take(MAX_REQUEST_BYTES))
        .read_until(b'\n', &mut line)
        .await?;
    // The error text may quote the input, so only its kind is kept.
    let request: HookRequest =
        serde_json::from_slice(&line).map_err(|_| io::ErrorKind::InvalidData)?;
    if request.v != VERSION {
        return Err(io::ErrorKind::Unsupported.into());
    }

    let mut response = serde_json::to_vec(&handle(request))?;
    response.push(b'\n');
    let mut writer = stream;
    writer.write_all(&response).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    const EVENT: &str = r#"{"v":1,"event_id":"0197","agent_kind":"CLAUDE_CODE","hook_event":"PreToolUse","launch_id":null,"messaging":null,"payload":{}}"#;

    /// Pipe names are shared by the whole computer, so parallel test runs need their own.
    fn pipe(test: &str) -> String {
        format!("lonca-test-{test}-{}", std::process::id())
    }

    async fn send(pipe: &str, request: &str) -> String {
        let stream = Stream::connect(pipe.to_ns_name::<GenericNamespaced>().unwrap())
            .await
            .unwrap();
        (&stream).write_all(request.as_bytes()).await.unwrap();
        let mut answer = String::new();
        // A rejected connection is closed; Windows reports that as an error or as the end.
        let _ = BufReader::new(&stream).read_line(&mut answer).await;
        answer
    }

    fn recorder() -> (
        impl Fn(HookRequest) -> HookResponse + Send + Sync,
        mpsc::Receiver<HookRequest>,
    ) {
        let (sender, requests) = mpsc::channel();
        let handle = move |request| {
            sender.send(request).unwrap();
            HookResponse::no_decision()
        };
        (handle, requests)
    }

    #[tokio::test]
    async fn hands_over_the_request_and_returns_the_answer() {
        let pipe = pipe("serve");
        let (handle, requests) = recorder();
        serve(&pipe, handle).unwrap();

        let answer = send(&pipe, &format!("{EVENT}\n")).await;

        let answer: HookResponse = serde_json::from_str(&answer).unwrap();
        assert_eq!(answer, HookResponse::no_decision());
        assert_eq!(requests.try_recv().unwrap().hook_event, "PreToolUse");
    }

    #[tokio::test]
    async fn rejects_unknown_requests_and_keeps_serving() {
        let pipe = pipe("reject");
        let (handle, requests) = recorder();
        serve(&pipe, handle).unwrap();

        assert_eq!(send(&pipe, "not json\n").await, "");
        let other_version = EVENT.replace("\"v\":1", "\"v\":2");
        assert_eq!(send(&pipe, &format!("{other_version}\n")).await, "");
        assert!(requests.try_recv().is_err());

        assert_ne!(send(&pipe, &format!("{EVENT}\n")).await, "");
    }

    #[tokio::test]
    async fn second_server_cannot_take_the_pipe() {
        let pipe = pipe("taken");
        serve(&pipe, |_| HookResponse::no_decision()).unwrap();
        assert!(serve(&pipe, |_| HookResponse::no_decision()).is_err());
    }
}
