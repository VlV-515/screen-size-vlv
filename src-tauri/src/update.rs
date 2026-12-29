//! Finds, downloads and installs new versions of the app from its GitHub releases.
//!
//! This is the only network code of the app. Every package must be signed with the key whose
//! public half is in `tauri.conf.json`, for the version it claims to be. Without that key this
//! module does nothing.
//!
//! An installation replaces the whole bundle, with both programs. The background app then quits,
//! and only after it has ended this process opens the new one, so there are never two.

use std::path::PathBuf;
use std::process::Command;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Serialize;
use ssvl_core::{Notice, Text};
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

use crate::commands;

const LOOK_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    /// Nothing is known, or the last search failed.
    #[default]
    Idle,
    /// Looking because the user asked.
    Checking,
    /// The user asked, and this is the newest version.
    Latest,
    Found,
    Downloading,
    /// Verifying and replacing the app. This process must not end now.
    Installing,
    /// Replaced. It waits for the background app to end.
    Installed,
}

/// What the interface shows. Mirrored in `src/lib/types.ts`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Status {
    phase: Phase,
    version: Option<String>,
    /// Markdown.
    notes: String,
    percent: u8,
    error: Option<Problem>,
}

#[derive(Clone, Debug, Serialize)]
struct Problem {
    /// Key of the text that explains it.
    text: String,
    detail: String,
}

impl Problem {
    fn new(text: Text, detail: String) -> Self {
        Self { text: text.key(), detail }
    }
}

#[derive(Default)]
struct State {
    status: Status,
    update: Option<Update>,
    /// The background app ended.
    alone: bool,
}

/// The state of the search and the installation.
#[derive(Default)]
pub struct Updates(Mutex<State>);

fn lock(updates: &Updates) -> MutexGuard<'_, State> {
    updates.0.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn status(app: &AppHandle) -> Status {
    lock(&app.state::<Updates>()).status.clone()
}

/// Whether the app is being replaced, so this process has to stay.
pub fn installing(app: &AppHandle) -> bool {
    matches!(status(app).phase, Phase::Installing | Phase::Installed)
}

/// Changes the state and shows it.
fn change<T>(app: &AppHandle, work: impl FnOnce(&mut State) -> T) -> T {
    let result = work(&mut lock(&app.state::<Updates>()));
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || commands::emit_state(&handle));
    result
}

/// The `.app` this process runs from. Both programs live in its `Contents/MacOS`.
fn bundle() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?;
    let bundle = program.ancestors().find(|path| path.extension().is_some_and(|e| e == "app"));
    bundle.map(PathBuf::from)
}

/// Only a packaged app with a key can replace itself.
fn available(app: &AppHandle) -> bool {
    let key = app.config().plugins.0.get("updater").and_then(|updater| updater["pubkey"].as_str());
    key.is_some_and(|key| !key.is_empty()) && bundle().is_some()
}

fn failed(error: Error) -> Problem {
    let text = match error {
        Error::Reqwest(_) | Error::Network(_) | Error::ReleaseNotFound => Text::UpdateNetworkError,
        Error::Minisign(_)
        | Error::Base64(_)
        | Error::SignedVersionMismatch { .. }
        | Error::MissingSignedVersion => Text::UpdateSignatureError,
        _ => Text::UpdateError,
    };
    Problem::new(text, error.to_string())
}

/// Newest release, or `None` when this is the newest or there is none for this processor.
async fn find(app: &AppHandle) -> Result<Option<Update>, Problem> {
    if !available(app) {
        return Err(Problem::new(Text::UpdateOff, String::new()));
    }
    let updater = app.updater_builder().timeout(LOOK_TIMEOUT).build().map_err(failed)?;
    match updater.check().await {
        Ok(Some(mut update)) => {
            // The limit is for the question, not for a download over a slow connection.
            update.timeout = None;
            Ok(Some(update))
        }
        Ok(None) | Err(Error::TargetNotFound(_) | Error::TargetsNotFound(_)) => Ok(None),
        Err(error) => Err(failed(error)),
    }
}

/// The whole life of the process that the background app starts with `LOOK`: no window, one
/// search, one word.
pub fn look_and_end() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .build(crate::context())
        .expect("the bundled configuration is valid");
    match tauri::async_runtime::block_on(find(app.handle())) {
        Ok(Some(_)) => crate::notify(Notice::Found),
        Ok(None) => crate::notify(Notice::Latest),
        Err(_) => {}
    }
}

