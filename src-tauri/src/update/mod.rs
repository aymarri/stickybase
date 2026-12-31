//! Looking for a new version and installing it. This is the only part of the app that
//! goes online, and it does so only when someone clicks a button for it.

use crate::{settings, state::App, tray};
use serde::{Deserialize, Serialize};
use std::{
    cmp::Reverse,
    sync::{Mutex, MutexGuard, PoisonError},
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, Runtime, State};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

/// The page listens for this to follow an update that is being installed.
const EVENT: &str = "update";

const OFFLINE: &str =
    "Stickybase could not reach GitHub. Check your internet connection and try again.";
const NO_ANSWER: &str = "GitHub had no update information to give. Try again later.";
const UNSAFE: &str = "The download did not pass its safety check, so it was not installed. Nothing on your computer has changed.";
const NOT_INSTALLED: &str = "The update could not be installed. Your antivirus or Windows may have blocked it. You can still download it yourself.";
const NOT_SAVED: &str = "Your notes could not be saved, so the update was not installed. Your disk may be full, or another program may be using the notes file.";
const CHECK_FIRST: &str = "Check for updates again first.";

/// What the About page shows.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum Status {
    /// Updating from inside the app has not been tried on a real Mac.
    ByHand,
    Newest,
    Available {
        version: String,
        notes: String,
    },
    Downloading {
        percent: Option<u8>,
    },
    Installing,
    Problem {
        message: &'static str,
    },
}

#[derive(Default)]
pub struct Updates(Mutex<Inner>);

#[derive(Default)]
struct Inner {
    found: Option<Update>,
    /// Set from the click on the install button until it fails or the app closes.
    running: Option<Status>,
}

impl Updates {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Only the update that was found and shown can be installed, and only once.
    fn begin(&self) -> Option<Update> {
        let mut inner = self.lock();
        if inner.running.is_some() {
            return None;
        }
        let update = inner.found.take()?;
        inner.running = Some(Status::Downloading { percent: None });
        Some(update)
    }
}

#[tauri::command]
pub async fn check_for_updates(
    app: AppHandle,
    updates: State<'_, Updates>,
) -> Result<Status, String> {
    if cfg!(target_os = "macos") {
        return Ok(Status::ByHand);
    }
    if let Some(running) = updates.lock().running.clone() {
        return Ok(running);
    }
    Ok(match find(&app).await {
        Ok(Some(update)) => {
            let status = Status::Available {
                version: update.version.clone(),
                notes: changes(&update),
            };
            updates.lock().found = Some(update);
            status
        }
        Ok(None) => Status::Newest,
        Err(error) => Status::Problem {
            message: explain(&error),
        },
    })
}

/// What changed in one version, as `scripts/changes.sh` puts it in `latest.json`.
#[derive(Deserialize)]
struct Change {
    version: String,
    notes: String,
}

/// What changed since the version that is running, newest first. Someone who skipped a few
/// versions sees all of them.
fn changes(update: &Update) -> String {
    let own = numbers(&update.current_version);
    let newest = numbers(&update.version);
    let all = update.raw_json.get("changes").cloned().unwrap_or_default();
    let mut missed: Vec<Change> = serde_json::from_value(all).unwrap_or_default();
    missed.retain(|change| {
        let version = numbers(&change.version);
        version.is_some() && version > own && version <= newest
    });
    missed.sort_by_key(|change| Reverse(numbers(&change.version)));
    // With only one there is nothing to tell apart, and its number is above it already.
    match missed.as_slice() {
        [] => return update.body.clone().unwrap_or_default(),
        [only] => return only.notes.clone(),
        _ => {}
    }
    let parts: Vec<_> = missed
        .iter()
        .map(|change| format!("New in {}\n{}", change.version, change.notes.trim()))
        .collect();
    parts.join("\n\n")
}

fn numbers(version: &str) -> Option<Vec<u64>> {
    version.split('.').map(|part| part.parse().ok()).collect()
}

