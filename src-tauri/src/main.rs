//! Preferences of Screen size vlv: one window, in a process that ends when it closes.
//!
//! The background app starts it with the section to show, see `crates/agent/src/preferences.rs`.
//! Started by hand, as in development, it works alone. The background app also starts it without a
//! window to look for new versions, see `update.rs`.
//!
//! All state changes happen on the main thread: Tauri runs synchronous commands and window events
//! there.
#![warn(clippy::undocumented_unsafe_blocks)]

mod commands;
mod links;
mod model;
mod recorder;
mod update;
mod window;

use std::io::{self, Write};
use std::thread;

use ssvl_core::{Notice, Pane, LOOK};
use tauri::{AppHandle, Context, Manager, RunEvent};

use model::Model;

fn main() {
    let argument = std::env::args().nth(1);
    if argument.as_deref() == Some(LOOK) {
        return update::look_and_end();
    }
    let requested = argument.and_then(|word| Pane::from_raw(&word));
    let app = tauri::Builder::default()
        .menu(window::menu)
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            commands::state,
            commands::set_toggle,
            commands::set_center_value,
            commands::set_center_mode,
            commands::set_language,
            commands::set_theme,
            commands::record,
            commands::clear_shortcut,
            commands::restore_shortcuts,
            commands::request_accessibility,
            commands::open_link,
            commands::check_update,
            commands::install_update,
            commands::quit,
        ])
        .setup(move |app| {
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let model = Model::load();
            model.sync_login_item();
            app.manage(model);
            app.manage(update::Updates::default());
            show(app.handle(), requested.unwrap_or(Pane::General));
            if requested.is_some() {
                follow_background_app(app.handle().clone());
            }
            Ok(())
        })
        .build(context())
        .expect("the bundled configuration is valid");

    app.run(|app, event| match event {
        // macOS may send "open again" to either process.
        RunEvent::Reopen { .. } => show(app, Pane::General),
        // The window closed, but half an app must not stay behind.
        RunEvent::ExitRequested { api, .. } if update::installing(app) => api.prevent_exit(),
        _ => {}
    });
}

/// The macro embeds the interface, so it is used once.
fn context() -> Context {
    tauri::generate_context!()
}

fn show(app: &AppHandle, pane: Pane) {
    window::show(app, pane);
    if pane == Pane::Updates {
        update::look(app, true);
    }
}

/// Shows what the background app asks for, and quits when it does.
fn follow_background_app(app: AppHandle) {
    thread::spawn(move || {
        for line in io::stdin().lines().map_while(Result::ok) {
            if let Some(pane) = Pane::from_raw(&line) {
                let handle = app.clone();
                if app.run_on_main_thread(move || show(&handle, pane)).is_err() {
                    break;
                }
            } else if Notice::from_raw(&line) == Some(Notice::Found) {
                update::look(&app, false);
            }
        }
        if update::background_app_ended(&app) {
            app.exit(0);
        }
    });
}

/// Reports to the background app. Failing means that it ended, and this process follows it.
fn notify(notice: Notice) {
    let _ = writeln!(io::stdout(), "{}", notice.raw_value());
}

/// Tells the background app and the interface about the current settings.
fn refresh(app: &AppHandle) {
    let recording = app.state::<Model>().recording().is_some();
    notify(if recording { Notice::Recording } else { Notice::Changed });
    commands::emit_state(app);
}
