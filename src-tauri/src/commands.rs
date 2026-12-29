//! What the interface can ask for. Every change goes through here and comes back as `state`.

use std::collections::BTreeMap;

use block2::RcBlock;
use objc2_foundation::NSOperationQueue;
use serde::Serialize;
use ssvl_core::{
    preview, CenterField, CenterSizingMode, Language, Notice, Rect, Settings, Shortcut, Theme,
    Toggle, WindowAction,
};
use ssvl_macos::login_item::{self, LoginItem};
use ssvl_macos::{accessibility, screens};
use tauri::{AppHandle, Emitter, Manager};

use crate::links::Link;
use crate::model::Model;
use crate::{recorder, update, window};

/// Everything the interface shows. Mirrored in `src/lib/types.ts`.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    language: &'static str,
    theme: &'static str,
    toggles: BTreeMap<&'static str, bool>,
    center_mode: &'static str,
    center_values: BTreeMap<&'static str, f64>,
    actions: Vec<Action>,
    recording: Option<&'static str>,
    trusted: bool,
    login_item: LoginItem,
    login_error: Option<String>,
    version: String,
    update: update::Status,
}

#[derive(Clone, Debug, Serialize)]
struct Action {
    id: &'static str,
    /// Symbols of the shortcut; empty when there is none.
    keys: Vec<String>,
    /// X, Y, width and height as fractions of the screen.
    preview: [f64; 4],
}

fn snapshot(app: &AppHandle) -> State {
    let model = app.state::<Model>();
    let settings = model.settings();
    let screen = screens::main_visible().unwrap_or(Rect::new(0.0, 0.0, 1440.0, 900.0));
    let center = settings.center_configuration();
    let actions = WindowAction::ALL.map(|action| Action {
        id: action.raw_value(),
        keys: settings.shortcuts.get(&action).map(|s| s.display_parts()).unwrap_or_default(),
        preview: preview(action, screen, &center),
    });
    State {
        language: settings.language.raw_value(),
        theme: settings.theme.raw_value(),
        toggles: Toggle::ALL.map(|t| (t.key(), settings.is_on(t))).into(),
        center_mode: settings.center_mode.raw_value(),
        center_values: CenterField::ALL.map(|f| (f.key(), settings.center_value(f))).into(),
        actions: actions.into(),
        recording: model.recording().map(WindowAction::raw_value),
        trusted: accessibility::is_trusted(),
        login_item: login_item::status(),
        login_error: model.login_error(),
        version: app.package_info().version.to_string(),
        update: update::status(app),
    }
}

/// Sends the state to the preferences window, if it is open.
pub fn emit_state(app: &AppHandle) {
    if !app.webview_windows().is_empty() {
        if let Err(error) = app.emit("state", snapshot(app)) {
            eprintln!("state: {error}");
        }
    }
}

fn edit(app: &AppHandle, change: impl FnOnce(&mut Settings)) {
    app.state::<Model>().update(change);
    crate::refresh(app);
}

fn known<T>(value: Option<T>, name: &str) -> Result<T, String> {
    value.ok_or_else(|| format!("unknown value: {name}"))
}

#[tauri::command]
pub fn state(app: AppHandle) -> State {
    snapshot(&app)
}

#[tauri::command]
pub fn set_toggle(app: AppHandle, key: &str, on: bool) -> Result<(), String> {
    let toggle = known(Toggle::from_key(key), key)?;
    let model = app.state::<Model>();
    model.update(|s| s.set_toggle(toggle, on));
    if toggle == Toggle::LaunchAtLogin {
        model.sync_login_item();
    }
    crate::refresh(&app);
    Ok(())
}

#[tauri::command]
pub fn set_center_value(app: AppHandle, key: &str, value: f64) -> Result<(), String> {
    let field = known(CenterField::from_key(key), key)?;
    if !value.is_finite() {
        return Err(format!("not a number: {value}"));
    }
    edit(&app, |s| s.set_center_value(field, field.clamp(value.round())));
    Ok(())
}

#[tauri::command]
pub fn set_center_mode(app: AppHandle, mode: &str) -> Result<(), String> {
    let mode = known(CenterSizingMode::from_raw(mode), mode)?;
    edit(&app, |s| s.center_mode = mode);
    Ok(())
}

#[tauri::command]
pub fn set_language(app: AppHandle, language: &str) -> Result<(), String> {
    let language = known(Language::from_raw(language), language)?;
    edit(&app, |s| s.language = language);
    window::update(&app);
    Ok(())
}

#[tauri::command]
pub fn set_theme(app: AppHandle, theme: &str) -> Result<(), String> {
    let theme = known(Theme::from_raw(theme), theme)?;
    edit(&app, |s| s.theme = theme);
    window::update(&app);
    Ok(())
}

/// Starts recording the shortcut of an action, or cancels with `null`.
#[tauri::command]
pub fn record(app: AppHandle, action: Option<&str>) -> Result<(), String> {
    let action = action.map(|raw| known(WindowAction::from_raw(raw), raw)).transpose()?;
    recorder::stop();
    app.state::<Model>().set_recording(action);
    if let Some(action) = action {
        let app = app.clone();
        recorder::start(move |shortcut| finish_recording(&app, action, shortcut));
    }
    crate::refresh(&app);
    Ok(())
}

/// Runs inside the event callback, so it only schedules the work: that work removes the monitor
/// that is calling us.
fn finish_recording(app: &AppHandle, action: WindowAction, shortcut: Option<Shortcut>) {
    let app = app.clone();
    let finish = RcBlock::new(move || {
        let model = app.state::<Model>();
        if model.recording() != Some(action) {
            return;
        }
        recorder::stop();
        model.set_recording(None);
        if let Some(shortcut) = shortcut {
            model.update(|s| {
                s.shortcuts.insert(action, shortcut);
            });
        }
        crate::refresh(&app);
    });
    // SAFETY: the main queue runs the block on the main thread, where it was created.
    unsafe { NSOperationQueue::mainQueue().addOperationWithBlock(&finish) };
}

#[tauri::command]
pub fn clear_shortcut(app: AppHandle, action: &str) -> Result<(), String> {
    let action = known(WindowAction::from_raw(action), action)?;
    edit(&app, |s| {
        s.shortcuts.remove(&action);
    });
    Ok(())
}

#[tauri::command]
pub fn restore_shortcuts(app: AppHandle) {
    edit(&app, |s| {
        s.shortcuts = Settings::default_shortcuts();
        s.set_toggle(Toggle::ShortcutsEnabled, true);
    });
}

#[tauri::command]
pub fn request_accessibility() {
    accessibility::request();
}

#[tauri::command]
pub fn open_link(link: Link) {
    link.open();
}

/// Looks for a new version. The answer comes in the state.
#[tauri::command]
pub fn check_update(app: AppHandle) {
    update::look(&app, true);
}

/// Downloads the version found, replaces the app and opens the new one.
#[tauri::command]
pub fn install_update(app: AppHandle) {
    update::install(&app);
}

/// Quits the whole app, not only this window.
#[tauri::command]
pub fn quit(app: AppHandle) {
    crate::notify(Notice::Quit);
    app.exit(0);
}
