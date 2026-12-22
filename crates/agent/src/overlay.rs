//! The notice shown after an action: a native panel that never takes focus.

use std::cell::{Cell, RefCell};
use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{define_class, msg_send, AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAnimationContext, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
    NSAttributedStringNSStringDrawing, NSBackingStoreType, NSBezierPath, NSColor, NSFont,
    NSFontAttributeName, NSFontWeightBold, NSFontWeightSemibold, NSForegroundColorAttributeName,
    NSPanel, NSScreenSaverWindowLevel, NSView, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{
    NSArray, NSAttributedString, NSDictionary, NSPoint, NSRect, NSRunLoop, NSRunLoopCommonModes,
    NSSize, NSString, NSTimer,
};
use ssvl_core::{Rect, Theme};

const WIDTH: f64 = 220.0;
const HEIGHT: f64 = 176.0;
const SCREEN: Rect = Rect { x: 48.0, y: 26.0, width: 124.0, height: 80.0 };
const FADE_IN: f64 = 0.12;
const VISIBLE: f64 = 0.82;
const FADE_OUT: f64 = 0.22;

/// What the notice draws above its title.
#[derive(Clone, Copy, Debug)]
pub enum Art {
    /// A small screen with the window in place, as fractions.
    Placement([f64; 4]),
    /// An exclamation mark.
    Warning,
}

/// Ayu colors, the same values as `src/app.css`.
#[derive(Clone, Copy)]
struct Palette {
    panel: u32,
    line: u32,
    ink: u32,
    muted: u32,
    accent: u32,
    danger: u32,
}

const DARK: Palette = Palette {
    panel: 0x0f131a,
    line: 0x252c38,
    ink: 0xc8c6bf,
    muted: 0x8d95a1,
    accent: 0xe6b450,
    danger: 0xf26d78,
};
const LIGHT: Palette = Palette {
    panel: 0xf3f4f5,
    line: 0xd5d9dd,
    ink: 0x3f454b,
    muted: 0x626a72,
    accent: 0xf2ae49,
    danger: 0xbd3247,
};

fn color(rgb: u32, alpha: f64) -> Retained<NSColor> {
    let part = |shift: u32| f64::from((rgb >> shift) & 0xff) / 255.0;
    NSColor::colorWithSRGBRed_green_blue_alpha(part(16), part(8), part(0), alpha)
}

fn rounded(rect: Rect, radius: f64) -> Retained<NSBezierPath> {
    let rect = NSRect::new(NSPoint::new(rect.x, rect.y), NSSize::new(rect.width, rect.height));
    NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect, radius, radius)
}

fn styled(text: &str, size: f64, bold: bool, ink: u32) -> Retained<NSAttributedString> {
    // SAFETY: constants exported by AppKit.
    let (weight, font_key, color_key) = unsafe {
        let weight = if bold { NSFontWeightBold } else { NSFontWeightSemibold };
        (weight, NSFontAttributeName, NSForegroundColorAttributeName)
    };
    let font = NSFont::systemFontOfSize_weight(size, weight);
    let ink = color(ink, 1.0);
    let values: [&AnyObject; 2] = [&font, &ink];
    let attributes = NSDictionary::from_slices(&[font_key, color_key], &values);
    // SAFETY: the values have the types these attributes expect.
    unsafe {
        NSAttributedString::initWithString_attributes(
            NSAttributedString::alloc(),
            &NSString::from_str(text),
            Some(&attributes),
        )
    }
}

/// Draws a line of text centered at `y`, shrinking it to fit the panel.
fn draw_text(text: &str, size: f64, bold: bool, ink: u32, y: f64) {
    let mut line = styled(text, size, bold, ink);
    let limit = WIDTH - 28.0;
    if line.size().width > limit {
        line = styled(text, size * limit / line.size().width, bold, ink);
    }
    let bounds = line.size();
    line.drawAtPoint(NSPoint::new((WIDTH - bounds.width) / 2.0, y - bounds.height / 2.0));
}

struct Ivars {
    art: Art,
    title: String,
    theme: Theme,
}

define_class!(
    // SAFETY: NSView allows subclassing and the class does not implement Drop.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    struct OverlayView;

    impl OverlayView {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty: NSRect) {
            self.draw();
        }
    }
);

impl OverlayView {
    fn new(mtm: MainThreadMarker, ivars: Ivars) -> Retained<Self> {
        let frame = NSRect::new(NSPoint::ZERO, NSSize::new(WIDTH, HEIGHT));
        let this = Self::alloc(mtm).set_ivars(ivars);
        // SAFETY: designated initializer of NSView.
        unsafe { msg_send![super(this), initWithFrame: frame] }
    }

