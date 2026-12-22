//! Finds the target window and places it.

use std::cell::Cell;
use std::ptr::NonNull;

use block2::RcBlock;
use objc2_app_kit::{
    NSRunningApplication, NSWorkspace, NSWorkspaceApplicationKey,
    NSWorkspaceDidActivateApplicationNotification,
};
use objc2_foundation::NSNotification;
use ssvl_core::{target_frame, CenterConfiguration, Rect, WindowAction, WindowError};
use ssvl_macos::{accessibility, screens};

thread_local! {
    /// Last active application other than this one, for actions chosen while preferences are open.
    static LAST_OTHER: Cell<Option<i32>> = const { Cell::new(None) };
}

/// The process of an application, unless it is this app or its Preferences, which share a bundle.
fn other(app: &NSRunningApplication) -> Option<i32> {
    let pid = app.processIdentifier();
    let own = NSRunningApplication::currentApplication();
    let same_bundle = own.bundleIdentifier().is_some_and(|id| app.bundleIdentifier() == Some(id));
    (pid > 0 && pid != own.processIdentifier() && !same_bundle).then_some(pid)
}

/// Starts remembering the active application. Call once, on the main thread.
pub fn watch_active_application() {
    let block = RcBlock::new(|notification: NonNull<NSNotification>| {
        // SAFETY: the notification is valid during the callback.
        let info = unsafe { notification.as_ref() }.userInfo();
        // SAFETY: constant exported by AppKit.
        let app = info.and_then(|info| info.objectForKey(unsafe { NSWorkspaceApplicationKey }));
        let app = app.and_then(|app| app.downcast::<NSRunningApplication>().ok());
        if let Some(pid) = app.and_then(|app| other(&app)) {
            LAST_OTHER.set(Some(pid));
        }
    });
    let workspace = NSWorkspace::sharedWorkspace();
    // The application in front right now will not send a notification.
    LAST_OTHER.set(workspace.frontmostApplication().and_then(|app| other(&app)));
    let center = workspace.notificationCenter();
    // SAFETY: NSWorkspace posts on the main thread, where the block was created. The center keeps
    // the observer for the life of the app.
    unsafe {
        center.addObserverForName_object_queue_usingBlock(
            Some(NSWorkspaceDidActivateApplicationNotification),
            None,
            None,
            &block,
        );
    }
}

/// Applies an action to the front window and returns the visible area it was placed in.
pub fn perform(action: WindowAction, center: &CenterConfiguration) -> Result<Rect, WindowError> {
    if !accessibility::is_trusted() {
        accessibility::request();
        return Err(WindowError::AccessibilityRequired);
    }
    let front = NSWorkspace::sharedWorkspace().frontmostApplication();
    let pid = front
        .and_then(|app| other(&app))
        .or_else(|| LAST_OTHER.get())
        .ok_or(WindowError::NoTargetApplication)?;
    let window = accessibility::Window::focused(pid).ok_or(WindowError::NoTargetWindow)?;
    let current = window.frame().ok_or(WindowError::CannotReadWindowFrame)?;
    let visible = screens::visible_for(&current).ok_or(WindowError::CannotReadWindowFrame)?;
    if window.set_frame(target_frame(action, visible, current, center)) {
        Ok(visible)
    } else {
        Err(WindowError::CannotMoveWindow)
    }
}
