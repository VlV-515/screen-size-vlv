//! Screen size vlv: menu bar, global shortcuts, window placement and overlay.
//!
//! This is the process that stays open, so it has no web view. Preferences run in their own
//! process, see [`preferences`]. The rules live in `ssvl-core`; calls to macOS need `unsafe`, and
//! every block states why it is sound.
//!
//! All state changes happen on the main thread: AppKit and Carbon deliver their events there.
#![warn(clippy::undocumented_unsafe_blocks)]

mod delegate;
mod hotkeys;
mod overlay;
mod preferences;
mod status_item;
mod updates;
mod window_manager;

use objc2::runtime::ProtocolObject;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
use ssvl_core::{Pane, Toggle, WindowAction};
use ssvl_macos::{login_item, screens, store::Store};

fn main() {
    let mtm = MainThreadMarker::new().expect("main runs on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    // The application only keeps a weak reference; this one lives until the app quits.
    let delegate = delegate::Delegate::new(mtm);
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    app.run();
}

/// Runs once, when macOS finishes launching the app.
fn start(mtm: MainThreadMarker) {
    window_manager::watch_active_application();
    hotkeys::install(perform);
    let settings = Store::standard().load();
    // Preferences repeat this and show the reason if it fails.
    if let Err(error) = login_item::set(settings.is_on(Toggle::LaunchAtLogin)) {
        eprintln!("login item: {error}");
    }
    refresh(mtm, false);
    updates::keep_looking();
    if settings.is_on(Toggle::ShowPreferencesOnLaunch) {
        preferences::show(Pane::General);
    }
}

/// Moves the front window and reports the result in the overlay.
fn perform(action: WindowAction) {
    let settings = Store::standard().load();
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

/// Applies the stored settings to the hotkeys and the menu bar.
///
/// While recording, a registered combination must reach the recorder instead of moving windows.
fn refresh(mtm: MainThreadMarker, recording: bool) {
    let settings = Store::standard().load();
    let active = settings.is_on(Toggle::ShortcutsEnabled) && !recording;
    let shortcuts: Vec<_> = settings.shortcuts.iter().map(|(a, s)| (*a, *s)).collect();
    hotkeys::register(if active { &shortcuts } else { &[] });
    status_item::update(&settings, mtm);
}
