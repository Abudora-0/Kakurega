//! Kakurega's own updates, from its GitHub releases.

use std::{
    path::{Path, PathBuf},
    process::Command,
};

use crate::programs::{self, Release};

const REPOSITORY: &str = "Abudora-0/Kakurega";
const INSTALLER: &str = "Kakurega-setup.exe";

/// The latest release, if it is newer than this build.
pub fn newer() -> Result<Option<Release>, String> {
    let release = programs::latest_release(REPOSITORY, INSTALLER, "Kakurega")?;
    Ok(is_newer(&release.version, env!("CARGO_PKG_VERSION")).then_some(release))
}

pub fn download(release: &Release, progress: impl FnMut(u64)) -> Result<PathBuf, String> {
    // we are about to run this file, so an unchecked one will not do
    if release.sha256.is_none() {
        return Err("GitHub lists no checksum for this release.".into());
    }
    let installer = std::env::temp_dir().join(INSTALLER);
    programs::fetch(release, &installer, "Kakurega", progress)?;
    Ok(installer)
}

/// Runs the installer, which shows its progress and reopens Kakurega when done.
pub fn install(installer: &Path) -> Result<(), String> {
    Command::new(installer)
        .args(["/P", "/R", "/UPDATE"])
        .spawn()
        .map(drop)
        .map_err(|e| format!("Could not start the installer: {e}"))
}

// tags look like "v1.2.3"
fn is_newer(tag: &str, current: &str) -> bool {
    let parts = |version: &str| -> Vec<u64> {
        version
            .trim_start_matches('v')
            .split('.')
            .map_while(|part| part.parse().ok())
            .collect()
    };
    parts(tag) > parts(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_as_numbers() {
        assert!(is_newer("v0.10.0", "0.9.3"));
        assert!(is_newer("v1.0.0", "0.3.0"));
        assert!(!is_newer("v0.3.0", "0.3.0"));
        assert!(!is_newer("v0.2.0", "0.3.0"));
        assert!(!is_newer("nightly", "0.3.0"));
    }

    /// Needs the network: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn downloads_the_latest_installer() {
        let release = programs::latest_release(REPOSITORY, INSTALLER, "Kakurega").unwrap();
        let installer = download(&release, |_| {}).unwrap();
        assert!(installer.metadata().unwrap().len() > 1_000_000);
        std::fs::remove_file(installer).unwrap();
    }
}