/// Downloads the update that was found, saves the notes and starts the installer, which opens
/// the new version. On Windows the app has closed before this returns.
#[tauri::command]
pub async fn install_update(app: AppHandle) {
    let updates = app.state::<Updates>();
    let Some(update) = updates.begin() else {
        if updates.lock().running.is_none() {
            tell(&app, problem(CHECK_FIRST));
        }
        return;
    };
    let tell_running = |status: Status| {
        updates.lock().running = Some(status.clone());
        tell(&app, status);
    };
    tell_running(Status::Downloading { percent: None });
    let result = match download(&update, |percent| {
        tell_running(Status::Downloading { percent });
    })
    .await
    {
        Ok(file) => {
            tell_running(Status::Installing);
            let app = app.clone();
            tauri::async_runtime::spawn_blocking(move || save_and_install(&app, &update, &file))
                .await
                .unwrap_or(Err(NOT_INSTALLED))
        }
        Err(error) => Err(explain(&error)),
    };
    if let Err(message) = result {
        updates.lock().running = None;
        tell(&app, problem(message));
    }
}

fn problem(message: &'static str) -> Status {
    Status::Problem { message }
}

fn tell(app: &AppHandle, status: Status) {
    let _ = app.emit_to("info", EVENT, status);
}

/// Asks GitHub for the newest version. Gives nothing when this one is as new, or newer.
async fn find<R: Runtime>(app: &AppHandle<R>) -> Result<Option<Update>, Error> {
    let for_exit = app.clone();
    app.updater_builder()
        .timeout(Duration::from_secs(20))
        // The download can take long on a slow connection, but not without any progress.
        .configure_client(|client| {
            client
                .connect_timeout(Duration::from_secs(15))
                .read_timeout(Duration::from_secs(30))
        })
        // Runs just before the installer starts.
        .on_before_exit(move || {
            if let Some(notes) = for_exit.try_state::<App>() {
                let _ = notes.save();
            }
            // Otherwise the old icon stays next to the new one.
            tray::set_visible(&for_exit, false);
        })
        .build()?
        .check()
        .await
}

/// Gives the installer, after checking that its signature fits our key and its version.
async fn download(update: &Update, mut progress: impl FnMut(Option<u8>)) -> Result<Vec<u8>, Error> {
    let (mut received, mut shown) = (0u64, None);
    update
        .download(
            |size, total| {
                received += size as u64;
                let percent = total
                    .filter(|total| *total > 0)
                    .map(|total| (received * 100 / total).min(100) as u8);
                if percent != shown {
                    shown = percent;
                    progress(percent);
                }
            },
            || {},
        )
        .await
}

fn save_and_install(app: &AppHandle, update: &Update, file: &[u8]) -> Result<(), &'static str> {
    settings::collect_typing(app);
    app.state::<App>().save().map_err(|_| NOT_SAVED)?;
    update.install(file).map_err(|error| {
        tray::set_visible(app, true);
        explain(&error)
    })?;
    // Not reached on Windows, where the installer opens the new version.
    app.restart()
}

/// Turns an error into something a person can act on.
fn explain(error: &Error) -> &'static str {
    match error {
        Error::Reqwest(error) if error.is_decode() && !error.is_timeout() => NO_ANSWER,
        Error::Reqwest(_) => OFFLINE,
        Error::ReleaseNotFound
        | Error::Serialization(_)
        | Error::Semver(_)
        | Error::Network(_)
        | Error::TargetNotFound(_)
        | Error::TargetsNotFound(_) => NO_ANSWER,
        Error::Minisign(_)
        | Error::Base64(_)
        | Error::SignatureUtf8(_)
        | Error::SignedVersionMismatch { .. }
        | Error::MissingSignedVersion
        | Error::InvalidUpdaterFormat => UNSAFE,
        _ => NOT_INSTALLED,
    }
}

#[cfg(test)]
mod tests;
