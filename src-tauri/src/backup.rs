//! One zip with the settings, SyncYomi's data and every profile's library.

use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};

use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};

use crate::settings::Settings;

const MANIFEST: &str = "kakurega.json";
/// What makes up a Suwayomi library, without anything it can fetch again.
const LIBRARY: [&str; 4] = ["database.mv.db", "server.conf", "settings", "extensions"];
/// Chapters on disk, which can be many gigabytes.
const CHAPTERS: [&str; 2] = ["downloads", "local"];
const SYNC: [&str; 4] = [
    "config.toml",
    "syncyomi.db",
    "syncyomi.db-wal",
    "syncyomi.db-shm",
];

/// Where a profile with no folder of its own keeps its library.
pub fn default_library() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(|dir| PathBuf::from(dir).join("Tachidesk"))
        .unwrap_or_default()
}

pub fn library_dir(data_dir: &str) -> PathBuf {
    match data_dir {
        "" => default_library(),
        folder => folder.into(),
    }
}

/// Only call while both servers are stopped.
pub fn create(
    to: &Path,
    settings: &Settings,
    sync_dir: &Path,
    with_chapters: bool,
) -> Result<(), String> {
    // written aside first, so a half-made backup never looks like a good one
    let partial = to.with_extension("partial");
    let mut zip = ZipWriter::new(File::create(&partial).map_err(text)?);
    zip.start_file(MANIFEST, options()).map_err(text)?;
    serde_json::to_writer_pretty(&mut zip, settings).map_err(text)?;

    for name in SYNC {
        add(&mut zip, &sync_dir.join(name), &format!("sync/{name}"))?;
    }
    for (number, profile) in settings.profiles.iter().enumerate() {
        let library = library_dir(&profile.data_dir);
        let chapters = if with_chapters { &CHAPTERS[..] } else { &[] };
        for name in LIBRARY.iter().chain(chapters) {
            add(
                &mut zip,
                &library.join(name),
                &format!("profiles/{number}/{name}"),
            )?;
        }
    }
    zip.finish().map_err(text)?;
    fs::rename(partial, to).map_err(text)
}

fn add(zip: &mut ZipWriter<File>, path: &Path, name: &str) -> Result<(), String> {
    if path.is_dir() {
        for entry in fs::read_dir(path).map_err(text)? {
            let entry = entry.map_err(text)?;
            let child = format!("{name}/{}", entry.file_name().to_string_lossy());
            add(zip, &entry.path(), &child)?;
        }
    } else if path.is_file() {
        zip.start_file(name, options()).map_err(text)?;
        io::copy(&mut File::open(path).map_err(text)?, zip).map_err(text)?;
    }
    Ok(())
}

fn options() -> SimpleFileOptions {
    SimpleFileOptions::default().large_file(true)
}

/// Unpacks into new folders below `into` and returns settings that point there.
/// Nothing that already exists is written to.
pub fn restore(from: &Path, into: &Path) -> Result<Settings, String> {
    let wrong = "That file is not a Kakurega backup.";
    let mut zip = ZipArchive::new(File::open(from).map_err(text)?).map_err(|_| wrong)?;
    let manifest = zip.by_name(MANIFEST).map_err(|_| wrong)?;
    let mut settings: Settings = serde_json::from_reader(manifest).map_err(|_| wrong)?;
    if into.exists() {
        return Err("The restore folder already exists.".into());
    }

    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).map_err(text)?;
        // enclosed_name refuses paths that would leave the folder
        let Some(path) = entry.enclosed_name() else {
            continue;
        };
        if path == Path::new(MANIFEST) || entry.is_dir() {
            continue;
        }
        let target = into.join(path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(text)?;
        }
        io::copy(&mut entry, &mut File::create(target).map_err(text)?).map_err(text)?;
    }

    let sync = into.join("sync");
    fs::create_dir_all(&sync).map_err(text)?;
    settings.preferences.sync_dir = sync.display().to_string();
    for (number, profile) in settings.profiles.iter_mut().enumerate() {
        let library = into.join("profiles").join(number.to_string());
        fs::create_dir_all(&library).map_err(text)?;
        profile.data_dir = library.display().to_string();
        // those files stayed on the old PC
        profile.imports.clear();
    }
    Ok(settings)
}

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Profile;

    #[test]
    fn restores_into_new_folders() {
        let root = std::env::temp_dir().join(format!("kakurega-backup-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let library = root.join("library");
        let sync = root.join("sync");
        fs::create_dir_all(library.join("extensions/icon")).unwrap();
        fs::create_dir_all(library.join("downloads")).unwrap();
        fs::create_dir_all(&sync).unwrap();
        fs::write(library.join("database.mv.db"), "library").unwrap();
        fs::write(library.join("extensions/icon/a.png"), "icon").unwrap();
        fs::write(library.join("downloads/page.jpg"), "page").unwrap();
        fs::write(sync.join("syncyomi.db"), "keys").unwrap();
        let settings = Settings {
            profiles: vec![Profile {
                name: "Main".into(),
                data_dir: library.display().to_string(),
                ..Profile::default()
            }],
            ..Settings::default()
        };

        let zip = root.join("backup.zip");
        create(&zip, &settings, &sync, false).unwrap();
        let restored = restore(&zip, &root.join("restored")).unwrap();

        let profile = &restored.profiles[0];
        let new = Path::new(&profile.data_dir);
        assert_ne!(new, library);
        assert_eq!(
            fs::read_to_string(new.join("database.mv.db")).unwrap(),
            "library"
        );
        assert!(new.join("extensions/icon/a.png").is_file());
        assert!(!new.join("downloads").exists());
        let new_sync = Path::new(&restored.preferences.sync_dir);
        assert!(new_sync.join("syncyomi.db").is_file());
        assert!(restore(&zip, &root.join("restored")).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
