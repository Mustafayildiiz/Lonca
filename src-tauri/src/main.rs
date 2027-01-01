#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod dev_events;
mod pipe;

use dev_events::ReceivedEvent;
use lonca_core::channel::HookResponse;
use lonca_core::instance;
use tauri::Emitter;

/// `event.added` in `docs/08-api-contract.md`; Tauri does not allow a dot in event names.
const EVENT_ADDED: &str = "event:added";

fn main() {
    let mut context = tauri::generate_context!();
    // Also moves the data folder and the WebView2 profile of a development build.
    context.config_mut().identifier = instance::CURRENT.identifier.to_owned();

    // Flow tests open a debugging port this way: WebView2 dropped the same argument from its own
    // environment variable on the CI runner.
    #[cfg(debug_assertions)]
    if let Ok(arguments) = std::env::var("LONCA_DEV_BROWSER_ARGS") {
        for window in &mut context.config_mut().app.windows {
            window.additional_browser_args = Some(arguments.clone());
        }
    }

    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::block_on(async {
                pipe::serve(&instance::pipe_name(), move |request| {
                    if let Err(error) = handle.emit(EVENT_ADDED, ReceivedEvent::from(request)) {
                        eprintln!("could not show an event: {error}");
                    }
                    HookResponse::no_decision()
                })
            })?;
            Ok(())
        })
        .run(context)
        .expect("Lonca could not start");
}
