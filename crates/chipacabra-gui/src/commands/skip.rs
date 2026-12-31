use chipacabra_core::config::Profile;
use tauri::{AppHandle, State};

use crate::{AppState, UpdateView, resolve_profile, update_key};

/// Skips one offered version in the profile and moves it to the skipped cache.
#[tauri::command]
pub(crate) async fn skip_update(
    profile_path: Option<String>,
    key: String,
    days: Option<u32>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let path = resolve_profile(profile_path);
    let update = {
        let cached = state
            .updates
            .lock()
            .map_err(|_| "update cache is poisoned".to_owned())?;
        if let Some(found) = cached.iter().find(|update| update_key(update) == key) {
            found.clone()
        } else {
            drop(cached);
            let system = state
                .system_updates
                .lock()
                .map_err(|_| "system update cache is poisoned".to_owned())?;
            system
                .iter()
                .find(|update| update_key(update) == key)
                .cloned()
                .ok_or_else(|| "update is no longer available; run a check again".to_owned())?
        }
    };
    let is_system = update.origin() == chipacabra_core::model::UpdateOrigin::System;
    let mut profile = Profile::load_or_default(&path).map_err(|error| error.to_string())?;
    if let Some(days) = days {
        profile
            .skip_update_days(&update, days, chipacabra_core::policy::today_days())
            .map_err(|error| error.to_string())?;
    } else {
        profile.skip_update(&update);
    }
    profile.save(&path).map_err(|error| error.to_string())?;
    let _ = chipacabra_core::gist_sync::auto_sync(&path);
    {
        let mut cached = if is_system {
            state
                .system_updates
                .lock()
                .map_err(|_| "system update cache is poisoned".to_owned())?
        } else {
            state
                .updates
                .lock()
                .map_err(|_| "update cache is poisoned".to_owned())?
        };
        let mut skipped = if is_system {
            state
                .system_skipped
                .lock()
                .map_err(|_| "system skipped cache is poisoned".to_owned())?
        } else {
            state
                .skipped
                .lock()
                .map_err(|_| "skipped update cache is poisoned".to_owned())?
        };
        cached.retain(|cached| update_key(cached) != key);
        skipped.retain(|cached| update_key(cached) != key);
        skipped.push(update);
    }
    crate::tray::set_count(&app, state.total_update_count());
    crate::check_cache::skip_update(&state, &key);
    Ok(())
}

/// Restores one skipped offered version and returns it to the active cache.
#[tauri::command]
pub(crate) async fn unskip_update(
    profile_path: Option<String>,
    key: String,
    version: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<UpdateView, String> {
    let path = resolve_profile(profile_path);
    let update = {
        let skipped = state
            .skipped
            .lock()
            .map_err(|_| "skipped update cache is poisoned".to_owned())?;
        if let Some(found) = skipped
            .iter()
            .find(|update| update_key(update) == key && update.available == version)
        {
            found.clone()
        } else {
            drop(skipped);
            let system = state
                .system_skipped
                .lock()
                .map_err(|_| "system skipped cache is poisoned".to_owned())?;
            system
                .iter()
                .find(|update| update_key(update) == key && update.available == version)
                .cloned()
                .ok_or_else(|| {
                    "skipped update is no longer available; run a check again".to_owned()
                })?
        }
    };
    let is_system = update.origin() == chipacabra_core::model::UpdateOrigin::System;
    let mut profile = Profile::load_or_default(&path).map_err(|error| error.to_string())?;
    if !profile.unskip_update(&update) {
        return Err("skipped version was not found in the profile".to_owned());
    }
    profile.save(&path).map_err(|error| error.to_string())?;
    let _ = chipacabra_core::gist_sync::auto_sync(&path);
    {
        let mut cached = if is_system {
            state
                .system_updates
                .lock()
                .map_err(|_| "system update cache is poisoned".to_owned())?
        } else {
            state
                .updates
                .lock()
                .map_err(|_| "update cache is poisoned".to_owned())?
        };
        let mut skipped = if is_system {
            state
                .system_skipped
                .lock()
                .map_err(|_| "system skipped cache is poisoned".to_owned())?
        } else {
            state
                .skipped
                .lock()
                .map_err(|_| "skipped update cache is poisoned".to_owned())?
        };
        skipped
            .retain(|cached| !(update_key(cached) == key && cached.available == update.available));
        cached.retain(|cached| update_key(cached) != key);
        cached.push(update.clone());
    }
    crate::tray::set_count(&app, state.total_update_count());
    crate::check_cache::unskip_update(&state, &key);
    Ok(UpdateView::from(&update))
}
