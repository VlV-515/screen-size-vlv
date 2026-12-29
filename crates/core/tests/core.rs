//! Behavior and property tests of the core logic.

use proptest::prelude::*;
use ssvl_core::*;

const SCREEN: Rect = Rect { x: 0.0, y: 25.0, width: 1921.0, height: 1055.0 };
const WINDOW: Rect = Rect { x: 50.0, y: 60.0, width: 700.0, height: 5000.0 };

fn center(resizes: bool, mode: CenterSizingMode) -> CenterConfiguration {
    let mut settings = Settings::default();
    settings.set_toggle(Toggle::CenterResizesWindow, resizes);
    settings.center_mode = mode;
    settings.center_configuration()
}

#[test]
fn halves_round_outwards_on_odd_widths() {
    let c = center(true, CenterSizingMode::Relative);
    assert_eq!(
        target_frame(WindowAction::Left, SCREEN, WINDOW, &c),
        Rect::new(0.0, 25.0, 961.0, 1055.0)
    );
    assert_eq!(
        target_frame(WindowAction::Right, SCREEN, WINDOW, &c),
        Rect::new(960.0, 25.0, 961.0, 1055.0)
    );
    assert_eq!(target_frame(WindowAction::FullScreen, SCREEN, WINDOW, &c), SCREEN);
}

#[test]
fn center_honors_every_sizing_mode() {
    let screen = Rect::new(0.0, 0.0, 2000.0, 1000.0);
    let frame = |r, m| target_frame(WindowAction::Center, screen, WINDOW, &center(r, m));
    assert_eq!(frame(true, CenterSizingMode::Relative), Rect::new(150.0, 50.0, 1700.0, 900.0));
    assert_eq!(frame(true, CenterSizingMode::Absolute), Rect::new(600.0, 200.0, 800.0, 600.0));
    assert_eq!(frame(false, CenterSizingMode::Absolute), Rect::new(650.0, 0.0, 700.0, 1000.0));
}

#[test]
fn contains_excludes_the_far_edges() {
    let r = Rect::new(0.0, 0.0, 10.0, 10.0);
    assert!(r.contains(0.0, 9.9));
    for (x, y) in [(10.0, 5.0), (5.0, 10.0), (-0.1, 5.0), (5.0, -0.1)] {
        assert!(!r.contains(x, y));
    }
}

#[test]
fn defaults_match_a_fresh_installation() {
    let s = Settings::default();
    let on: Vec<_> = Toggle::ALL.into_iter().filter(|t| s.is_on(*t)).map(Toggle::key).collect();
    assert_eq!(
        on,
        [
            "showMenuBarIcon",
            "showTooltips",
            "showVisualOverlay",
            "shortcutsEnabled",
            "centerResizesWindow",
            "lookForUpdates"
        ]
    );
    assert_eq!(CenterField::ALL.map(|f| s.center_value(f)), [800.0, 600.0, 85.0, 90.0]);
    assert_eq!(s.shortcuts.len(), 4);
    assert_eq!(s.shortcuts[&WindowAction::Center].spaced_display_text(), "⌃ ⌘ ↓");
}

#[test]
fn raw_values_round_trip() {
    for a in WindowAction::ALL {
        assert_eq!(WindowAction::from_raw(a.raw_value()), Some(a));
        assert_eq!(WindowAction::from_id(a.id()), Some(a));
    }
    assert_eq!(WindowAction::from_id(0), None);
    for l in Language::ALL {
        assert_eq!(Language::from_raw(l.raw_value()), Some(l));
        assert!(!l.picker_title().is_empty());
    }
    assert_eq!(Language::from_raw("fr"), None);
    for m in [CenterSizingMode::Absolute, CenterSizingMode::Relative] {
        assert_eq!(CenterSizingMode::from_raw(m.raw_value()), Some(m));
    }
}

#[test]
fn storage_keys_are_unique() {
    let mut all: Vec<_> = Toggle::ALL.map(Toggle::key).to_vec();
    all.extend(CenterField::ALL.map(CenterField::key));
    all.extend([keys::LANGUAGE, keys::CENTER_SIZING_MODE, keys::THEME, keys::SHORTCUTS]);
    let total = all.len();
    all.sort_unstable();
    all.dedup();
    assert_eq!((all.len(), total), (16, 16));
}

#[test]
fn decodes_data_written_by_swift() {
    let swift =
        br#"["center",{"modifiers":256,"keyCode":106},"left",{"modifiers":3840,"keyCode":116}]"#;
    let decoded = decode_shortcuts(swift).unwrap();
    assert_eq!(decoded.len(), 2);
    assert_eq!(decoded[&WindowAction::Left], Shortcut { key_code: 116, modifiers: 3840 });
}

#[test]
fn rejects_malformed_shortcuts() {
    for bad in [
        "",
        "{}",
        r#"["left"]"#,
        r#"["up",{"keyCode":1,"modifiers":256}]"#,
        r#"["left",{"keyCode":1}]"#,
        r#"[1,{"keyCode":1,"modifiers":1}]"#,
    ] {
        assert_eq!(decode_shortcuts(bad.as_bytes()), None, "{bad}");
    }
    assert_eq!(decode_shortcuts(b"[]"), Some(Shortcuts::new()));
}

#[test]
fn every_text_exists_in_both_languages() {
    for language in Language::ALL {
        assert!(Text::ALL.iter().all(|k| !text(language, *k).is_empty()));
        assert!(WindowError::ALL.iter().all(|e| !e.title(language).is_empty()));
        assert!(WindowAction::ALL.iter().all(|a| !a.title(language).is_empty()));
    }
}

