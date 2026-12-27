//! Tauri commands for updating the desktop app and the installed `cpc` CLI.
//!
//! Windows, macOS, and packaged Linux builds (`AppImage`, `.deb`) update
//! through `tauri-plugin-updater` (`latest.json`). Standalone Linux tarball
//! installs (`install.sh`) and every `cpc` CLI update use the signed release
//! manifest shared with the CLI through `chipacabra_app::self_update`.

use chipacabra_app::self_update::DownloadProgress;
use chipacabra_core::self_update::locate_cli;
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

/// Update information shown in the update dialog and Settings.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SelfUpdateView {
    /// Version currently running.
    current_version: String,
    /// Version available from the signed release manifest.
    version: String,
    /// Release notes, when the manifest includes them.
    notes: Option<String>,
    /// Publication date string, when present.
    date: Option<String>,
}

/// Update information for the installed `cpc` CLI.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CliUpdateView {
    /// Version reported by the installed `cpc --version`.
    current_version: String,
    /// Version available from the signed release manifest.
    version: String,
    /// Path of the installed `cpc` executable.
    path: String,
}

/// Result returned when a full self-update finishes without restarting GUI.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FullUpdateOutcome {
    /// Whether the installed `cpc` CLI binary was updated.
    cli_updated: bool,
    /// Whether the desktop GUI application was updated.
    gui_updated: bool,
    /// Whether the GUI is restarting into a newly installed version.
    restarted: bool,
}

/// Download or install progress emitted while updating the desktop app or CLI.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SelfUpdateProgress {
    /// Bytes downloaded so far.
    downloaded: u64,
    /// Total archive size, when known.
    total: Option<u64>,
    /// What is being updated: `app` or `cli`.
    source: String,
    /// Current phase: `downloading` or `installing`.
    stage: String,
}

/// Emits one self-update progress event.
fn emit_progress(app: &AppHandle, source: &str, stage: &str, downloaded: u64, total: Option<u64>) {
    let _ = app.emit(
        "self-update-progress",
        SelfUpdateProgress {
            downloaded,
            total,
            source: source.to_owned(),
            stage: stage.to_owned(),
        },
    );
}

/// Checks for an available desktop application update.
#[tauri::command]
pub(crate) async fn self_update_check(app: AppHandle) -> Result<Option<SelfUpdateView>, String> {
    #[cfg(target_os = "linux")]
    {
        if uses_tauri_updater(&app) {
            check_desktop_plugin(app).await
        } else {
            check_desktop_linux().await
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        check_desktop_plugin(app).await
    }
}

/// Downloads, verifies and installs the available desktop update, then restarts.
#[tauri::command]
pub(crate) async fn self_update_install(
    app: AppHandle,
    state: State<'_, crate::AppState>,
) -> Result<(), String> {
    let handle = state.operations.begin(
        "self-update",
        "updating Chipacabra",
        crate::operations::global_claims(),
        Some(&app),
    )?;
    let result = install_desktop_update(app).await;
    drop(handle);
    result
}

/// Performs a full one-click update of all installed Chipacabra components:
/// updates `cpc` CLI first (if installed and outdated), then updates the
/// desktop GUI and restarts it when needed.
#[tauri::command]
pub(crate) async fn full_update_install(
    app: AppHandle,
    state: State<'_, crate::AppState>,
) -> Result<FullUpdateOutcome, String> {
    let handle = state.operations.begin(
        "self-update",
        "updating Chipacabra",
        crate::operations::global_claims(),
        Some(&app),
    )?;
    let result = run_full_update(app).await;
    drop(handle);
    result
}

/// Executes the CLI-then-GUI full update sequence.
async fn run_full_update(app: AppHandle) -> Result<FullUpdateOutcome, String> {
    let cli_app = app.clone();
    let cli_updated = tauri::async_runtime::spawn_blocking(move || maybe_update_cli(&cli_app))
        .await
        .map_err(|error| format!("CLI update task failed: {error}"))??;

    let gui_available = self_update_check(app.clone()).await?.is_some();
    if gui_available {
        install_desktop_update(app).await?;
        return Ok(FullUpdateOutcome {
            cli_updated,
            gui_updated: true,
            restarted: true,
        });
    }

    if !cli_updated {
        return Err("no update available".to_owned());
    }

    Ok(FullUpdateOutcome {
        cli_updated: true,
        gui_updated: false,
        restarted: false,
    })
}

/// Installs the desktop update via the platform's active backend, then restarts.
async fn install_desktop_update(app: AppHandle) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        if uses_tauri_updater(&app) {
            install_desktop_plugin(app).await
        } else {
            install_desktop_linux(app).await
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        install_desktop_plugin(app).await
    }
}