    fn is_dark(&self) -> bool {
        match self.ivars().theme {
            Theme::Dark => true,
            Theme::Light => false,
            Theme::System => {
                // SAFETY: constants exported by AppKit.
                let (light, dark) = unsafe { (NSAppearanceNameAqua, NSAppearanceNameDarkAqua) };
                self.effectiveAppearance()
                    .bestMatchFromAppearancesWithNames(&NSArray::from_slice(&[light, dark]))
                    .is_some_and(|name| *name == *dark)
            }
        }
    }

    fn draw(&self) {
        let palette = if self.is_dark() { DARK } else { LIGHT };
        let card = rounded(Rect::new(0.5, 0.5, WIDTH - 1.0, HEIGHT - 1.0), 18.0);
        color(palette.panel, 0.96).setFill();
        card.fill();
        color(palette.line, 1.0).setStroke();
        card.stroke();

        match self.ivars().art {
            Art::Placement(placement) => draw_placement(placement, palette),
            Art::Warning => draw_text("!", 64.0, true, palette.danger, SCREEN.mid_y()),
        }
        draw_text(&self.ivars().title, 17.0, false, palette.ink, 138.0);
    }
}

fn draw_placement([x, y, width, height]: [f64; 4], palette: Palette) {
    const GAP: f64 = 5.0;
    let border = rounded(SCREEN, 9.0);
    border.setLineWidth(2.0);
    color(palette.muted, 1.0).setStroke();
    border.stroke();
    let (w, h) = (SCREEN.width - 2.0 * GAP, SCREEN.height - 2.0 * GAP);
    let window = Rect::new(SCREEN.x + GAP + x * w, SCREEN.y + GAP + y * h, width * w, height * h);
    color(palette.accent, 1.0).setFill();
    rounded(window, 5.0).fill();
}

thread_local! {
    static PANEL: RefCell<Option<Retained<NSPanel>>> = const { RefCell::new(None) };
    /// Counts notices, so an old timer cannot close a newer one.
    static CURRENT: Cell<u64> = const { Cell::new(0) };
}

/// Shows a notice centered on a visible area, replacing the previous one.
pub fn show(visible: Rect, art: Art, title: &str, theme: Theme) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let (x, y) = (visible.mid_x() - WIDTH / 2.0, visible.mid_y() - HEIGHT / 2.0);
    let frame = ssvl_macos::screens::to_cocoa(Rect::new(x, y, WIDTH, HEIGHT), mtm);
    let view = OverlayView::new(mtm, Ivars { art, title: title.to_owned(), theme });
    let panel = panel(mtm, frame);
    panel.setContentView(Some(&view));

    if let Some(old) = PANEL.replace(Some(panel.clone())) {
        old.close();
    }
    let id = CURRENT.get() + 1;
    CURRENT.set(id);

    panel.orderFrontRegardless();
    fade(&panel, 1.0, FADE_IN, None);
    let block = RcBlock::new(move |_: NonNull<NSTimer>| hide(id));
    // SAFETY: the timer runs on the main run loop, the thread that owns the block.
    unsafe {
        let timer = NSTimer::timerWithTimeInterval_repeats_block(VISIBLE, false, &block);
        NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
    }
}

fn panel(mtm: MainThreadMarker, frame: NSRect) -> Retained<NSPanel> {
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        frame,
        NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    // SAFETY: `Retained` owns the panel, so AppKit must not release it on close.
    unsafe { panel.setReleasedWhenClosed(false) };
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setOpaque(false);
    panel.setHasShadow(false);
    panel.setIgnoresMouseEvents(true);
    panel.setLevel(NSScreenSaverWindowLevel);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    panel.setAlphaValue(0.0);
    panel
}

/// Fades a notice out and closes it, unless a newer one replaced it.
fn hide(id: u64) {
    if CURRENT.get() != id {
        return;
    }
    let close = RcBlock::new(move || {
        if CURRENT.get() == id {
            if let Some(panel) = PANEL.take() {
                panel.close();
            }
        }
    });
    if let Some(panel) = PANEL.with_borrow(Clone::clone) {
        fade(&panel, 0.0, FADE_OUT, Some(&close));
    }
}

fn fade(panel: &NSPanel, alpha: f64, seconds: f64, done: Option<&RcBlock<dyn Fn()>>) {
    let changes = RcBlock::new(|context: NonNull<NSAnimationContext>| {
        // SAFETY: the context is valid during the callback.
        unsafe { context.as_ref() }.setDuration(seconds);
        // SAFETY: `animator` returns a proxy that accepts the messages of the window.
        unsafe {
            let animator: Retained<AnyObject> = msg_send![panel, animator];
            let _: () = msg_send![&*animator, setAlphaValue: alpha];
        }
    });
    NSAnimationContext::runAnimationGroup_completionHandler(&changes, done.map(|block| &**block));
}
