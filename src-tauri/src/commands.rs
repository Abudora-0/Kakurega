//! What the window can ask the app to do.

use std::sync::atomic::Ordering;

use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::{
    api, both_ready, extensions, lock, now, phone, publish, reading, register_panic_key,
    set_window_theme,
    settings::{Preferences, Profile},
    snapshot, start_sync, sync, theme, Core, Status,
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhoneSetup {
    address: Option<String>,
    previous_address: Option<String>,
    open_to_network: bool,
}

#[tauri::command]
pub fn status(app: AppHandle) -> Status {
    snapshot(&app)
}

#[tauri::command]
pub fn sync_now(app: AppHandle) -> Result<(), String> {
    let core = app.state::<Core>();
    if !both_ready(&core) {
        return Err("Wait until both servers are running.".into());
    }
    if core.live.lock().unwrap().sync_key.is_empty() {
        return Err("Add this profile's sync key under Phone first.".into());
    }
    start_sync(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn resume(core: State<Core>) -> Result<Option<reading::Resume>, String> {
    reading::resume(core.running.port)
}

#[tauri::command]
pub fn preferences(core: State<Core>) -> Preferences {
    core.store.get().preferences
}

/// Returns true when the change only applies after a restart.
#[tauri::command(async)]
pub fn save_preferences(app: AppHandle, new: Preferences) -> Result<bool, String> {
    let core = app.state::<Core>();
    let old = core.store.get().preferences;
    if new.panic_key != old.panic_key {
        if let Err(message) = register_panic_key(&app, &new.panic_key) {
            let _ = register_panic_key(&app, &old.panic_key);
            return Err(message);
        }
    }
    core.store.update(|s| s.preferences = new.clone())?;
    if new.appearance != old.appearance {
        set_window_theme(&app, &new.appearance);
        publish(&app);
        // fails quietly while Suwayomi is starting, it is applied again then
        let _ = theme::apply(core.running.port, &new.appearance, true);
    }

    let running = &core.running;
    Ok(running.sync_dir != new.sync_dir
        || running.port != new.port
        || running.share_on_network != new.share_on_network)
}

/// Sets, changes or (with no new PIN) removes the lock.
#[tauri::command]
pub fn set_pin(app: AppHandle, current: String, new: Option<String>) -> Result<(), String> {
    let core = app.state::<Core>();
    if let Some(hash) = core.store.get().pin_hash {
        if !lock::matches(&current, &hash) {
            return Err("The current PIN is wrong.".into());
        }
    }
    let hash = new.map(|pin| lock::hash(&pin)).transpose()?;
    core.store.update(|s| s.pin_hash = hash)?;
    publish(&app);
    Ok(())
}

#[tauri::command]
pub fn unlock(app: AppHandle, pin: String) -> bool {
    let core = app.state::<Core>();
    let right = core
        .store
        .get()
        .pin_hash
        .is_none_or(|hash| lock::matches(&pin, &hash));
    if right {
        core.locked.store(false, Ordering::SeqCst);
        publish(&app);
    }
    right
}

#[tauri::command]
pub fn lock_now(app: AppHandle) {
    crate::lock_if_pin(&app);
}

#[tauri::command]
pub fn phone_setup(core: State<Core>) -> Result<PhoneSetup, String> {
    let listener = phone::sync_listener(&core.sync_dir);
    let address = phone::lan_ip().map(|ip| format!("http://{ip}:{}", listener.port));
    let previous = core.store.get().phone_address;
    Ok(PhoneSetup {
        previous_address: previous.filter(|old| Some(old) != address.as_ref()),
        address,
        open_to_network: listener.open_to_network,
    })
}

/// Called once the user has put the shown address into the phone.
#[tauri::command]
pub fn remember_address(core: State<Core>, address: String) -> Result<(), String> {
    core.store.update(|s| s.phone_address = Some(address))
}

#[tauri::command(async)]
pub fn set_sync_key(app: AppHandle, key: String) -> Result<(), String> {
    let core = app.state::<Core>();
    let port = phone::sync_listener(&core.sync_dir).port;
    let key = key.trim().to_string();
    sync::set_key(core.running.port, port, &key)?;
    {
        let mut live = core.live.lock().unwrap();
        live.phone_sync = sync::last_phone_sync(&core.sync_dir, &key);
        live.sync_key = key;
    }
    start_sync(&app);
    publish(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn add_profile(app: AppHandle, name: String, phone_app: String) -> Result<(), String> {
    let core = app.state::<Core>();
    let name = required(&name)?;
    let id = format!("p{}", now().as_millis());
    let data_dir = core.home.join("libraries").join(&id).display().to_string();

    // the new library starts with the same extension stores
    let new_stores = api::graphql(
        core.running.port,
        "{ extensionStores { nodes { indexUrl } } }",
    )
    .ok()
    .and_then(|data| data["extensionStores"]["nodes"].as_array().cloned())
    .into_iter()
    .flatten()
    .filter_map(|store| store["indexUrl"].as_str().map(str::to_string))
    .collect();

    core.store.update(|s| {
        s.profiles.push(Profile {
            id,
            name,
            phone_app,
            data_dir,
            new_stores,
            ..Profile::default()
        })
    })?;
    publish(&app);
    Ok(())
}

#[tauri::command]
pub fn edit_profile(
    app: AppHandle,
    id: String,
    name: String,
    phone_app: String,
) -> Result<(), String> {
    let core = app.state::<Core>();
    let name = required(&name)?;
    core.store.update(|s| {
        if let Some(profile) = s.profiles.iter_mut().find(|p| p.id == id) {
            profile.name = name;
            profile.phone_app = phone_app;
        }
    })?;
    publish(&app);
    Ok(())
}

/// Takes the profile off the list. Its library folder stays on disk.
#[tauri::command]
pub fn remove_profile(app: AppHandle, id: String) -> Result<(), String> {
    let core = app.state::<Core>();
    let settings = core.store.get();
    if id == settings.active {
        return Err("Switch to another profile first.".into());
    }
    core.store.update(|s| s.profiles.retain(|p| p.id != id))?;
    publish(&app);
    Ok(())
}

#[tauri::command]
pub fn switch_profile(core: State<Core>, id: String) -> Result<(), String> {
    let settings = core.store.get();
    if settings.active == id || !settings.profiles.iter().any(|p| p.id == id) {
        return Ok(());
    }
    if core.live.lock().unwrap().setup.is_some() {
        return Err("Wait until setup has finished.".into());
    }
    *core.switch.lock().unwrap() = Some(id);
    Ok(())
}

#[tauri::command(async)]
pub fn extension_report(core: State<Core>) -> Result<extensions::Report, String> {
    extensions::report(core.running.port)
}

#[tauri::command(async)]
pub fn update_extensions(core: State<Core>, packages: Vec<String>) -> Result<(), String> {
    extensions::update(core.running.port, &packages)
}

#[tauri::command(async)]
pub fn reinstall_extension(core: State<Core>, package: String) -> Result<(), String> {
    extensions::reinstall(core.running.port, &package)
}

#[tauri::command(async)]
pub fn check_source(core: State<Core>, source: String) -> Result<(), String> {
    extensions::check_source(core.running.port, &source)
}

fn required(name: &str) -> Result<String, String> {
    match name.trim() {
        "" => Err("Give the profile a name.".into()),
        name => Ok(name.into()),
    }
}
