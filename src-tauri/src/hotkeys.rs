//! Global shortcuts through the Carbon hotkey API, which has no replacement in AppKit.

use std::cell::{OnceCell, RefCell};
use std::ffi::c_void;
use std::ptr;

use ssvl_core::{Shortcut, WindowAction};

type OSStatus = i32;
type HotKeyRef = *mut c_void;
type EventRef = *mut c_void;
type Handler = extern "C" fn(*mut c_void, EventRef, *mut c_void) -> OSStatus;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct EventHotKeyID {
    signature: u32,
    id: u32,
}

#[repr(C)]
struct EventTypeSpec {
    class: u32,
    kind: u32,
}

const SIGNATURE: u32 = u32::from_be_bytes(*b"SSVL");
const CLASS_KEYBOARD: u32 = u32::from_be_bytes(*b"keyb");
const HOT_KEY_PRESSED: u32 = 5;
const PARAM_DIRECT_OBJECT: u32 = u32::from_be_bytes(*b"----");
const TYPE_HOT_KEY_ID: u32 = u32::from_be_bytes(*b"hkid");

#[link(name = "Carbon", kind = "framework")]
extern "C" {
    fn GetApplicationEventTarget() -> *mut c_void;
    fn InstallEventHandler(
        target: *mut c_void,
        handler: Handler,
        type_count: usize,
        types: *const EventTypeSpec,
        user_data: *mut c_void,
        out: *mut *mut c_void,
    ) -> OSStatus;
    fn GetEventParameter(
        event: EventRef,
        name: u32,
        desired_type: u32,
        actual_type: *mut u32,
        buffer_size: usize,
        actual_size: *mut usize,
        data: *mut c_void,
    ) -> OSStatus;
    fn RegisterEventHotKey(
        key_code: u32,
        modifiers: u32,
        id: EventHotKeyID,
        target: *mut c_void,
        options: u32,
        out: *mut HotKeyRef,
    ) -> OSStatus;
    fn UnregisterEventHotKey(hot_key: HotKeyRef) -> OSStatus;
}

type Callback = Box<dyn Fn(WindowAction)>;

thread_local! {
    static CALLBACK: OnceCell<Callback> = const { OnceCell::new() };
    static REGISTERED: RefCell<Vec<HotKeyRef>> = const { RefCell::new(Vec::new()) };
}

extern "C" fn on_event(_: *mut c_void, event: EventRef, _: *mut c_void) -> OSStatus {
    let mut id = EventHotKeyID::default();
    // SAFETY: the buffer is an EventHotKeyID of the size passed, the type requested.
    let status = unsafe {
        GetEventParameter(
            event,
            PARAM_DIRECT_OBJECT,
            TYPE_HOT_KEY_ID,
            ptr::null_mut(),
            size_of::<EventHotKeyID>(),
            ptr::null_mut(),
            ptr::from_mut(&mut id).cast(),
        )
    };
    if status == 0 && id.signature == SIGNATURE {
        if let Some(action) = WindowAction::from_id(id.id) {
            CALLBACK.with(|callback| {
                if let Some(run) = callback.get() {
                    run(action);
                }
            });
        }
    }
    0
}

/// Sets what a shortcut does. Call once, on the main thread.
pub fn install(callback: impl Fn(WindowAction) + 'static) {
    if CALLBACK.with(|cell| cell.set(Box::new(callback))).is_err() {
        return;
    }
    let types = EventTypeSpec { class: CLASS_KEYBOARD, kind: HOT_KEY_PRESSED };
    // SAFETY: `types` is copied by the call and `on_event` has the expected signature.
    let status = unsafe {
        InstallEventHandler(
            GetApplicationEventTarget(),
            on_event,
            1,
            &types,
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    if status != 0 {
        eprintln!("hotkeys: InstallEventHandler returned {status}");
    }
}

/// Replaces all registered shortcuts. Combinations taken by another app are skipped.
pub fn register(shortcuts: &[(WindowAction, Shortcut)]) {
    REGISTERED.with_borrow_mut(|registered| {
        for hot_key in registered.drain(..) {
            // SAFETY: it came from RegisterEventHotKey and is released once.
            unsafe { UnregisterEventHotKey(hot_key) };
        }
        for (action, shortcut) in shortcuts {
            let id = EventHotKeyID { signature: SIGNATURE, id: action.id() };
            let mut hot_key = ptr::null_mut();
            // SAFETY: `hot_key` is a valid out pointer.
            let status = unsafe {
                RegisterEventHotKey(
                    shortcut.key_code,
                    shortcut.modifiers,
                    id,
                    GetApplicationEventTarget(),
                    0,
                    &mut hot_key,
                )
            };
            if status == 0 && !hot_key.is_null() {
                registered.push(hot_key);
            }
        }
    });
}
