//! macOS app of Screen size vlv: menu bar, global shortcuts, window placement and preferences.
//!
//! The rules live in `ssvl-core`. This crate calls AppKit, Accessibility, Carbon and
//! ServiceManagement, so it needs `unsafe`; every block states why it is sound.
//!
//! All state changes happen on the main thread: Tauri runs synchronous commands, menu events and
//! window events there, and Carbon delivers hotkeys there.
#![warn(clippy::undocumented_unsafe_blocks)]

mod accessibility;
mod commands;
mod hotkeys;
mod links;
mod login_item;
mod model;
mod overlay;
mod preferences;
mod recorder;
mod screens;
mod store;
mod tray;
mod window_manager;

use ssvl_core::{Toggle, WindowAction};
use tauri::{AppHandle, Manager, RunEvent};

use model::Model;

/// Starts the app and blocks until it quits.
pub fn run() {
    let app = tauri::Builder::default()
        .menu(preferences::menu)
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
            commands::quit,
        ])
        .setup(|app| {
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            app.manage(Model::load());
            let handle = app.handle();
            window_manager::watch_active_application();
            hotkeys::install({
                let handle = handle.clone();
                move |action| perform(&handle, action)
            });
            let model = handle.state::<Model>();
            model.sync_login_item();
            refresh(handle);
            if model.settings().is_on(Toggle::ShowPreferencesOnLaunch) {
                preferences::show(handle, preferences::Pane::General);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("the bundled configuration is valid");

    app.run(|app, event| match event {
        // Closing preferences leaves the app running in the menu bar.
        RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
        // Opening the app again is the way back when the menu bar icon is hidden.
        RunEvent::Reopen { .. } => preferences::show(app, preferences::Pane::General),
        RunEvent::Exit => hotkeys::register(&[]),
        _ => {}
    });
}

/// Moves the front window and reports the result in the overlay.
fn perform(app: &AppHandle, action: WindowAction) {
    let settings = app.state::<Model>().settings();
    let center = settings.center_configuration();
    let result = window_manager::perform(action, &center);
    if !settings.is_on(Toggle::ShowVisualOverlay) {
        return;
    }
    let (screen, art, title) = match result {
        Ok(visible) => (
            Some(visible),
            overlay::Art::Placement(ssvl_core::preview(action, visible, &center)),
            action.title(settings.language),
        ),
        Err(error) => {
            (screens::main_visible(), overlay::Art::Warning, error.title(settings.language))
        }
    };
    if let Some(screen) = screen {
        overlay::show(screen, art, title, settings.theme);
    }
}

/// Applies the current settings to the hotkeys and the menu bar, and tells the interface.
fn refresh(app: &AppHandle) {
    let model = app.state::<Model>();
    let settings = model.settings();
    // While recording, a registered combination must reach the recorder instead of moving windows.
    let active = settings.is_on(Toggle::ShortcutsEnabled) && model.recording().is_none();
    let shortcuts: Vec<_> =
        if active { settings.shortcuts.into_iter().collect() } else { Vec::new() };
    hotkeys::register(&shortcuts);
    if let Err(error) = tray::update(app) {
        eprintln!("menu bar: {error}");
    }
    commands::emit_state(app);
}
