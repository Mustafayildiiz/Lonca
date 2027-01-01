//! Server side of the hook channel.

use std::io;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use interprocess::local_socket::tokio::Stream;
use interprocess::local_socket::{GenericNamespaced, ListenerOptions, tokio::prelude::*};
use interprocess::os::windows::local_socket::ListenerOptionsExt;
use interprocess::os::windows::security_descriptor::SecurityDescriptor;
use lonca_core::channel::{HookRequest, HookResponse, VERSION};
use lonca_core::event::ReceivedEvent;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use widestring::u16cstr;

/// A hook that sends more gets no answer and falls back to NO_DECISION.
const MAX_REQUEST_BYTES: u64 = 16 * 1024 * 1024;

/// Opens the pipe for the current Windows user only and answers hooks in the background.
/// Fails when the name is taken, e.g. by a second Lonca. Needs a running tokio runtime.
pub fn serve(
    name: &str,
    on_event: impl Fn(ReceivedEvent) + Send + Sync + 'static,
) -> io::Result<()> {
    // Protected list with one entry: full access for the owner (the user who started Lonca).
    // shortcut: an elevated Lonca is owned by Administrators, so hooks of a normal terminal cannot
    // connect; use the user's SID if running elevated is ever supported.
    let owner_only = SecurityDescriptor::deserialize(u16cstr!("D:P(A;;GA;;;OW)"))?;
    let listener = ListenerOptions::new()
        .name(name.to_ns_name::<GenericNamespaced>()?)
        .security_descriptor(owner_only)
        .create_tokio()?;
    let on_event = Arc::new(on_event);

    tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok(stream) => {
                    let on_event = on_event.clone();
                    tokio::spawn(async move {
                        if let Err(error) = answer(&stream, &*on_event).await {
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

async fn answer(stream: &Stream, on_event: &impl Fn(ReceivedEvent)) -> io::Result<()> {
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

    on_event(ReceivedEvent {
        event_id: request.event_id,
        hook_event: request.hook_event,
        tool_name: lonca_adapters::tool_name(request.agent_kind, &request.payload),
        received_at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_millis() as i64),
    });

    let mut response = serde_json::to_vec(&HookResponse::no_decision())?;
    response.push(b'\n');
    let mut writer = stream;
    writer.write_all(&response).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    const EVENT: &str = r#"{"v":1,"event_id":"0197","agent_kind":"CLAUDE_CODE","hook_event":"PreToolUse","launch_id":null,"messaging":null,"payload":{"tool_name":"Bash","tool_input":{"command":"echo SENTINEL"}}}"#;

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

    #[tokio::test]
    async fn shows_the_event_without_its_input_and_answers_no_decision() {
        let (sender, events) = mpsc::channel();
        serve("lonca-test-serve", move |event| sender.send(event).unwrap()).unwrap();

        let answer = send("lonca-test-serve", &format!("{EVENT}\n")).await;

        let answer: HookResponse = serde_json::from_str(&answer).unwrap();
        assert_eq!(answer, HookResponse::no_decision());
        let event = events.try_recv().unwrap();
        assert_eq!(event.hook_event, "PreToolUse");
        assert_eq!(event.tool_name.as_deref(), Some("Bash"));
        assert!(event.received_at > 0);
        assert!(!format!("{event:?}").contains("SENTINEL"));
    }

    #[tokio::test]
    async fn rejects_unknown_requests_and_keeps_serving() {
        let (sender, events) = mpsc::channel();
        serve("lonca-test-reject", move |event| {
            sender.send(event).unwrap()
        })
        .unwrap();

        assert_eq!(send("lonca-test-reject", "not json\n").await, "");
        let other_version = EVENT.replace("\"v\":1", "\"v\":2");
        assert_eq!(
            send("lonca-test-reject", &format!("{other_version}\n")).await,
            ""
        );
        assert!(events.try_recv().is_err());

        assert_ne!(send("lonca-test-reject", &format!("{EVENT}\n")).await, "");
    }

    #[tokio::test]
    async fn second_server_cannot_take_the_pipe() {
        serve("lonca-test-taken", |_| {}).unwrap();
        assert!(serve("lonca-test-taken", |_| {}).is_err());
    }
}
