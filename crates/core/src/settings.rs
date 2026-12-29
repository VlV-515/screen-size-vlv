//! User preferences.

use crate::action::WindowAction;
use crate::geometry::{CenterConfiguration, CenterSizingMode};
use crate::localization::Language;
use crate::shortcut::Shortcuts;

/// Names of the values that are not covered by [`Toggle`] or [`CenterField`].
pub mod keys {
    /// Language code.
    pub const LANGUAGE: &str = "language";
    /// Center sizing mode.
    pub const CENTER_SIZING_MODE: &str = "centerSizingMode";
    /// Interface theme.
    pub const THEME: &str = "theme";
    /// Encoded shortcuts.
    pub const SHORTCUTS: &str = "shortcuts";
}

/// Interface theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    /// Ayu dark, the default.
    Dark,
    /// Ayu light.
    Light,
    /// Follows macOS.
    System,
}

impl Theme {
    /// Every theme.
    pub const ALL: [Self; 3] = [Self::Dark, Self::Light, Self::System];

    /// Stable name used in the stored preferences.
    pub fn raw_value(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::System => "system",
        }
    }

    /// Parses a stored name.
    pub fn from_raw(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.raw_value() == raw)
    }
}

/// An on/off preference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    /// Start the app at login.
    LaunchAtLogin,
    /// Open preferences when the app starts.
    ShowPreferencesOnLaunch,
    /// Show the menu bar icon.
    ShowMenuBarIcon,
    /// Show tooltips in preferences.
    ShowTooltips,
    /// Show the overlay after an action.
    ShowVisualOverlay,
    /// Register the global hotkeys.
    ShortcutsEnabled,
    /// Resize the window when centering.
    CenterResizesWindow,
    /// Look for new versions without being asked.
    LookForUpdates,
}

impl Toggle {
    /// Every toggle.
    pub const ALL: [Self; 8] = [
        Self::LaunchAtLogin,
        Self::ShowPreferencesOnLaunch,
        Self::ShowMenuBarIcon,
        Self::ShowTooltips,
        Self::ShowVisualOverlay,
        Self::ShortcutsEnabled,
        Self::CenterResizesWindow,
        Self::LookForUpdates,
    ];

    /// Parses a storage key.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.key() == key)
    }

    /// Storage key.
    pub fn key(self) -> &'static str {
        match self {
            Self::LaunchAtLogin => "launchAtLogin",
            Self::ShowPreferencesOnLaunch => "showPreferencesOnLaunch",
            Self::ShowMenuBarIcon => "showMenuBarIcon",
            Self::ShowTooltips => "showTooltips",
            Self::ShowVisualOverlay => "showVisualOverlay",
            Self::ShortcutsEnabled => "shortcutsEnabled",
            Self::CenterResizesWindow => "centerResizesWindow",
            Self::LookForUpdates => "lookForUpdates",
        }
    }
}

/// A numeric option of the center action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CenterField {
    /// Width in points.
    AbsoluteWidth,
    /// Height in points.
    AbsoluteHeight,
    /// Width as a percentage.
    RelativeWidth,
    /// Height as a percentage.
    RelativeHeight,
}

impl CenterField {
    /// Every field.
    pub const ALL: [Self; 4] =
        [Self::AbsoluteWidth, Self::AbsoluteHeight, Self::RelativeWidth, Self::RelativeHeight];

    /// Parses a storage key.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.key() == key)
    }

    /// Storage key.
    pub fn key(self) -> &'static str {
        match self {
            Self::AbsoluteWidth => "centerAbsoluteWidth",
            Self::AbsoluteHeight => "centerAbsoluteHeight",
            Self::RelativeWidth => "centerRelativeWidthPercent",
            Self::RelativeHeight => "centerRelativeHeightPercent",
        }
    }

    /// Limits a value to the range this field accepts.
    ///
    /// ```
    /// use ssvl_core::CenterField;
    /// assert_eq!(CenterField::RelativeWidth.clamp(250.0), 100.0);
    /// ```
    pub fn clamp(self, value: f64) -> f64 {
        let (low, high) = match self {
            Self::AbsoluteWidth => (240.0, 10000.0),
            Self::AbsoluteHeight => (160.0, 10000.0),
            Self::RelativeWidth | Self::RelativeHeight => (10.0, 100.0),
        };
        value.max(low).min(high)
    }
}

/// All preferences, with the app defaults as [`Default`].
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Interface language.
    pub language: Language,
    /// Interface theme.
    pub theme: Theme,
    /// How the centered size is expressed.
    pub center_mode: CenterSizingMode,
    /// Shortcuts by action.
    pub shortcuts: Shortcuts,
    toggles: [bool; Toggle::ALL.len()],
    center: [f64; CenterField::ALL.len()],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::English,
            theme: Theme::Dark,
            center_mode: CenterSizingMode::Relative,
            shortcuts: Self::default_shortcuts(),
            toggles: [false, false, true, true, true, true, true, true],
            center: [800.0, 600.0, 85.0, 90.0],
        }
    }
}

impl Settings {
    /// The shortcuts of a fresh installation.
    pub fn default_shortcuts() -> Shortcuts {
        WindowAction::ALL.into_iter().map(|a| (a, a.default_shortcut())).collect()
    }

    /// Reads a toggle.
    pub fn is_on(&self, toggle: Toggle) -> bool {
        self.toggles[toggle as usize]
    }

    /// Changes a toggle.
    pub fn set_toggle(&mut self, toggle: Toggle, on: bool) {
        self.toggles[toggle as usize] = on;
    }

    /// Reads a center option exactly as stored.
    pub fn center_value(&self, field: CenterField) -> f64 {
        self.center[field as usize]
    }

    /// Changes a center option.
    pub fn set_center_value(&mut self, field: CenterField, value: f64) {
        self.center[field as usize] = value;
    }

    /// Center options limited to their valid ranges.
    pub fn center_configuration(&self) -> CenterConfiguration {
        let value = |field: CenterField| field.clamp(self.center_value(field));
        CenterConfiguration {
            resizes_window: self.is_on(Toggle::CenterResizesWindow),
            mode: self.center_mode,
            absolute: (value(CenterField::AbsoluteWidth), value(CenterField::AbsoluteHeight)),
            relative_percent: (
                value(CenterField::RelativeWidth),
                value(CenterField::RelativeHeight),
            ),
        }
    }
}
