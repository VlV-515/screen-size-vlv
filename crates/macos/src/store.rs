//! Preferences in `NSUserDefaults`, with the keys and formats of the Swift versions.
//!
//! Only known keys are read or written; anything else in the domain is left alone.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSData, NSNumber, NSString, NSUserDefaults};
use ssvl_core::{
    decode_shortcuts, encode_shortcuts, keys, CenterField, CenterSizingMode, Language, Settings,
    Theme, Toggle,
};

/// A preferences domain.
pub struct Store(Retained<NSUserDefaults>);

impl Store {
    /// The domain of the app.
    pub fn standard() -> Self {
        Self(NSUserDefaults::standardUserDefaults())
    }

    /// Reads every preference; missing or invalid values take their default.
    pub fn load(&self) -> Settings {
        let mut settings = Settings::default();
        if let Some(language) = self.string(keys::LANGUAGE, Language::from_raw) {
            settings.language = language;
        }
        if let Some(theme) = self.string(keys::THEME, Theme::from_raw) {
            settings.theme = theme;
        }
        if let Some(mode) = self.string(keys::CENTER_SIZING_MODE, CenterSizingMode::from_raw) {
            settings.center_mode = mode;
        }
        for toggle in Toggle::ALL {
            if let Some(value) = self.number(toggle.key()) {
                settings.set_toggle(toggle, value.boolValue());
            }
        }
        for field in CenterField::ALL {
            if let Some(value) = self.number(field.key()) {
                settings.set_center_value(field, value.doubleValue());
            }
        }
        let data = self.0.dataForKey(&NSString::from_str(keys::SHORTCUTS));
        if let Some(shortcuts) = data.and_then(|data| decode_shortcuts(&data.to_vec())) {
            settings.shortcuts = shortcuts;
        }
        settings
    }

    /// Writes the values that differ.
    pub fn save_changes(&self, before: &Settings, after: &Settings) {
        if before.language != after.language {
            self.set(keys::LANGUAGE, &NSString::from_str(after.language.raw_value()));
        }
        if before.theme != after.theme {
            self.set(keys::THEME, &NSString::from_str(after.theme.raw_value()));
        }
        if before.center_mode != after.center_mode {
            self.set(keys::CENTER_SIZING_MODE, &NSString::from_str(after.center_mode.raw_value()));
        }
        for toggle in Toggle::ALL {
            if before.is_on(toggle) != after.is_on(toggle) {
                self.set(toggle.key(), &NSNumber::new_bool(after.is_on(toggle)));
            }
        }
        for field in CenterField::ALL {
            if before.center_value(field) != after.center_value(field) {
                self.set(field.key(), &NSNumber::new_f64(after.center_value(field)));
            }
        }
        if before.shortcuts != after.shortcuts {
            self.set(keys::SHORTCUTS, &NSData::with_bytes(&encode_shortcuts(&after.shortcuts)));
        }
        // Waits until the other process can read the values.
        self.0.synchronize();
    }

    fn string<T>(&self, key: &str, parse: fn(&str) -> Option<T>) -> Option<T> {
        parse(&self.0.stringForKey(&NSString::from_str(key))?.to_string())
    }

    fn number(&self, key: &str) -> Option<Retained<NSNumber>> {
        self.0.objectForKey(&NSString::from_str(key))?.downcast().ok()
    }

    fn set(&self, key: &str, value: &AnyObject) {
        // SAFETY: callers only pass NSString, NSNumber and NSData, which are property list types.
        unsafe { self.0.setObject_forKey(Some(value), &NSString::from_str(key)) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2::AnyThread;
    use ssvl_core::{Shortcut, WindowAction};

    /// A throwaway domain, removed on drop.
    struct Domain(Store, Retained<NSString>);

    impl Domain {
        fn new(name: &str) -> Self {
            let name = NSString::from_str(&format!("ssvl-test-{name}-{}", std::process::id()));
            let defaults =
                NSUserDefaults::initWithSuiteName(NSUserDefaults::alloc(), Some(&name)).unwrap();
            defaults.removePersistentDomainForName(&name);
            Self(Store(defaults), name)
        }
    }

    impl Drop for Domain {
        fn drop(&mut self) {
            self.0 .0.removePersistentDomainForName(&self.1);
        }
    }

    #[test]
    fn an_empty_domain_gives_the_defaults() {
        assert_eq!(Domain::new("empty").0.load(), Settings::default());
    }

    #[test]
    fn every_change_survives_a_reload() {
        let domain = Domain::new("reload");
        let before = Settings::default();
        let mut after = before.clone();
        after.language = Language::SpanishMexico;
        after.theme = Theme::Light;
        after.center_mode = CenterSizingMode::Absolute;
        Toggle::ALL.iter().for_each(|t| after.set_toggle(*t, !before.is_on(*t)));
        CenterField::ALL.iter().for_each(|f| after.set_center_value(*f, 77.0));
        after.shortcuts.remove(&WindowAction::Left);
        after.shortcuts.insert(WindowAction::Right, Shortcut { key_code: 0, modifiers: 256 });
        domain.0.save_changes(&before, &after);
        assert_eq!(domain.0.load(), after);
    }

    #[test]
    fn unknown_keys_and_invalid_values_are_left_alone() {
        let domain = Domain::new("foreign");
        domain.0.set("workspaces", &NSData::with_bytes(b"[1]"));
        domain.0.set(keys::LANGUAGE, &NSString::from_str("fr"));
        domain.0.set(keys::SHORTCUTS, &NSData::with_bytes(b"broken"));
        assert_eq!(domain.0.load(), Settings::default());
        let mut after = Settings::default();
        after.theme = Theme::System;
        domain.0.save_changes(&Settings::default(), &after);
        let kept = domain.0 .0.dataForKey(&NSString::from_str("workspaces")).unwrap();
        assert_eq!(kept.to_vec(), b"[1]");
    }
}
