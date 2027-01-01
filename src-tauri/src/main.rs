#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod pipe;

use lonca_core::instance;
use tauri::Emitter;

/// `event.added` in `docs/08-api-contract.md`; Tauri does not allow a dot in event names.
const EVENT_ADDED: &str = "event:added";

fn main() {
    let mut context = tauri::generate_context!();
    // Also moves the data folder and the WebView2 profile of a development build.
    context.config_mut().identifier = instance::CURRENT.identifier.to_owned();

    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::block_on(async {
                pipe::serve(&instance::pipe_name(), move |event| {
                    if let Err(error) = handle.emit(EVENT_ADDED, event) {
                        eprintln!("could not show an event: {error}");
                    }
                })
            })?;
            Ok(())
        })
        .run(context)
        .expect("Lonca could not start");
}
