//! Reasons an action can fail.

use crate::localization::Language;

/// Why a window could not be placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowError {
    /// The app lacks Accessibility permission.
    AccessibilityRequired,
    /// There is no application to act on.
    NoTargetApplication,
    /// The application has no usable window.
    NoTargetWindow,
    /// The current position or size could not be read.
    CannotReadWindowFrame,
    /// The window rejected the new position or size.
    CannotMoveWindow,
}

impl WindowError {
    /// Every error.
    pub const ALL: [Self; 5] = [
        Self::AccessibilityRequired,
        Self::NoTargetApplication,
        Self::NoTargetWindow,
        Self::CannotReadWindowFrame,
        Self::CannotMoveWindow,
    ];

    /// Short localized message for the overlay.
    pub fn title(self, language: Language) -> &'static str {
        let (english, spanish) = match self {
            Self::AccessibilityRequired => ("Accessibility Required", "Falta Accesibilidad"),
            Self::NoTargetApplication => ("No App", "Sin App"),
            Self::NoTargetWindow => ("No Window", "Sin Ventana"),
            Self::CannotReadWindowFrame => ("Cannot Read Window", "No se pudo leer"),
            Self::CannotMoveWindow => ("Cannot Move Window", "No se pudo mover"),
        };
        match language {
            Language::English => english,
            Language::SpanishMexico => spanish,
        }
    }
}
