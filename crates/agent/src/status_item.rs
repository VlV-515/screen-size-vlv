//! Menu bar icon and its menu.

use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{sel, AnyThread, MainThreadMarker};
use objc2_app_kit::{
    NSApplication, NSEventModifierFlags, NSImage, NSMenu, NSMenuItem, NSSquareStatusItemLength,
    NSStatusBar, NSStatusItem,
};
use objc2_foundation::{NSData, NSSize, NSString};
use ssvl_core::{modifiers, text, Settings, Shortcut, Text, Toggle, WindowAction};

use crate::updates;

const ICON: &[u8] = include_bytes!("../tray.png");
const ICON_SIDE: f64 = 18.0;

thread_local! {
    static ITEM: RefCell<Option<Retained<NSStatusItem>>> = const { RefCell::new(None) };
}

/// What a menu item does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Action(WindowAction),
    Preferences,
    About,
    Updates,
    Quit,
}

impl Choice {
    /// Number that AppKit keeps in the menu item.
    fn tag(self) -> isize {
        match self {
            Self::Preferences => -1,
            Self::About => -2,
            Self::Quit => -3,
            Self::Updates => -4,
            Self::Action(action) => action.id() as isize,
        }
    }

    pub fn from_tag(tag: isize) -> Option<Self> {
        match tag {
            -1 => Some(Self::Preferences),
            -2 => Some(Self::About),
            -3 => Some(Self::Quit),
            -4 => Some(Self::Updates),
            id => WindowAction::from_id(u32::try_from(id).ok()?).map(Self::Action),
        }
    }
}

/// Shows, updates or removes the icon to match the settings and the last search for updates.
pub fn update(settings: &Settings, mtm: MainThreadMarker) {
    let bar = NSStatusBar::systemStatusBar();
    if !settings.is_on(Toggle::ShowMenuBarIcon) {
        if let Some(item) = ITEM.take() {
            bar.removeStatusItem(&item);
        }
        return;
    }
    let item = ITEM.take().unwrap_or_else(|| {
        let item = bar.statusItemWithLength(NSSquareStatusItemLength);
        let image = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(ICON));
        if let (Some(button), Some(image)) = (item.button(mtm), image) {
            image.setTemplate(true);
            image.setSize(NSSize::new(ICON_SIDE, ICON_SIDE));
            button.setImage(Some(&image));
            button.setToolTip(Some(&NSString::from_str("Screen size vlv")));
        }
        item
    });
    item.setMenu(Some(&menu(settings, mtm)));
    ITEM.set(Some(item));
}

fn menu(settings: &Settings, mtm: MainThreadMarker) -> Retained<NSMenu> {
    let language = settings.language;
    let command = |key| Some((key, NSEventModifierFlags::Command));
    let menu = NSMenu::new(mtm);
    let add = |choice, title, key| menu.addItem(&item(choice, title, key, mtm));
    for action in WindowAction::ALL {
        let key = settings.shortcuts.get(&action).and_then(key_equivalent);
        add(Choice::Action(action), action.title(language), key);
    }
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    add(Choice::Preferences, text(language, Text::Preferences), command(','));
    add(Choice::About, text(language, Text::AboutScreenSize), None);
    let updates = if updates::found() { Text::UpdateAvailable } else { Text::CheckForUpdates };
    add(Choice::Updates, text(language, updates), None);
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    add(Choice::Quit, text(language, Text::Quit), command('q'));
    menu
}

fn item(
    choice: Choice,
    title: &str,
    key: Option<(char, NSEventModifierFlags)>,
    mtm: MainThreadMarker,
) -> Retained<NSMenuItem> {
    let item = NSMenuItem::new(mtm);
    item.setTitle(&NSString::from_str(title));
    item.setTag(choice.tag());
    if let Some((key, flags)) = key {
        item.setKeyEquivalent(&NSString::from_str(key.encode_utf8(&mut [0; 4])));
        item.setKeyEquivalentModifierMask(flags);
    }
    let delegate = NSApplication::sharedApplication(mtm).delegate();
    let target: Option<&AnyObject> = delegate.as_deref().map(AsRef::as_ref);
    // SAFETY: the delegate implements `choose:` and lives as long as the app.
    unsafe {
        item.setTarget(target);
        item.setAction(Some(sel!(choose:)));
    }
    item
}

/// A shortcut as AppKit draws it next to a menu item.
fn key_equivalent(shortcut: &Shortcut) -> Option<(char, NSEventModifierFlags)> {
    let flags = [
        (modifiers::CONTROL, NSEventModifierFlags::Control),
        (modifiers::OPTION, NSEventModifierFlags::Option),
        (modifiers::SHIFT, NSEventModifierFlags::Shift),
        (modifiers::COMMAND, NSEventModifierFlags::Command),
    ]
    .into_iter()
    .filter(|(bit, _)| shortcut.modifiers & bit != 0)
    .fold(NSEventModifierFlags::empty(), |all, (_, flag)| all | flag);
    Some((shortcut.menu_key_equivalent()?, flags))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_survives_its_tag() {
        let actions = WindowAction::ALL.map(Choice::Action);
        let others = [Choice::Preferences, Choice::About, Choice::Updates, Choice::Quit];
        for choice in actions.into_iter().chain(others) {
            assert_eq!(Choice::from_tag(choice.tag()), Some(choice));
        }
        assert_eq!(Choice::from_tag(99), None);
    }

    #[test]
    fn default_shortcuts_reach_the_menu() {
        let (key, flags) = key_equivalent(&WindowAction::Left.default_shortcut()).unwrap();
        assert_eq!(key, '\u{F702}');
        assert_eq!(flags, NSEventModifierFlags::Control | NSEventModifierFlags::Command);
    }
}
