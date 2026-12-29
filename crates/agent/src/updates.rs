//! Looks for new versions when the app opens and every six hours, unless the user turned it off.
//!
//! This process never loads network code: the `preferences` binary does the search without a
//! window, says what it found and ends. Downloading and installing also happen there, only after a
//! click.

use std::cell::Cell;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, SystemTime};

use objc2::rc::autoreleasepool;
use objc2::MainThreadMarker;
use ssvl_core::{Notice, Toggle, LOOK};
use ssvl_macos::store::Store;

use crate::{preferences, status_item};

const LOOK_EVERY: Duration = Duration::from_secs(6 * 3600);
/// How often it sees whether it is time to look, or whether the preference changed.
const TICK: Duration = Duration::from_secs(300);

thread_local! {
    static FOUND: Cell<bool> = const { Cell::new(false) };
}

/// Whether a new version waits for the user. Only the main thread knows.
pub fn found() -> bool {
    FOUND.get()
}

/// Remembers the result of a search and shows it in the menu.
pub fn set_found(found: bool, mtm: MainThreadMarker) {
    FOUND.set(found);
    status_item::update(&Store::standard().load(), mtm);
}

/// Whether the app may look without being asked.
pub fn automatic() -> bool {
    autoreleasepool(|_| Store::standard().load().is_on(Toggle::LookForUpdates))
}

pub fn keep_looking() {
    thread::spawn(|| {
        let mut last: Option<SystemTime> = None;
        loop {
            // A clock set back must not stop the searches.
            let recent = last.is_some_and(|at| at.elapsed().is_ok_and(|past| past < LOOK_EVERY));
            if !recent && automatic() {
                last = Some(SystemTime::now());
                if let Some(notice) = look() {
                    preferences::on_main(move |mtm| tell(notice, mtm));
                }
            }
            thread::sleep(TICK);
        }
    });
}

/// Waits for one search. `None` means that it failed, which is not worth a notice.
fn look() -> Option<Notice> {
    let output = Command::new(preferences::program().ok()?)
        .arg(LOOK)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    Notice::from_raw(String::from_utf8(output.stdout).ok()?.trim())
}

fn tell(notice: Notice, mtm: MainThreadMarker) {
    set_found(notice == Notice::Found, mtm);
    if notice == Notice::Found {
        // Preferences may be open. They read the version on their own.
        preferences::tell(notice.raw_value());
    }
}
