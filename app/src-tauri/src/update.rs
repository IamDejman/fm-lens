//! Putting a downloaded update in place on macOS (see app/src/update.ts).
//!
//! The updater swaps the app's bundle for the new one and deletes the old. macOS then no longer recognises the app that
//! is still running from it: it refuses it file panels, and asking for one ends the app. So a new version only waits
//! here once it is downloaded and its signature checked, and takes this one's place as FM Lens ends: on Relaunch to
//! update, or when the user quits.

use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use tauri::{AppHandle, Manager, ResourceId, State, Webview};
use tauri_plugin_updater::{Error, Update};

/// The version that waits for FM Lens to end, with its signed archive.
#[derive(Default)]
pub struct WaitingUpdate(Mutex<Option<(Update, Vec<u8>)>>);

/// Downloads the update the updater's `check` found (`rid`), checks its signature and keeps it until FM Lens ends.
/// `timeout` is in milliseconds.
#[tauri::command]
pub async fn download_update(
    webview: Webview,
    waiting: State<'_, WaitingUpdate>,
    rid: ResourceId,
    timeout: u64,
) -> Result<(), Error> {
    let found = webview.resources_table().get::<Update>(rid)?;
    let mut update = Update::clone(&found);
    update.timeout = Some(Duration::from_millis(timeout));
    let archive = update.download(|_, _| {}, || {}).await?;
    *waiting.0.lock().unwrap_or_else(PoisonError::into_inner) = Some((update, archive));
    Ok(())
}

/// Puts the waiting version in place and starts it. When that fails, FM Lens carries on as it is and the version still
/// waits. On Windows the update's installer starts the new version itself (see app/src/update.ts).
#[tauri::command(async)]
pub fn restart_app(app: AppHandle, waiting: State<'_, WaitingUpdate>) -> Result<(), Error> {
    let mut waiting = waiting.0.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((update, archive)) = waiting.as_ref() {
        update.install(archive)?;
    }
    *waiting = None;
    app.request_restart();
    Ok(())
}

/// Puts the waiting version in place as FM Lens ends, so that it runs the next time. Not where macOS would ask for an
/// administrator's password, which nobody expects on quitting: there the version waits for Relaunch to update.
pub fn install_on_exit(app: &AppHandle) {
    let waiting = app.state::<WaitingUpdate>();
    // Held only while Relaunch puts the version in place, which may itself wait for this thread.
    let Ok(mut waiting) = waiting.0.try_lock() else {
        return;
    };
    let replaceable =
        std::env::current_exe().is_ok_and(|exe| crate::app_bundle(&exe).is_some_and(|bundle| replaceable(bundle)));
    if !replaceable {
        return;
    }
    if let Some((update, archive)) = waiting.take() {
        // A failure leaves this version in place, and the next run finds the update again.
        let _ = update.install(archive);
    }
}

/// Whether this user may put another bundle in the place of `bundle`, which takes writing to it and to its folder.
#[cfg(target_os = "macos")]
fn replaceable(bundle: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;

    let writable = |path: &Path| {
        // SAFETY: the path ends in a nul, and access only reads it.
        std::ffi::CString::new(path.as_os_str().as_bytes())
            .is_ok_and(|path| unsafe { libc::access(path.as_ptr(), libc::W_OK) } == 0)
    };
    writable(bundle) && bundle.parent().is_some_and(writable)
}

/// Only macOS installs an update as the app ends: elsewhere none waits here.
#[cfg(not(target_os = "macos"))]
fn replaceable(_: &Path) -> bool {
    false
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn an_app_its_user_may_not_change_is_left_alone_on_quitting() {
        let folder = std::env::temp_dir().join(format!("fmlens-replaceable-{}", std::process::id()));
        let bundle = folder.join("FM Lens.app");
        std::fs::create_dir_all(&bundle).unwrap();
        let allow = |path: &Path, mode| std::fs::set_permissions(path, PermissionsExt::from_mode(mode)).unwrap();
        assert!(replaceable(&bundle));
        allow(&folder, 0o555);
        assert!(!replaceable(&bundle), "a folder that is not the user's to change");
        allow(&folder, 0o755);
        allow(&bundle, 0o555);
        assert!(!replaceable(&bundle), "an app that is not the user's to change");
        allow(&bundle, 0o755);
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(!replaceable(&bundle), "an app that is gone");
    }
}