/// Updates `cpc` CLI if it is installed on disk and behind the latest release.
///
/// Returns `Ok(false)` when `cpc` is absent or already up to date.
fn maybe_update_cli(app: &AppHandle) -> Result<bool, String> {
    let Some(installed) = locate_cli()? else {
        return Ok(false);
    };
    let Some(update) = chipacabra_app::self_update::check_cli(&installed.version)? else {
        return Ok(false);
    };
    let events_app = app.clone();
    emit_progress(&events_app, "cli", "downloading", 0, update.asset.size);
    let mut progress = |DownloadProgress { downloaded, total }| {
        let stage = if total.is_some_and(|size| size > 0 && downloaded >= size) {
            "installing"
        } else {
            "downloading"
        };
        emit_progress(&events_app, "cli", stage, downloaded, total);
    };
    chipacabra_app::self_update::install_cli_at(&update, &installed.path, &mut progress)?;
    Ok(true)
}

/// Whether this Linux desktop build should update through `tauri-plugin-updater`.
#[cfg(target_os = "linux")]
fn uses_tauri_updater(app: &AppHandle) -> bool {
    use tauri::Manager as _;

    linux_uses_tauri_updater(
        tauri::utils::platform::bundle_type(),
        app.env().appimage.is_some(),
    )
}

/// Selects the Linux updater backend from the detected bundle type and `$APPIMAGE`.
///
/// `AppImage` and `.deb` packages update through `tauri-plugin-updater` using
/// `latest.json`, while standalone tarball installs (`install.sh`) keep using
/// `chipacabra-release.json` and in-place binary replacement.
#[cfg(any(target_os = "linux", test))]
fn linux_uses_tauri_updater(
    bundle: Option<tauri::utils::config::BundleType>,
    has_appimage_env: bool,
) -> bool {
    use tauri::utils::config::BundleType;

    has_appimage_env || matches!(bundle, Some(BundleType::AppImage | BundleType::Deb))
}

/// Checks the signed manifest for a desktop update on Linux.
#[cfg(target_os = "linux")]
async fn check_desktop_linux() -> Result<Option<SelfUpdateView>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let current = env!("CARGO_PKG_VERSION");
        let update = chipacabra_app::self_update::check_gui(current)?;
        Ok::<_, String>(update.map(|update| SelfUpdateView {
            current_version: current.to_owned(),
            version: update.version().to_owned(),
            notes: None,
            date: update.manifest.published_at,
        }))
    })
    .await
    .map_err(|error| format!("self-update task failed: {error}"))?
}

/// Downloads and installs the desktop update on Linux, then restarts.
#[cfg(target_os = "linux")]
async fn install_desktop_linux(app: AppHandle) -> Result<(), String> {
    let progress_app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let current = env!("CARGO_PKG_VERSION");
        let update = chipacabra_app::self_update::check_gui(current)?
            .ok_or_else(|| "no update available".to_owned())?;
        emit_progress(&progress_app, "app", "downloading", 0, update.asset.size);
        let mut progress = |DownloadProgress { downloaded, total }| {
            let stage = if total.is_some_and(|size| size > 0 && downloaded >= size) {
                "installing"
            } else {
                "downloading"
            };
            emit_progress(&progress_app, "app", stage, downloaded, total);
        };
        chipacabra_app::self_update::install_gui(&update, &mut progress)
    })
    .await
    .map_err(|error| format!("self-update task failed: {error}"))??;
    app.restart();
}

