//! Keyboard shortcuts: display, menu equivalents and storage format.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::action::WindowAction;

/// Carbon modifier bits, as stored in the preferences.
pub mod modifiers {
    /// Command key.
    pub const COMMAND: u32 = 1 << 8;
    /// Shift key.
    pub const SHIFT: u32 = 1 << 9;
    /// Option key.
    pub const OPTION: u32 = 1 << 11;
    /// Control key.
    pub const CONTROL: u32 = 1 << 12;

    /// Converts `NSEventModifierFlags` bits.
    pub fn from_event_flags(flags: usize) -> u32 {
        [(17, SHIFT), (18, CONTROL), (19, OPTION), (20, COMMAND)]
            .into_iter()
            .filter(|(bit, _)| flags & (1 << bit) != 0)
            .fold(0, |all, (_, modifier)| all | modifier)
    }
}

/// Shortcuts by action; a missing entry means the action has none.
pub type Shortcuts = BTreeMap<WindowAction, Shortcut>;

const ESCAPE: u32 = 53;

/// A virtual key code plus Carbon modifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shortcut {
    /// macOS virtual key code.
    pub key_code: u32,
    /// Combination of [`modifiers`] bits.
    pub modifiers: u32,
}

impl Shortcut {
    /// Builds a shortcut from a recorded key press.
    ///
    /// Escape and presses without modifiers cancel the recording and return `None`.
    ///
    /// ```
    /// use ssvl_core::{modifiers, Shortcut};
    /// assert!(Shortcut::from_key_press(0, modifiers::COMMAND).is_some());
    /// assert!(Shortcut::from_key_press(0, 0).is_none());
    /// assert!(Shortcut::from_key_press(53, modifiers::COMMAND).is_none());
    /// ```
    pub fn from_key_press(key_code: u32, modifiers: u32) -> Option<Self> {
        (key_code != ESCAPE && modifiers != 0).then_some(Self { key_code, modifiers })
    }

    /// The shortcut in the syntax of Tauri menus, such as `Ctrl+Cmd+Left`, if the key is supported.
    pub fn accelerator(&self) -> Option<String> {
        let key = match self.key_code {
            49 => "Space".to_owned(),
            123 => "Left".to_owned(),
            124 => "Right".to_owned(),
            125 => "Down".to_owned(),
            126 => "Up".to_owned(),
            code => letter(code)?.to_string(),
        };
        let mut parts: Vec<_> = [
            (modifiers::CONTROL, "Ctrl"),
            (modifiers::OPTION, "Alt"),
            (modifiers::SHIFT, "Shift"),
            (modifiers::COMMAND, "Cmd"),
        ]
        .into_iter()
        .filter(|(bit, _)| self.modifiers & bit != 0)
        .map(|(_, name)| name.to_owned())
        .collect();
        parts.push(key);
        Some(parts.join("+"))
    }

    /// Symbols separated by spaces, such as `⌃ ⌘ ←`.
    pub fn spaced_display_text(&self) -> String {
        self.display_parts().join(" ")
    }

    /// Symbols without separators, such as `⌃⌘←`.
    pub fn display_text(&self) -> String {
        self.display_parts().concat()
    }

    /// Character AppKit expects as a menu key equivalent, if the key is supported.
    pub fn menu_key_equivalent(&self) -> Option<char> {
        match self.key_code {
            49 => Some(' '),
            123 => Some('\u{F702}'),
            124 => Some('\u{F703}'),
            125 => Some('\u{F701}'),
            126 => Some('\u{F700}'),
            code => letter(code).map(|c| c.to_ascii_lowercase()),
        }
    }

    /// One symbol per key, in the usual macOS order.
    pub fn display_parts(&self) -> Vec<String> {
        [
            (modifiers::CONTROL, "⌃"),
            (modifiers::OPTION, "⌥"),
            (modifiers::SHIFT, "⇧"),
            (modifiers::COMMAND, "⌘"),
        ]
        .into_iter()
        .filter(|(bit, _)| self.modifiers & bit != 0)
        .map(|(_, symbol)| symbol.to_owned())
        .chain([key_name(self.key_code)])
        .collect()
    }
}

fn letter(key_code: u32) -> Option<char> {
    Some(match key_code {
        0 => 'A',
        1 => 'S',
        2 => 'D',
        3 => 'F',
        4 => 'H',
        5 => 'G',
        6 => 'Z',
        7 => 'X',
        8 => 'C',
        9 => 'V',
        11 => 'B',
        12 => 'Q',
        13 => 'W',
        14 => 'E',
        15 => 'R',
        16 => 'Y',
        17 => 'T',
        31 => 'O',
        32 => 'U',
        34 => 'I',
        35 => 'P',
        37 => 'L',
        38 => 'J',
        40 => 'K',
        45 => 'N',
        46 => 'M',
        _ => return None,
    })
}

fn key_name(key_code: u32) -> String {
    match key_code {
        49 => "Space".to_owned(),
        123 => "←".to_owned(),
        124 => "→".to_owned(),
        125 => "↓".to_owned(),
        126 => "↑".to_owned(),
        code => letter(code).map_or_else(|| format!("#{code}"), String::from),
    }
}

/// Serializes shortcuts in the format written by the Swift versions of the app.
///
/// Swift encodes a dictionary with enum keys as a flat array of alternating keys and values, so
/// existing preferences stay readable in both directions.
///
/// ```
/// use ssvl_core::{decode_shortcuts, encode_shortcuts, Settings};
/// let shortcuts = Settings::default().shortcuts;
/// assert_eq!(decode_shortcuts(&encode_shortcuts(&shortcuts)), Some(shortcuts));
/// ```
pub fn encode_shortcuts(shortcuts: &Shortcuts) -> Vec<u8> {
    let items = shortcuts.iter().flat_map(|(action, shortcut)| {
        [
            Value::from(action.raw_value()),
            serde_json::json!({ "keyCode": shortcut.key_code, "modifiers": shortcut.modifiers }),
        ]
    });
    Value::Array(items.collect()).to_string().into_bytes()
}

/// Parses stored shortcuts; `None` when any part of the data is invalid.
pub fn decode_shortcuts(data: &[u8]) -> Option<Shortcuts> {
    let items: Vec<Value> = serde_json::from_slice(data).ok()?;
    let (pairs, []) = items.as_chunks::<2>() else { return None };
    pairs
        .iter()
        .map(|[action, shortcut]| {
            let action = WindowAction::from_raw(action.as_str()?)?;
            Some((action, Shortcut::deserialize(shortcut).ok()?))
        })
        .collect()
}