/// Looks for a new version without waiting for it. Unless the user asked, it says nothing when
/// there is none or it fails.
pub fn look(app: &AppHandle, asked: bool) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let busy = change(&app, |state| {
            let phase = state.status.phase;
            let busy = matches!(
                phase,
                Phase::Checking | Phase::Downloading | Phase::Installing | Phase::Installed
            );
            if asked && !busy {
                state.status.phase = Phase::Checking;
                state.status.error = None;
            }
            busy
        });
        if !busy {
            let found = find(&app).await;
            change(&app, |state| finish_look(state, asked, found));
        }
    });
}

fn finish_look(state: &mut State, asked: bool, found: Result<Option<Update>, Problem>) {
    let phase = state.status.phase;
    // Something the user asked for started meanwhile, and that one answers.
    if matches!(phase, Phase::Downloading | Phase::Installing | Phase::Installed)
        || (!asked && phase == Phase::Checking)
    {
        return;
    }
    match found {
        Ok(Some(update)) => {
            state.status = Status {
                phase: Phase::Found,
                version: Some(update.version.clone()),
                notes: update.body.clone().unwrap_or_default(),
                ..Status::default()
            };
            state.update = Some(update);
            crate::notify(Notice::Found);
        }
        Ok(None) => {
            let phase = if asked { Phase::Latest } else { Phase::Idle };
            state.status = Status { phase, ..Status::default() };
            state.update = None;
            crate::notify(Notice::Latest);
        }
        Err(problem) if asked => {
            // What was found before is still good.
            state.status.phase = if state.update.is_some() { Phase::Found } else { Phase::Idle };
            state.status.error = Some(problem);
        }
        Err(_) => {}
    }
}

/// Downloads the version found, replaces the app and opens the new one.
///
/// Closing the window during the download cancels it. Later, `main` keeps the process alive.
pub fn install(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let update = change(&app, |state| {
            let update = state.update.clone().filter(|_| state.status.phase == Phase::Found)?;
            state.status.phase = Phase::Downloading;
            (state.status.percent, state.status.error) = (0, None);
            Some(update)
        });
        let Some(update) = update else { return };
        match download_and_install(&app, &update).await {
            Ok(()) => {
                change(&app, |state| state.status.phase = Phase::Installed);
                crate::notify(Notice::Quit);
                open_new_version(&app);
            }
            Err(error) => {
                let alone = change(&app, |state| {
                    state.status.phase = Phase::Found;
                    state.status.error = Some(failed(error));
                    state.alone
                });
                // It only stayed to finish this.
                if alone || app.webview_windows().is_empty() {
                    app.exit(0);
                }
            }
        }
    });
}

/// The plugin finds the bundle two folders above this program and verifies the signature before it
/// touches anything.
async fn download_and_install(app: &AppHandle, update: &Update) -> Result<(), Error> {
    let (mut done, mut last) = (0u64, 0u8);
    let package = update
        .download(
            |size, total| {
                done += size as u64;
                let percent = total.filter(|t| *t > 0).map_or(0, |t| (done * 100 / t).min(100));
                if percent as u8 != last {
                    last = percent as u8;
                    change(app, |state| state.status.percent = last);
                }
            },
            || {},
        )
        .await?;
    change(app, |state| state.status.phase = Phase::Installing);
    update.install(package)
}

/// The background app ended. Returns whether this process should end too.
pub fn background_app_ended(app: &AppHandle) -> bool {
    lock(&app.state::<Updates>()).alone = true;
    open_new_version(app);
    !installing(app)
}

/// Opens the new version once it is in place and the old background app has ended.
fn open_new_version(app: &AppHandle) {
    let updates = app.state::<Updates>();
    // Held until the process ends: both callers may get here at the same time.
    let state = lock(&updates);
    if !state.alone || state.status.phase != Phase::Installed {
        return;
    }
    if let Some(bundle) = bundle() {
        // -n: macOS counts this process as the app, and would only bring it to the front.
        if let Err(error) = Command::new("/usr/bin/open").arg("-n").arg(bundle).status() {
            eprintln!("open: {error}");
        }
    }
    std::process::exit(0);
}
