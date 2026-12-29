//! What the window can ask the app to do.

use std::{fs, path::PathBuf, sync::atomic::Ordering};

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::{
    api, backup, both_ready, disguise, extensions, library, lock, now, phone, publish, reading,
    register_panic_key, set_window_theme,
    settings::{Import, Preferences, Profile},
    snapshot, start_sync, stats, sync, theme, update, Core, Request, Status,
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhoneSetup {
    address: Option<String>,
    previous_address: Option<String>,
    open_to_network: bool,
    /// Works from anywhere, for a phone that also runs Tailscale.
    away_address: Option<String>,
    has_tailscale: bool,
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
    if new.disguise != old.disguise {
        disguise::apply(&app, new.disguise, &mut core.icons.lock().unwrap());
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
        .lock_pin()
        .is_none_or(|hash| lock::matches(&pin, hash));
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
        away_address: phone::tailscale_installed()
            .then(phone::tailscale_ip)
            .flatten()
            .map(|ip| format!("http://{ip}:{}", listener.port)),
        has_tailscale: phone::tailscale_installed(),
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
    let new_stores = extension_stores(core.running.port);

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
#[tauri::command(async)]
pub fn remove_profile(app: AppHandle, id: String, pin: String) -> Result<(), String> {
    let core = app.state::<Core>();
    if id == core.store.get().active {
        return Err("Switch to another profile first.".into());
    }
    allowed(&core, &id, &pin)?;
    core.store.update(|s| s.profiles.retain(|p| p.id != id))?;
    publish(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn switch_profile(app: AppHandle, id: String, pin: String) -> Result<(), String> {
    let core = app.state::<Core>();
    if core.store.get().active == id {
        return Ok(());
    }
    allowed(&core, &id, &pin)?;
    if core.live.lock().unwrap().setup.is_some() {
        return Err("Wait until setup has finished.".into());
    }
    *core.request.lock().unwrap() = Some(Request::Switch(id));
    Ok(())
}

/// Sets, changes or (with no new PIN) removes one profile's own PIN.
#[tauri::command(async)]
pub fn set_profile_pin(
    app: AppHandle,
    id: String,
    current: String,
    new: Option<String>,
) -> Result<(), String> {
    let core = app.state::<Core>();
    allowed(&core, &id, &current)?;
    let hash = new.map(|pin| lock::hash(&pin)).transpose()?;
    core.store.update(|s| {
        if let Some(profile) = s.profiles.iter_mut().find(|p| p.id == id) {
            profile.pin_hash = hash;
        }
    })?;
    publish(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn set_profile_hidden(
    app: AppHandle,
    id: String,
    hidden: bool,
    pin: String,
) -> Result<(), String> {
    let core = app.state::<Core>();
    if hidden && id == core.store.get().active {
        return Err("Switch to another profile before hiding this one.".into());
    }
    allowed(&core, &id, &pin)?;
    core.store.update(|s| {
        if let Some(profile) = s.profiles.iter_mut().find(|p| p.id == id) {
            profile.hidden = hidden;
        }
    })?;
    publish(&app);
    Ok(())
}

/// Lists hidden profiles until the next lock. Asks for the app PIN if there is one.
#[tauri::command(async)]
pub fn reveal_hidden(app: AppHandle, pin: String) -> bool {
    let core = app.state::<Core>();
    let right = core
        .store
        .get()
        .pin_hash
        .is_none_or(|hash| lock::matches(&pin, &hash));
    if right {
        core.revealed.store(true, Ordering::SeqCst);
        publish(&app);
    }
    right
}

#[tauri::command(async)]
pub fn series_list(core: State<Core>) -> Result<Vec<library::Series>, String> {
    library::series(core.running.port)
}

/// Queues series for another profile and takes them out of this one.
#[tauri::command(async)]
pub fn move_series(app: AppHandle, ids: Vec<i64>, to: String) -> Result<(), String> {
    let core = app.state::<Core>();
    let settings = core.store.get();
    if to == settings.active {
        return Err("Pick another profile.".into());
    }
    if ids.is_empty() {
        return Err("Pick at least one series.".into());
    }
    let target = settings.profiles.iter().find(|p| p.id == to);
    let target = backup::library_dir(&target.ok_or("Pick another profile.")?.data_dir);
    let port = core.running.port;
    let export = library::export(port, &ids)?;
    library::copy_folders(
        &backup::library_dir(&settings.profile().data_dir),
        &target,
        &export.folders,
    )?;
    let file = import_file(&core)?;
    fs::write(&file, export.backup).map_err(|e| format!("Could not save the series: {e}"))?;

    let stores = extension_stores(port);
    core.store.update(|s| {
        if let Some(profile) = s.profiles.iter_mut().find(|p| p.id == to) {
            profile.new_stores.extend(stores);
            profile.imports.push(Import {
                file: file.display().to_string(),
                extensions: export.extensions,
            });
        }
    })?;
    // only once they are safely queued
    library::remove(port, &ids)?;
    core.live.lock().unwrap().revision += 1;
    publish(&app);
    Ok(())
}

/// Adds a phone app's backup to a profile, now or when it next opens. False if cancelled.
#[tauri::command(async)]
pub fn import_backup(app: AppHandle, id: String) -> Result<bool, String> {
    let core = app.state::<Core>();
    let Some(chosen) = pick(&app, false, "phone-backup.tachibk", &["tachibk", "gz"]) else {
        return Ok(false);
    };
    let file = import_file(&core)?;
    fs::copy(chosen, &file).map_err(|e| format!("Could not read the backup: {e}"))?;
    core.store.update(|s| {
        if let Some(profile) = s.profiles.iter_mut().find(|p| p.id == id) {
            profile.imports.push(Import {
                file: file.display().to_string(),
                extensions: Vec::new(),
            });
        }
    })?;
    Ok(true)
}

/// False if cancelled. The reader restarts while the files are copied.
#[tauri::command(async)]
pub fn make_backup(app: AppHandle, chapters: bool) -> bool {
    let Some(to) = pick(&app, true, "kakurega-backup.zip", &["zip"]) else {
        return false;
    };
    let core = app.state::<Core>();
    *core.request.lock().unwrap() = Some(Request::Backup { to, chapters });
    true
}

/// False if cancelled. On success Kakurega restarts with what was in the backup.
#[tauri::command(async)]
pub fn restore_backup(app: AppHandle) -> Result<bool, String> {
    let Some(from) = pick(&app, false, "kakurega-backup.zip", &["zip"]) else {
        return Ok(false);
    };
    let core = app.state::<Core>();
    let into = core
        .home
        .join("restored")
        .join(now().as_millis().to_string());
    let restored = backup::restore(&from, &into)?;
    core.store.update(|s| *s = restored)?;
    // free the ports before the new copy starts
    core.closing.store(true, Ordering::SeqCst);
    core.servers.lock().unwrap().stop();
    app.restart()
}

#[tauri::command(async)]
pub fn reading_stats(core: State<Core>) -> Result<stats::Stats, String> {
    stats::report(core.running.port, now().as_secs())
}

#[tauri::command(async)]
pub fn install_update(app: AppHandle) -> Result<(), String> {
    let core = app.state::<Core>();
    let release = update::newer()?.ok_or("Kakurega is already up to date.")?;
    let installer = update::download(&release, |_| {})?;
    *core.request.lock().unwrap() = Some(Request::Update(installer));
    Ok(())
}

fn allowed(core: &Core, id: &str, pin: &str) -> Result<(), String> {
    let settings = core.store.get();
    let profile = settings
        .profiles
        .iter()
        .find(|p| p.id == id)
        .ok_or("That profile is gone.")?;
    match &profile.pin_hash {
        Some(hash) if !lock::matches(pin, hash) => {
            Err(format!("That is not the PIN for {}.", profile.name))
        }
        _ => Ok(()),
    }
}

fn extension_stores(port: u16) -> Vec<String> {
    api::graphql(port, "{ extensionStores { nodes { indexUrl } } }")
        .ok()
        .and_then(|data| data["extensionStores"]["nodes"].as_array().cloned())
        .into_iter()
        .flatten()
        .filter_map(|store| store["indexUrl"].as_str().map(str::to_string))
        .collect()
}

fn import_file(core: &Core) -> Result<PathBuf, String> {
    let folder = core.home.join("imports");
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    Ok(folder.join(format!("{}.tachibk", now().as_millis())))
}

/// Asks where to save, or what to open. `None` if cancelled.
fn pick(app: &AppHandle, save: bool, name: &str, kinds: &[&str]) -> Option<PathBuf> {
    // tests cannot click a native dialog, so they use a file in their own folder
    if std::env::var_os("KAKUREGA_HOME").is_some() {
        return Some(app.state::<Core>().home.join(name));
    }
    let dialog = app.dialog().file().add_filter("Backup", kinds);
    let chosen = if save {
        dialog.set_file_name(name).blocking_save_file()
    } else {
        dialog.blocking_pick_file()
    };
    chosen?.into_path().ok()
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
