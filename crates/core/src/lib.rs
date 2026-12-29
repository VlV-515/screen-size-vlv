//! Platform-independent logic of Screen size vlv.
//!
//! Everything here is pure and free of `unsafe`; the macOS integration lives in the
//! other crates.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod action;
mod error;
mod geometry;
mod link;
mod localization;
mod settings;
mod shortcut;

pub use action::WindowAction;
pub use error::WindowError;
pub use geometry::{preview, target_frame, CenterConfiguration, CenterSizingMode, Rect};
pub use link::{Notice, Pane, LOOK};
pub use localization::{text, texts_json, Language, Text};
pub use settings::{keys, CenterField, Settings, Theme, Toggle};
pub use shortcut::{decode_shortcuts, encode_shortcuts, modifiers, Shortcut, Shortcuts};
