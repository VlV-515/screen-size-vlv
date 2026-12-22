//! The four window actions.

use crate::localization::{text, Language, Text};
use crate::shortcut::{modifiers, Shortcut};

/// A window placement the user can trigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WindowAction {
    /// Left half of the screen.
    Left,
    /// Right half of the screen.
    Right,
    /// Centered, optionally resized.
    Center,
    /// The whole visible screen area.
    FullScreen,
}

impl WindowAction {
    /// Every action, in display order.
    pub const ALL: [Self; 4] = [Self::Left, Self::Right, Self::Center, Self::FullScreen];

    /// Stable name used in the stored preferences.
    pub fn raw_value(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Center => "center",
            Self::FullScreen => "fullScreen",
        }
    }

    /// Parses a stored name.
    ///
    /// ```
    /// use ssvl_core::WindowAction;
    /// assert_eq!(WindowAction::from_raw("fullScreen"), Some(WindowAction::FullScreen));
    /// assert_eq!(WindowAction::from_raw("quarter"), None);
    /// ```
    pub fn from_raw(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.raw_value() == raw)
    }

    /// Identifier used for the global hotkey and for control tags (1 to 4).
    pub fn id(self) -> u32 {
        match self {
            Self::Left => 1,
            Self::Right => 2,
            Self::Center => 3,
            Self::FullScreen => 4,
        }
    }

    /// Inverse of [`WindowAction::id`].
    pub fn from_id(id: u32) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.id() == id)
    }

    /// Arrows drawn in the overlay.
    pub fn overlay_glyph(self) -> &'static str {
        match self {
            Self::Left => "←",
            Self::Right => "→",
            Self::Center => "↔\n↕",
            Self::FullScreen => "↖ ↗\n↙ ↘",
        }
    }

    /// Control + Command + the matching arrow key.
    pub fn default_shortcut(self) -> Shortcut {
        let key_code = match self {
            Self::Left => 123,
            Self::Right => 124,
            Self::Center => 125,
            Self::FullScreen => 126,
        };
        Shortcut { key_code, modifiers: modifiers::CONTROL | modifiers::COMMAND }
    }

    /// Localized name.
    pub fn title(self, language: Language) -> &'static str {
        let key = match self {
            Self::Left => Text::Left,
            Self::Right => Text::Right,
            Self::Center => Text::Center,
            Self::FullScreen => Text::FullScreen,
        };
        text(language, key)
    }
}
