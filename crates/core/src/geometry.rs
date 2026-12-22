//! Target frame calculation.

use crate::action::WindowAction;

/// A rectangle in points, with non-negative size.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    /// Smallest X.
    pub x: f64,
    /// Smallest Y.
    pub y: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

impl Rect {
    /// Creates a rectangle.
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self { x, y, width, height }
    }

    /// Horizontal center.
    pub fn mid_x(&self) -> f64 {
        self.x + self.width / 2.0
    }

    /// Vertical center.
    pub fn mid_y(&self) -> f64 {
        self.y + self.height / 2.0
    }

    /// Whether the point is inside; the maximum edges are excluded, as in `CGRectContainsPoint`.
    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }

    /// Converts between Cocoa screen coordinates (origin at the bottom left of the primary
    /// display) and Accessibility coordinates (origin at its top left). Its own inverse.
    ///
    /// ```
    /// use ssvl_core::Rect;
    /// // 1080 points high, 31 of menu bar and 70 of Dock.
    /// let visible = Rect::new(0.0, 70.0, 1920.0, 979.0);
    /// assert_eq!(visible.flipped(1080.0), Rect::new(0.0, 31.0, 1920.0, 979.0));
    /// ```
    pub fn flipped(&self, primary_height: f64) -> Self {
        Self { y: primary_height - self.y - self.height, ..*self }
    }

    /// Smallest rectangle with integer edges that contains this one, as in `CGRectIntegral`.
    ///
    /// ```
    /// use ssvl_core::Rect;
    /// assert_eq!(Rect::new(0.5, -0.5, 10.0, 10.0).integral(), Rect::new(0.0, -1.0, 11.0, 11.0));
    /// ```
    pub fn integral(&self) -> Self {
        let (x, y) = (self.x.floor(), self.y.floor());
        Self {
            x,
            y,
            width: (self.x + self.width).ceil() - x,
            height: (self.y + self.height).ceil() - y,
        }
    }
}

/// How the centered size is expressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CenterSizingMode {
    /// Fixed size in points.
    Absolute,
    /// Percentage of the visible screen area.
    Relative,
}

impl CenterSizingMode {
    /// Stable name used in the stored preferences.
    pub fn raw_value(self) -> &'static str {
        match self {
            Self::Absolute => "absolute",
            Self::Relative => "relative",
        }
    }

    /// Parses a stored name.
    pub fn from_raw(raw: &str) -> Option<Self> {
        [Self::Absolute, Self::Relative].into_iter().find(|m| m.raw_value() == raw)
    }
}

/// Validated options of the center action.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CenterConfiguration {
    /// Whether centering also resizes the window.
    pub resizes_window: bool,
    /// Which of the two sizes applies.
    pub mode: CenterSizingMode,
    /// Width and height in points.
    pub absolute: (f64, f64),
    /// Width and height as percentages.
    pub relative_percent: (f64, f64),
}

/// Computes where a window goes, in the coordinate space of `visible`.
///
/// ```
/// use ssvl_core::{target_frame, Rect, Settings, WindowAction};
/// let screen = Rect::new(0.0, 0.0, 1920.0, 1080.0);
/// let window = Rect::new(10.0, 10.0, 400.0, 300.0);
/// let center = Settings::default().center_configuration();
/// assert_eq!(
///     target_frame(WindowAction::Right, screen, window, &center),
///     Rect::new(960.0, 0.0, 960.0, 1080.0)
/// );
/// ```
pub fn target_frame(
    action: WindowAction,
    visible: Rect,
    current: Rect,
    center: &CenterConfiguration,
) -> Rect {
    let half = visible.width / 2.0;
    match action {
        WindowAction::Left => Rect { width: half, ..visible },
        WindowAction::Right => Rect { x: visible.mid_x(), width: half, ..visible },
        WindowAction::Center => {
            let (width, height) = center_size(visible, current, center);
            Rect {
                x: visible.mid_x() - width / 2.0,
                y: visible.mid_y() - height / 2.0,
                width,
                height,
            }
        }
        WindowAction::FullScreen => visible,
    }
    .integral()
}

fn center_size(visible: Rect, current: Rect, center: &CenterConfiguration) -> (f64, f64) {
    let fit = |(w, h): (f64, f64)| (w.min(visible.width), h.min(visible.height));
    if !center.resizes_window {
        return fit((current.width, current.height));
    }
    match center.mode {
        CenterSizingMode::Absolute => fit(center.absolute),
        CenterSizingMode::Relative => (
            visible.width * center.relative_percent.0 / 100.0,
            visible.height * center.relative_percent.1 / 100.0,
        ),
    }
}

/// Where the window of each action sits on a screen, as fractions of it, for the miniatures.
pub fn preview(action: WindowAction, screen: Rect, center: &CenterConfiguration) -> [f64; 4] {
    let screen = Rect { x: 0.0, y: 0.0, ..screen };
    // A sample window for the case where centering keeps the current size.
    let sample = Rect { width: screen.width * 0.5, height: screen.height * 0.6, ..screen };
    let f = target_frame(action, screen, sample, center);
    let fraction = |value: f64, total: f64| (value / total).clamp(0.0, 1.0);
    [
        fraction(f.x, screen.width),
        fraction(f.y, screen.height),
        fraction(f.width, screen.width),
        fraction(f.height, screen.height),
    ]
}
