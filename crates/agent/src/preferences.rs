//! Runs Preferences in the `preferences` binary, next to this one.
//!
//! It exits with its window, and macOS then takes back all the memory of the web view. Both sides
//! write words of `ssvl_core`, one per line. When either process dies, its pipes close: this app
//! then restores the shortcuts, and Preferences quits.

use std::cell::RefCell;
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::thread;

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2_app_kit::NSApplication;
use objc2_foundation::NSOperationQueue;
use ssvl_core::{Notice, Pane};

use crate::updates;

thread_local! {
    static CHILD: RefCell<Option<Child>> = const { RefCell::new(None) };
}

/// Opens Preferences, or brings them to the front.
pub fn show(pane: Pane) {
    if tell(pane.raw_value()) {
        return;
    }
    if let Err(error) = open(pane) {
        eprintln!("preferences: {error}");
    }
    if updates::found() && updates::automatic() {
        tell(Notice::Found.raw_value());
    }
}

/// Writes a word to Preferences. Fails when they are closed or already ended.
pub fn tell(word: &str) -> bool {
    CHILD.with_borrow_mut(|child| {
        let input = child.as_mut().and_then(|child| child.stdin.as_mut());
        input.is_some_and(|input| writeln!(input, "{word}").is_ok())
    })
}

/// The binary next to this one.
pub fn program() -> io::Result<PathBuf> {
    Ok(std::env::current_exe()?.with_file_name("preferences"))
}

fn open(pane: Pane) -> io::Result<()> {
    let mut child = Command::new(program()?)
        .arg(pane.raw_value())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let id = child.id();
    let output = child.stdout.take().expect("the output is piped");
    CHILD.set(Some(child));
    thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            if let Some(notice) = Notice::from_raw(&line) {
                on_main(move |mtm| receive(notice, mtm));
            }
        }
        on_main(move |mtm| closed(id, mtm));
    });
    Ok(())
}

fn receive(notice: Notice, mtm: MainThreadMarker) {
    match notice {
        Notice::Changed => crate::refresh(mtm, false),
        Notice::Recording => crate::refresh(mtm, true),
        Notice::Found => updates::set_found(true, mtm),
        Notice::Latest => updates::set_found(false, mtm),
        Notice::Quit => NSApplication::sharedApplication(mtm).terminate(None),
    }
}

/// The process ended, perhaps in the middle of a recording.
fn closed(id: u32, mtm: MainThreadMarker) {
    let ended = CHILD.with_borrow_mut(|child| child.take_if(|child| child.id() == id));
    if let Some(mut child) = ended {
        // It is about to exit. Waiting lets the system forget it.
        thread::spawn(move || child.wait());
        crate::refresh(mtm, false);
    }
}

pub fn on_main(work: impl Fn(MainThreadMarker) + Send + 'static) {
    let block = RcBlock::new(move || {
        if let Some(mtm) = MainThreadMarker::new() {
            work(mtm);
        }
    });
    // SAFETY: the closure is Send, and the main queue runs it on the main thread.
    unsafe { NSOperationQueue::mainQueue().addOperationWithBlock(&block) };
}
