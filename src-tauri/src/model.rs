//! The state shared by the menu bar, the hotkeys and the interface.

use std::sync::{Mutex, MutexGuard, PoisonError};

use ssvl_core::{Settings, Toggle, WindowAction};

use crate::login_item;
use crate::store::Store;

/// Settings plus what is only known while the app runs.
pub struct Model(Mutex<Inner>);

struct Inner {
    settings: Settings,
    recording: Option<WindowAction>,
    login_error: Option<String>,
}

impl Model {
    /// Reads the stored preferences.
    pub fn load() -> Self {
        let settings = Store::standard().load();
        Self(Mutex::new(Inner { settings, recording: None, login_error: None }))
    }

    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A copy of the settings.
    pub fn settings(&self) -> Settings {
        self.inner().settings.clone()
    }

    /// Changes the settings and saves what changed.
    pub fn update(&self, change: impl FnOnce(&mut Settings)) {
        let mut inner = self.inner();
        let before = inner.settings.clone();
        change(&mut inner.settings);
        Store::standard().save_changes(&before, &inner.settings);
    }

    /// The action whose shortcut is being recorded.
    pub fn recording(&self) -> Option<WindowAction> {
        self.inner().recording
    }

    /// Starts or ends a recording.
    pub fn set_recording(&self, action: Option<WindowAction>) {
        self.inner().recording = action;
    }

    /// Why the last change of the login item failed.
    pub fn login_error(&self) -> Option<String> {
        self.inner().login_error.clone()
    }

    /// Makes macOS match the "launch at login" preference.
    pub fn sync_login_item(&self) {
        let mut inner = self.inner();
        inner.login_error = login_item::set(inner.settings.is_on(Toggle::LaunchAtLogin)).err();
    }
}
