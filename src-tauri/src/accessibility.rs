//! Safe wrapper over the Accessibility API.

use std::ptr::{self, NonNull};

use objc2_application_services::{
    kAXTrustedCheckOptionPrompt, AXError, AXIsProcessTrusted, AXIsProcessTrustedWithOptions,
    AXUIElement, AXValue, AXValueType,
};
use objc2_core_foundation::{
    CFArray, CFBoolean, CFDictionary, CFRetained, CFString, CFType, CGPoint, CGSize,
};
use ssvl_core::Rect;

/// Whether the user granted Accessibility permission.
pub fn is_trusted() -> bool {
    // SAFETY: takes no arguments and only reads the permission.
    unsafe { AXIsProcessTrusted() }
}

/// Shows the macOS dialog that leads to the permission.
pub fn request() {
    // SAFETY: the key is a constant of the framework and the value a CFBoolean, as documented.
    unsafe {
        let options =
            CFDictionary::from_slices(&[kAXTrustedCheckOptionPrompt], &[CFBoolean::new(true)]);
        AXIsProcessTrustedWithOptions(Some(options.as_opaque()));
    }
}

/// A window of another application.
pub struct Window(CFRetained<AXUIElement>);

impl Window {
    /// The focused window of an application or, failing that, its first one.
    pub fn focused(pid: i32) -> Option<Self> {
        // SAFETY: any process identifier is accepted; invalid ones fail on use.
        let app = unsafe { AXUIElement::new_application(pid) };
        if let Some(window) = attribute(&app, "AXFocusedWindow") {
            return window.downcast().ok().map(Self);
        }
        let windows = attribute(&app, "AXWindows")?.downcast::<CFArray>().ok()?;
        // SAFETY: AXWindows is documented as an array of AXUIElement, a CFType.
        let windows = unsafe { CFRetained::cast_unchecked::<CFArray<CFType>>(windows) };
        windows.get(0)?.downcast().ok().map(Self)
    }

    /// Position and size.
    pub fn frame(&self) -> Option<Rect> {
        let origin: CGPoint = value(&self.0, "AXPosition")?;
        let size: CGSize = value(&self.0, "AXSize")?;
        Some(Rect::new(origin.x, origin.y, size.width, size.height))
    }

    /// Moves and resizes the window; false when it rejects either change.
    pub fn set_frame(&self, frame: Rect) -> bool {
        let moved = set_value(&self.0, "AXPosition", CGPoint { x: frame.x, y: frame.y });
        let size = CGSize { width: frame.width, height: frame.height };
        let resized = set_value(&self.0, "AXSize", size);
        moved && resized
    }
}

fn attribute(element: &AXUIElement, name: &'static str) -> Option<CFRetained<CFType>> {
    let mut value: *const CFType = ptr::null();
    // SAFETY: `value` outlives the call and receives a retained object on success.
    let status = unsafe {
        element.copy_attribute_value(&CFString::from_static_str(name), NonNull::from(&mut value))
    };
    if status != AXError::Success {
        return None;
    }
    // SAFETY: the "copy" rule gives us ownership of the object.
    NonNull::new(value.cast_mut()).map(|value| unsafe { CFRetained::from_raw(value) })
}

/// Structures that an `AXValue` can hold, with their type code.
trait Geometry: Default {
    const KIND: AXValueType;
}

impl Geometry for CGPoint {
    const KIND: AXValueType = AXValueType::CGPoint;
}

impl Geometry for CGSize {
    const KIND: AXValueType = AXValueType::CGSize;
}

fn value<T: Geometry>(element: &AXUIElement, name: &'static str) -> Option<T> {
    let boxed = attribute(element, name)?.downcast::<AXValue>().ok()?;
    let mut out = T::default();
    // SAFETY: `out` has the structure that `KIND` names; other contents make the call fail.
    unsafe { boxed.value(T::KIND, NonNull::from(&mut out).cast()) }.then_some(out)
}

fn set_value<T: Geometry>(element: &AXUIElement, name: &'static str, mut value: T) -> bool {
    // SAFETY: `value` has the structure that `KIND` names and the call copies it.
    let Some(boxed) = (unsafe { AXValue::new(T::KIND, NonNull::from(&mut value).cast()) }) else {
        return false;
    };
    // SAFETY: the attribute accepts an AXValue of this kind.
    let status = unsafe { element.set_attribute_value(&CFString::from_static_str(name), &boxed) };
    status == AXError::Success
}