#[test]
fn a_bottom_dock_keeps_windows_below_the_menu_bar() {
    // Primary display of 1920x1080: 31 points of menu bar, 70 of Dock at the bottom.
    let visible = Rect::new(0.0, 70.0, 1920.0, 979.0).flipped(1080.0);
    let c = center(true, CenterSizingMode::Relative);
    let frame = target_frame(WindowAction::Left, visible, WINDOW, &c);
    assert_eq!(frame, Rect::new(0.0, 31.0, 960.0, 979.0));
}

#[test]
fn displays_at_other_heights_keep_their_position() {
    // Primary 1080 high; a 1440 display above it and a 900 display to the right, bottoms aligned.
    let above = Rect::new(0.0, 1080.0, 2560.0, 1440.0).flipped(1080.0);
    assert_eq!(above, Rect::new(0.0, -1440.0, 2560.0, 1440.0));
    let right = Rect::new(1920.0, 0.0, 1440.0, 900.0).flipped(1080.0);
    assert_eq!(right, Rect::new(1920.0, 180.0, 1440.0, 900.0));
    assert!(above.contains(100.0, -10.0) && right.contains(2000.0, 200.0));
}

#[test]
fn supported_keys_have_a_menu_equivalent() {
    let menu = |key_code| Shortcut { key_code, modifiers: 0 }.menu_key_equivalent();
    let arrows = ['\u{F702}', '\u{F703}', '\u{F701}', '\u{F700}'];
    assert_eq!([123, 124, 125, 126].map(|k| menu(k).unwrap()), arrows);
    assert_eq!([menu(49), menu(0), menu(99)], [Some(' '), Some('a'), None]);
}

#[test]
fn words_between_processes_survive_the_trip() {
    for pane in Pane::ALL {
        assert_eq!(Pane::from_raw(pane.raw_value()), Some(pane));
    }
    for notice in Notice::ALL {
        assert_eq!(Notice::from_raw(notice.raw_value()), Some(notice));
    }
    assert_eq!((Pane::from_raw(""), Notice::from_raw("other")), (None, None));
}

#[test]
fn event_flags_become_carbon_modifiers() {
    assert_eq!(
        modifiers::from_event_flags(1 << 18 | 1 << 20 | 1 << 16),
        modifiers::CONTROL | modifiers::COMMAND
    );
    assert_eq!(
        modifiers::from_event_flags(1 << 17 | 1 << 19),
        modifiers::SHIFT | modifiers::OPTION
    );
}

#[test]
fn previews_are_fractions_of_the_screen() {
    let c = center(true, CenterSizingMode::Relative);
    let screen = Rect::new(300.0, 40.0, 2000.0, 1000.0);
    assert_eq!(preview(WindowAction::Right, screen, &c), [0.5, 0.0, 0.5, 1.0]);
    assert_eq!(preview(WindowAction::Center, screen, &c), [0.075, 0.05, 0.85, 0.9]);
}

#[test]
fn names_of_options_round_trip() {
    assert!(Toggle::ALL.iter().all(|t| Toggle::from_key(t.key()) == Some(*t)));
    assert!(CenterField::ALL.iter().all(|f| CenterField::from_key(f.key()) == Some(*f)));
    assert!(Theme::ALL.iter().all(|t| Theme::from_raw(t.raw_value()) == Some(*t)));
}

/// Regenerate with `cargo run -p ssvl-core --example texts > src/lib/texts.json`.
#[test]
fn the_interface_has_the_same_texts() {
    assert_eq!(include_str!("../../../src/lib/texts.json"), texts_json());
}

proptest! {
    #[test]
    fn flipping_twice_changes_nothing(x in -5000i32..5000, y in -5000i32..5000, w in 1i32..5000, h in 1i32..5000, p in 600i32..3000) {
        let r = Rect::new(x.into(), y.into(), w.into(), h.into());
        prop_assert_eq!(r.flipped(p.into()).flipped(p.into()), r);
    }

    #[test]
    fn frames_are_integral_and_cover_the_screen(x in -5e3..5e3f64, y in -5e3..5e3f64, w in 200.0..8e3f64, h in 200.0..8e3f64) {
        let screen = Rect::new(x, y, w, h);
        let c = center(true, CenterSizingMode::Relative);
        for a in WindowAction::ALL {
            let f = target_frame(a, screen, screen, &c);
            for v in [f.x, f.y, f.width, f.height] { prop_assert_eq!(v, v.trunc()); }
            prop_assert!(f.x >= x.floor() && f.x + f.width <= (x + w).ceil() + 1.0);
        }
        let (l, r) = (target_frame(WindowAction::Left, screen, screen, &c), target_frame(WindowAction::Right, screen, screen, &c));
        prop_assert!(l.x + l.width >= r.x);
    }

    #[test]
    fn center_values_are_always_clamped(v in proptest::num::f64::NORMAL) {
        let mut s = Settings::default();
        for f in CenterField::ALL { s.set_center_value(f, v); }
        let c = s.center_configuration();
        prop_assert!((240.0..=1e4).contains(&c.absolute.0) && (160.0..=1e4).contains(&c.absolute.1));
        prop_assert!((10.0..=100.0).contains(&c.relative_percent.0));
    }

    #[test]
    fn shortcuts_round_trip(entries in proptest::collection::btree_map(1u32..=4, (any::<u32>(), any::<u32>()), 0..=4)) {
        let s: Shortcuts = entries.into_iter()
            .map(|(id, (key_code, modifiers))| (WindowAction::from_id(id).unwrap(), Shortcut { key_code, modifiers })).collect();
        prop_assert_eq!(decode_shortcuts(&encode_shortcuts(&s)), Some(s));
    }

    #[test]
    fn decoding_never_panics(data in proptest::collection::vec(any::<u8>(), 0..200)) {
        let _ = decode_shortcuts(&data);
    }
}
