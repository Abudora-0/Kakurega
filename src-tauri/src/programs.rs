//! Kakurega's own copies of Suwayomi and SyncYomi: download, update and first-time import.
//! An update is unpacked beside the running copy and swapped in on the next start.

use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

use serde_json::Value;
use sha2::{Digest, Sha256};

pub struct Program {
    pub name: &'static str,
    folder: &'static str,
    repo: &'static str,
    asset: &'static str,
    /// A file every complete copy has.
    marker: &'static str,
}

pub const SUWAYOMI: Program = Program {
    name: "Suwayomi",
    folder: "suwayomi",
    repo: "Suwayomi/Suwayomi-Server",
    asset: "-windows-x64.zip",
    marker: "bin/Suwayomi-Server.jar",
};

pub const SYNCYOMI: Program = Program {
    name: "SyncYomi",
    folder: "syncyomi",
    repo: "SyncYomi/SyncYomi",
    asset: "_windows_x86_64.zip",
    marker: "syncyomi.exe",
};

pub struct Release {
    pub version: String,
    pub url: String,
    pub sha256: Option<String>,
}

impl Program {
    pub fn dir(&self, root: &Path) -> PathBuf {
        root.join(self.folder)
    }

    fn pending(&self, root: &Path) -> PathBuf {
        root.join(format!("{}.next", self.folder))
    }

    pub fn installed(&self, root: &Path) -> bool {
        self.dir(root).join(self.marker).is_file()
    }

    pub fn has_pending(&self, root: &Path) -> bool {
        self.pending(root).join(self.marker).is_file()
    }

    /// Swaps in a waiting copy. Only call while the program is not running.
    pub fn promote(&self, root: &Path) -> Result<(), String> {
        if !self.has_pending(root) {
            return Ok(());
        }
        let current = self.dir(root);
        let old = root.join(format!("{}.old", self.folder));
        let _ = fs::remove_dir_all(&old);
        if current.exists() {
            fs::rename(&current, &old).map_err(text)?;
        }
        fs::rename(self.pending(root), &current).map_err(text)
    }

    /// First install. `progress` gets the percentage downloaded.
    pub fn install(&self, root: &Path, progress: impl FnMut(u64)) -> Result<(), String> {
        let release = latest_release(self.repo, self.asset, self.name)?;
        self.download(root, &release, progress)?;
        self.promote(root)
    }

    /// First install from a copy the user already has, which saves the download.
    pub fn import(&self, root: &Path, source: &Path) -> Result<(), String> {
        if !source.join(self.marker).is_file() {
            return Err("No copy to import.".into());
        }
        let staging = self.staging(root)?;
        for part in ["bin", "jre"] {
            copy_dir(&source.join(part), &staging.join(part))?;
        }
        fs::rename(staging, self.pending(root)).map_err(text)?;
        self.promote(root)
    }

    /// Downloads a newer release if there is one. `running` is the version the program reports,
    /// used for copies that were imported without one.
    pub fn update(&self, root: &Path, running: Option<String>) -> Result<bool, String> {
        let file = self.dir(root).join("version.txt");
        let current = fs::read_to_string(&file).ok().or(running);
        let release = latest_release(self.repo, self.asset, self.name)?;
        if current.as_deref() == Some(release.version.as_str()) {
            let _ = fs::write(&file, &release.version);
            return Ok(false);
        }
        let waiting = fs::read_to_string(self.pending(root).join("version.txt")).ok();
        if waiting.as_deref() != Some(release.version.as_str()) {
            self.download(root, &release, |_| {})?;
        }
        Ok(true)
    }

    fn staging(&self, root: &Path) -> Result<PathBuf, String> {
        let staging = root.join(format!("{}.tmp", self.folder));
        let _ = fs::remove_dir_all(&staging);
        let _ = fs::remove_dir_all(self.pending(root));
        fs::create_dir_all(&staging).map_err(text)?;
        Ok(staging)
    }

    fn download(
        &self,
        root: &Path,
        release: &Release,
        progress: impl FnMut(u64),
    ) -> Result<(), String> {
        let staging = self.staging(root)?;
        let archive = root.join(format!("{}.zip", self.folder));
        fetch(release, &archive, self.name, progress)?;

        unpack(&archive, &staging, self.marker)?;
        let _ = fs::remove_file(&archive);
        fs::write(staging.join("version.txt"), &release.version).map_err(text)?;
        fs::rename(staging, self.pending(root)).map_err(text)
    }
}

