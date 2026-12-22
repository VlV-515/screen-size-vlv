//! Displays, in Accessibility coordinates: origin at the top left of the primary display.

use objc2::MainThreadMarker;
use objc2_app_kit::NSScreen;
use objc2_foundation::{NSPoint, NSRect, NSSize};
use ssvl_core::Rect;

fn from_cocoa(rect: NSRect, primary_height: f64) -> Rect {
    Rect::new(rect.origin.x, rect.origin.y, rect.size.width, rect.size.height)
        .flipped(primary_height)
}

/// Height of the display with the menu bar, always the first one.
fn primary_height(mtm: MainThreadMarker) -> f64 {
    NSScreen::screens(mtm).firstObject().map_or(0.0, |screen| screen.frame().size.height)
}

/// Visible area, without menu bar and Dock, of the display that holds the center of a window.
pub fn visible_for(window: &Rect) -> Option<Rect> {
    let mtm = MainThreadMarker::new()?;
    let height = primary_height(mtm);
    NSScreen::screens(mtm)
        .iter()
        .find(|s| from_cocoa(s.frame(), height).contains(window.mid_x(), window.mid_y()))
        .map(|s| from_cocoa(s.visibleFrame(), height))
        .or_else(main_visible)
}

/// Visible area of the display with keyboard focus.
pub fn main_visible() -> Option<Rect> {
    let mtm = MainThreadMarker::new()?;
    Some(from_cocoa(NSScreen::mainScreen(mtm)?.visibleFrame(), primary_height(mtm)))
}

/// Converts back to Cocoa coordinates.
pub fn to_cocoa(rect: Rect, mtm: MainThreadMarker) -> NSRect {
    let rect = rect.flipped(primary_height(mtm));
    NSRect::new(NSPoint::new(rect.x, rect.y), NSSize::new(rect.width, rect.height))
}
