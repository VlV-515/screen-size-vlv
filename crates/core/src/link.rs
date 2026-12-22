//! What the background app and the Preferences process tell each other, one word per line.

/// A section of Preferences that the background app can ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    /// The first section, or whichever is open.
    General,
    /// Version and links.
    About,
}

impl Pane {
    /// Every section.
    pub const ALL: [Self; 2] = [Self::General, Self::About];

    /// Word that represents the section.
    pub fn raw_value(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::About => "about",
        }
    }

    /// Section for a word.
    pub fn from_raw(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|pane| pane.raw_value() == raw)
    }
}

/// What Preferences reports to the background app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    /// The stored settings changed, or a recording ended.
    Changed,
    /// A shortcut is being recorded, so the current ones must let key presses through.
    Recording,
    /// The user wants to quit the whole app.
    Quit,
}

impl Notice {
    /// Every notice.
    pub const ALL: [Self; 3] = [Self::Changed, Self::Recording, Self::Quit];

    /// Word that represents the notice.
    pub fn raw_value(self) -> &'static str {
        match self {
            Self::Changed => "changed",
            Self::Recording => "recording",
            Self::Quit => "quit",
        }
    }

    /// Notice for a word.
    pub fn from_raw(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|notice| notice.raw_value() == raw)
    }
}
