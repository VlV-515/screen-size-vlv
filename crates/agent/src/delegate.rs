//! Receives the events of the application and of its menu.

use objc2::rc::Retained;
use objc2::runtime::NSObject;
use objc2::{define_class, msg_send, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSApplication, NSApplicationDelegate, NSMenuItem};
use objc2_foundation::{NSNotification, NSObjectProtocol};
use ssvl_core::Pane;

use crate::preferences;
use crate::status_item::Choice;

define_class!(
    // SAFETY: NSObject has no subclassing requirements and the class does not implement Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    pub struct Delegate;

    // SAFETY: NSObjectProtocol has no safety requirements.
    unsafe impl NSObjectProtocol for Delegate {}

    // SAFETY: the methods have the signatures that the protocol declares.
    unsafe impl NSApplicationDelegate for Delegate {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn did_finish_launching(&self, _: &NSNotification) {
            crate::start(self.mtm());
        }

        /// Opening the app again is the way back when the menu bar icon is hidden.
        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn should_handle_reopen(&self, _: &NSApplication, _: bool) -> bool {
            preferences::show(Pane::General);
            false
        }
    }

    impl Delegate {
        #[unsafe(method(choose:))]
        fn choose(&self, item: &NSMenuItem) {
            match Choice::from_tag(item.tag()) {
                Some(Choice::Action(action)) => crate::perform(action),
                Some(Choice::Preferences) => preferences::show(Pane::General),
                Some(Choice::About) => preferences::show(Pane::About),
                Some(Choice::Updates) => preferences::show(Pane::Updates),
                Some(Choice::Quit) => NSApplication::sharedApplication(self.mtm()).terminate(None),
                None => {}
            }
        }
    }
);

impl Delegate {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        // SAFETY: `init` of NSObject takes no arguments.
        unsafe { msg_send![super(this), init] }
    }
}