/// Checks the Tauri updater endpoint for a desktop release.
async fn check_desktop_plugin(app: AppHandle) -> Result<Option<SelfUpdateView>, String> {
    use tauri_plugin_updater::UpdaterExt;

    let updater = app
        .updater_builder()
        .build()
        .map_err(|error| error.to_string())?;
    let update = updater.check().await.map_err(|error| error.to_string())?;
    Ok(update.map(|update| SelfUpdateView {
        current_version: update.current_version,
        version: update.version,
        notes: update.body,
        date: update.date.map(|date| date.to_string()),
    }))
}

/// Downloads, verifies and installs the desktop update through the Tauri
/// updater plugin, then restarts.
async fn install_desktop_plugin(app: AppHandle) -> Result<(), String> {
    use tauri_plugin_updater::UpdaterExt;

    let updater = app
        .updater_builder()
        .build()
        .map_err(|error| error.to_string())?;
    let Some(update) = updater.check().await.map_err(|error| error.to_string())? else {
        return Err("no update available".to_owned());
    };
    let download_app = app.clone();
    let finish_app = app.clone();
    let mut downloaded = 0u64;
    update
        .download_and_install(
            move |chunk, total| {
                downloaded = downloaded.saturating_add(u64::try_from(chunk).unwrap_or(u64::MAX));
                emit_progress(&download_app, "app", "downloading", downloaded, total);
            },
            move || {
                emit_progress(&finish_app, "app", "installing", 0, None);
            },
        )
        .await
        .map_err(|error| error.to_string())?;
    app.restart();
}

/// Checks the installed `cpc` CLI for an available update.
#[tauri::command]
pub(crate) async fn cli_update_check() -> Result<Option<CliUpdateView>, String> {
    tauri::async_runtime::spawn_blocking(check_cli_update)
        .await
        .map_err(|error| format!("CLI update task failed: {error}"))?
}

/// Installs the available `cpc` CLI update over the located executable.
#[tauri::command]
pub(crate) async fn cli_update_install(
    app: AppHandle,
    state: State<'_, crate::AppState>,
) -> Result<(), String> {
    let handle = state.operations.begin(
        "cli-update",
        "updating cpc",
        crate::operations::global_claims(),
        Some(&app),
    )?;
    let result = tauri::async_runtime::spawn_blocking(move || install_cli_update(&app))
        .await
        .map_err(|error| format!("CLI update task failed: {error}"));
    drop(handle);
    result?
}

/// Locates `cpc`, reads its version and checks the signed release manifest.
fn check_cli_update() -> Result<Option<CliUpdateView>, String> {
    let installed = locate_cli()?.ok_or_else(|| "cpc CLI was not found".to_owned())?;
    let update = chipacabra_app::self_update::check_cli(&installed.version)?;
    Ok(update.map(|update| CliUpdateView {
        current_version: installed.version,
        version: update.version().to_owned(),
        path: installed.path.display().to_string(),
    }))
}

/// Locates `cpc`, re-checks the manifest and installs the update at its path.
fn install_cli_update(app: &AppHandle) -> Result<(), String> {
    let installed = locate_cli()?.ok_or_else(|| "cpc CLI was not found".to_owned())?;
    let update = chipacabra_app::self_update::check_cli(&installed.version)?
        .ok_or_else(|| "no CLI update available".to_owned())?;
    let events_app = app.clone();
    emit_progress(&events_app, "cli", "downloading", 0, update.asset.size);
    let mut progress = |DownloadProgress { downloaded, total }| {
        let stage = if total.is_some_and(|size| size > 0 && downloaded >= size) {
            "installing"
        } else {
            "downloading"
        };
        emit_progress(&events_app, "cli", stage, downloaded, total);
    };
    chipacabra_app::self_update::install_cli_at(&update, &installed.path, &mut progress)
}

#[cfg(test)]
mod tests {
    use super::linux_uses_tauri_updater;
    use tauri::utils::config::BundleType;

    #[test]
    fn selects_tauri_updater_for_linux_appimage_and_deb_only() {
        assert!(linux_uses_tauri_updater(Some(BundleType::AppImage), true));
        assert!(linux_uses_tauri_updater(Some(BundleType::AppImage), false));
        assert!(linux_uses_tauri_updater(Some(BundleType::Deb), false));
        assert!(linux_uses_tauri_updater(None, true));
        assert!(!linux_uses_tauri_updater(None, false));
        assert!(!linux_uses_tauri_updater(Some(BundleType::Rpm), false));
    }
}