/// The newest release of a GitHub repository and its download ending in `asset`.
pub fn latest_release(repo: &str, asset: &str, name: &str) -> Result<Release, String> {
    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let release: Value = agent()
        .get(&url)
        .header("User-Agent", "Kakurega")
        .call()
        .and_then(|mut response| response.body_mut().read_json())
        .map_err(|e| format!("Could not ask GitHub about {name}: {e}"))?;

    let found = release["assets"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|a| a["name"].as_str().is_some_and(|n| n.ends_with(asset)));
    let version = release["tag_name"].as_str();
    let url = found.and_then(|a| a["browser_download_url"].as_str());
    let (Some(version), Some(url)) = (version, url) else {
        return Err(format!("No Windows download found for {name}."));
    };
    Ok(Release {
        version: version.into(),
        url: url.into(),
        sha256: found
            .and_then(|a| a["digest"].as_str()?.strip_prefix("sha256:"))
            .map(str::to_string),
    })
}

/// Downloads a release to `to` and checks it against the digest GitHub lists.
pub fn fetch(
    release: &Release,
    to: &Path,
    name: &str,
    mut progress: impl FnMut(u64),
) -> Result<(), String> {
    let response = agent()
        .get(&release.url)
        .header("User-Agent", "Kakurega")
        .call()
        .map_err(|e| format!("Could not download {name}: {e}"))?;
    let total: u64 = response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok()?.parse().ok())
        .unwrap_or(0);
    let mut reader = response.into_body().into_reader();
    let mut file = File::create(to).map_err(text)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 1 << 16];
    let mut done = 0;
    let mut shown = u64::MAX;
    loop {
        let count = reader.read(&mut buffer).map_err(text)?;
        if count == 0 {
            break;
        }
        file.write_all(&buffer[..count]).map_err(text)?;
        hasher.update(&buffer[..count]);
        done += count as u64;
        let percent = (done * 100).checked_div(total).unwrap_or(0);
        if percent != shown {
            shown = percent;
            progress(percent);
        }
    }
    drop(file);

    let digest: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if release.sha256.as_ref().is_some_and(|want| *want != digest) {
        let _ = fs::remove_file(to);
        return Err(format!("The {name} download was damaged."));
    }
    Ok(())
}

/// Extracts the folder inside the zip that holds `marker`, skipping the unused desktop shell.
fn unpack(archive: &Path, into: &Path, marker: &str) -> Result<(), String> {
    let mut zip = zip::ZipArchive::new(File::open(archive).map_err(text)?).map_err(text)?;
    let prefix = zip
        .file_names()
        .filter_map(Result::ok)
        .find_map(|name| name.strip_suffix(marker).map(str::to_string))
        .ok_or("The download does not look as expected.")?;

    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).map_err(text)?;
        // enclosed_name refuses paths that would leave the folder
        let Some(path) = entry.enclosed_name() else {
            continue;
        };
        let Ok(path) = path.strip_prefix(&prefix) else {
            continue;
        };
        if path.starts_with("electron") || entry.is_dir() {
            continue;
        }
        let target = into.join(path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(text)?;
        }
        let mut file = File::create(target).map_err(text)?;
        std::io::copy(&mut entry, &mut file).map_err(text)?;
    }
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(text)?;
    for entry in fs::read_dir(from).map_err(text)? {
        let entry = entry.map_err(text)?;
        let target = to.join(entry.file_name());
        if entry.file_type().map_err(text)?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target).map_err(text)?;
        }
    }
    Ok(())
}

// no overall timeout: the Suwayomi download is large
fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .build()
        .into()
}

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// A hand-made setup on this PC: a Suwayomi folder on some drive holding SyncYomi's data.
pub fn find_existing() -> Option<PathBuf> {
    ('C'..='Z')
        .map(|drive| PathBuf::from(format!(r"{drive}:\Suwayomi")))
        .find(|folder| folder.join(r"Syncyomi\syncyomi.db").is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    use zip::write::SimpleFileOptions;

    fn archive(dir: &Path, names: &[&str]) -> PathBuf {
        let path = dir.join("test.zip");
        let mut zip = zip::ZipWriter::new(File::create(&path).unwrap());
        for name in names {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(b"x").unwrap();
        }
        zip.finish().unwrap();
        path
    }

    #[test]
    fn unpacks_below_the_top_folder_and_promotes() {
        let root = std::env::temp_dir().join(format!("kakurega-unpack-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let zip = archive(
            &root,
            &[
                "Suwayomi-v9/bin/Suwayomi-Server.jar",
                "Suwayomi-v9/jre/bin/java.exe",
                "Suwayomi-v9/electron/big.exe",
                "elsewhere.txt",
            ],
        );

        unpack(&zip, &SUWAYOMI.pending(&root), SUWAYOMI.marker).unwrap();
        assert!(!SUWAYOMI.installed(&root));
        SUWAYOMI.promote(&root).unwrap();

        let dir = SUWAYOMI.dir(&root);
        assert!(SUWAYOMI.installed(&root));
        assert!(dir.join("jre/bin/java.exe").is_file());
        assert!(!dir.join("electron").exists());
        assert!(!dir.join("elsewhere.txt").exists());
        fs::remove_dir_all(root).unwrap();
    }
}
