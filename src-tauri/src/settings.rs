use std::{fs, path::PathBuf, sync::Mutex};

use serde::{Deserialize, Serialize};

/// What the user can edit in the settings panel.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Preferences {
    /// Folder with SyncYomi's config and database. Empty means Kakurega's own.
    pub sync_dir: String,
    pub port: u16,
    pub share_on_network: bool,
    pub panic_key: String,
    pub notify_new_chapters: bool,
    pub show_titles: bool,
    /// "paper" (day) or "ink" (night).
    pub appearance: String,
    pub auto_update: bool,
    pub update_extensions: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            sync_dir: String::new(),
            port: 4567,
            share_on_network: false,
            panic_key: "Alt+KeyQ".into(),
            notify_new_chapters: true,
            show_titles: false,
            appearance: "paper".into(),
            auto_update: true,
            update_extensions: true,
        }
    }
}

/// One library with its own sync key.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Profile {
    pub id: String,
    pub name: String,
    /// The reader app on the phone that syncs with this library.
    pub phone_app: String,
    /// Suwayomi's library folder. Empty means Suwayomi's own default.
    pub data_dir: String,
    /// Extension stores to add on the first start of a new profile.
    pub new_stores: Vec<String>,
    /// Set once Washi was made Suwayomi's theme, so a later choice there is kept.
    pub theme_chosen: bool,
    pub seen_chapter: Option<i64>,
    pub library_checked_at: u64,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub preferences: Preferences,
    pub pin_hash: Option<String>,
    pub phone_address: Option<String>,
    /// Never empty after loading.
    pub profiles: Vec<Profile>,
    pub active: String,
}

impl Settings {
    fn active_index(&self) -> usize {
        self.profiles
            .iter()
            .position(|p| p.id == self.active)
            .unwrap_or(0)
    }

    pub fn profile(&self) -> &Profile {
        &self.profiles[self.active_index()]
    }

    pub fn profile_mut(&mut self) -> &mut Profile {
        let index = self.active_index();
        &mut self.profiles[index]
    }

    fn ensure_profile(&mut self) {
        if self.profiles.is_empty() {
            self.profiles.push(Profile {
                id: "main".into(),
                name: "Main".into(),
                phone_app: "Komikku".into(),
                ..Profile::default()
            });
        }
        self.active = self.profile().id.clone();
    }
}

pub struct Store {
    path: PathBuf,
    settings: Mutex<Settings>,
}

impl Store {
    pub fn load(dir: PathBuf) -> Self {
        let path = dir.join("settings.json");
        let mut settings: Settings = fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        settings.ensure_profile();
        Self {
            path,
            settings: Mutex::new(settings),
        }
    }

    pub fn is_new(&self) -> bool {
        !self.path.exists()
    }

    pub fn get(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    pub fn update(&self, change: impl FnOnce(&mut Settings)) -> Result<(), String> {
        let mut settings = self.settings.lock().unwrap();
        change(&mut settings);
        let text = serde_json::to_string_pretty(&*settings).map_err(|e| e.to_string())?;
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        fs::write(&self.path, text).map_err(|e| format!("Could not save settings: {e}"))
    }
}
