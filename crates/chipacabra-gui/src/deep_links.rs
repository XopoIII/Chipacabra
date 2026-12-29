//! Desktop deep-link state, plugin wiring and `take_deep_link` command.

use chipacabra_core::deep_link::{DeepLink, parse_deep_link};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_deep_link::DeepLinkExt;

use crate::AppState;

/// Registers the scheme where supported and forwards incoming links to the webview.
pub(crate) fn setup(app: &mut tauri::App) {
    #[cfg(any(windows, target_os = "linux"))]
    {
        let _ = app.deep_link().register_all();
    }
    let initial = app
        .deep_link()
        .get_current()
        .ok()
        .flatten()
        .and_then(|urls| {
            urls.into_iter()
                .find_map(|url| parse_deep_link(url.as_str()))
        });
    if let Some(link) = initial {
        store(app.handle(), link);
    }
    let handle = app.handle().clone();
    app.deep_link().on_open_url(move |event| {
        let link = event
            .urls()
            .into_iter()
            .find_map(|url| parse_deep_link(url.as_str()));
        if let Some(link) = link {
            store(&handle, link);
            let _ = handle.emit("deep-link", ());
            crate::tray::show_main(&handle);
        }
    });
}

/// Stores a pending deep link for the webview to consume.
fn store(app: &AppHandle, link: DeepLink) {
    if let Some(state) = app.try_state::<AppState>()
        && let Ok(mut pending) = state.deep_link.lock()
    {
        *pending = Some(link);
    }
}

/// Returns and clears the pending deep-link action, if any.
#[tauri::command]
pub(crate) fn take_deep_link(state: State<'_, AppState>) -> Result<Option<DeepLink>, String> {
    let mut pending = state
        .deep_link
        .lock()
        .map_err(|_| "deep-link state is poisoned".to_owned())?;
    Ok(pending.take())
}
