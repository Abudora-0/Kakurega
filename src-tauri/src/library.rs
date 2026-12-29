//! Brings series into a library, from a phone backup or from another profile.

use std::{
    collections::HashSet,
    fs,
    io::{self, Read, Write},
    path::Path,
    thread,
    time::{Duration, Instant},
};

use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use serde::Serialize;
use serde_json::{json, Value};

use crate::{api, settings::Import};

pub struct Imported {
    pub series: usize,
    /// Sources in the backup that have no extension installed here.
    pub missing: usize,
}

#[derive(Serialize)]
pub struct Series {
    pub id: i64,
    pub title: String,
}

pub fn series(port: u16) -> Result<Vec<Series>, String> {
    let data = api::graphql(
        port,
        "{ mangas(condition: { inLibrary: true }, orderBy: TITLE) { nodes { id title } } }",
    )?;
    Ok(nodes(&data["mangas"])
        .map(|manga| Series {
            id: manga["id"].as_i64().unwrap_or_default(),
            title: manga["title"].as_str().unwrap_or_default().into(),
        })
        .collect())
}

/// Hands a queued backup to Suwayomi and waits until it has been taken in.
pub fn import(port: u16, import: &Import) -> Result<Imported, String> {
    let backup = fs::read(&import.file).map_err(|e| format!("Could not read the backup: {e}"))?;
    if !import.extensions.is_empty() {
        install(port, &import.extensions);
    }
    let checked = api::upload(
        port,
        "query($backup: Upload!) { validateBackup(input: { backup: $backup }) { missingSources { name } } }",
        &backup,
    )?;
    let started = api::upload(
        port,
        "mutation($backup: Upload!) { restoreBackup(input: { backup: $backup }) { id } }",
        &backup,
    )?;
    let id = started["restoreBackup"]["id"]
        .as_str()
        .ok_or("Suwayomi did not start the import.")?;

    let deadline = Instant::now() + Duration::from_secs(30 * 60);
    while Instant::now() < deadline {
        thread::sleep(Duration::from_secs(1));
        let data = api::mutate(
            port,
            "query($id: String!) { restoreStatus(id: $id) { state } }",
            json!({ "id": id }),
        )?;
        match data["restoreStatus"]["state"].as_str() {
            Some("SUCCESS") | None => {
                return Ok(Imported {
                    series: count(&backup),
                    missing: checked["validateBackup"]["missingSources"]
                        .as_array()
                        .map_or(0, Vec::len),
                })
            }
            Some("FAILURE") => return Err("Suwayomi could not read that backup.".into()),
            _ => {}
        }
    }
    Err("The import is taking too long.".into())
}

// a source that will not install still leaves its series listed, so carry on
fn install(port: u16, extensions: &[String]) {
    let fetch = "mutation { fetchExtensions(input: {}) { clientMutationId } }";
    if let Err(message) = api::slow(port, fetch, Value::Null) {
        eprintln!("Extension list not refreshed: {message}");
    }
    for package in extensions {
        let done = api::slow(
            port,
            "mutation($id: String!) { updateExtension(input: { id: $id, patch: { install: true } }) { clientMutationId } }",
            json!({ "id": package }),
        );
        if let Err(message) = done {
            eprintln!("{package} not installed: {message}");
        }
    }
}

/// The source for folders the user put on disk themselves.
const LOCAL: i64 = 0;

pub struct Export {
    pub backup: Vec<u8>,
    /// Extensions the series need.
    pub extensions: Vec<String>,
    /// Folders of local series, which a backup does not carry.
    pub folders: Vec<String>,
}

/// A backup holding only these series.
pub fn export(port: u16, ids: &[i64]) -> Result<Export, String> {
    let data = api::mutate(
        port,
        "query($ids: [Int!]!) { mangas(filter: { id: { in: $ids } }) {
            nodes { url sourceId source { extension { pkgName } } } } }",
        json!({ "ids": ids }),
    )?;
    let mut keep = HashSet::new();
    let mut extensions: Vec<String> = Vec::new();
    let mut folders = Vec::new();
    for manga in nodes(&data["mangas"]) {
        let source = manga["sourceId"].as_str().and_then(|id| id.parse().ok());
        let (Some(source), Some(url)) = (source, manga["url"].as_str()) else {
            continue;
        };
        keep.insert((source, url.to_string()));
        if source == LOCAL {
            folders.push(url.to_string());
        } else if let Some(package) = manga["source"]["extension"]["pkgName"].as_str() {
            if !extensions.iter().any(|known| known == package) {
                extensions.push(package.into());
            }
        }
    }

    // server settings hold the sync key, which must not travel to the other profile
    let made = api::slow(
        port,
        "mutation { createBackup(input: { flags: { includeServerSettings: false } }) { url } }",
        Value::Null,
    )?;
    let path = made["createBackup"]["url"]
        .as_str()
        .ok_or("Suwayomi did not make a backup.")?;
    let mut plain = Vec::new();
    GzDecoder::new(&api::download(port, path)?[..])
        .read_to_end(&mut plain)
        .map_err(|e| e.to_string())?;

    let mut packed = GzEncoder::new(Vec::new(), Compression::default());
    packed
        .write_all(&only(&plain, &keep).ok_or("The backup does not look as expected.")?)
        .map_err(|e| e.to_string())?;
    Ok(Export {
        backup: packed.finish().map_err(|e| e.to_string())?,
        extensions,
        folders,
    })
}

/// Copies local series into another library. The originals stay where they are.
pub fn copy_folders(from: &Path, to: &Path, folders: &[String]) -> Result<(), String> {
    for name in folders {
        let source = from.join("local").join(name);
        // a single plain folder name, nothing that walks elsewhere
        if Path::new(name).file_name() != Some(name.as_ref()) || !source.is_dir() {
            return Err(format!("Could not find the files of {name}."));
        }
        copy(&source, &to.join("local").join(name))
            .map_err(|e| format!("Could not copy {name}: {e}"))?;
    }
    Ok(())
}

fn copy(from: &Path, to: &Path) -> io::Result<()> {
    if from.is_dir() {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            copy(&entry.path(), &to.join(entry.file_name()))?;
        }
    } else {
        fs::copy(from, to)?;
    }
    Ok(())
}

/// Takes series out of the library. Suwayomi keeps their chapters and history.
pub fn remove(port: u16, ids: &[i64]) -> Result<(), String> {
    api::mutate(
        port,
        "mutation($ids: [Int!]!) { updateMangas(input: { ids: $ids, patch: { inLibrary: false } }) { clientMutationId } }",
        json!({ "ids": ids }),
    )
    .map(drop)
}

fn nodes(list: &Value) -> impl Iterator<Item = &Value> {
    list["nodes"].as_array().into_iter().flatten()
}

/// How many series a backup file holds.
fn count(backup: &[u8]) -> usize {
    let mut plain = Vec::new();
    if GzDecoder::new(backup).read_to_end(&mut plain).is_err() {
        return 0;
    }
    Fields(&plain)
        .filter(|field| matches!(field, Some((SERIES, _, _))))
        .count()
}

// Field numbers of the Tachiyomi backup format, which is protobuf.
const SERIES: u64 = 1;
const CATEGORIES: u64 = 2;
const SOURCES: u64 = 101;

/// Keeps the series in `keep`, by source id and address, with their categories and source names.
fn only(backup: &[u8], keep: &HashSet<(i64, String)>) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    for field in Fields(backup) {
        let (number, value, whole) = field?;
        let wanted = match number {
            SERIES => {
                let (mut source, mut url) = (0, &[][..]);
                for inner in Fields(value) {
                    match inner? {
                        (1, value, _) => source = varint(&mut { value })? as i64,
                        (2, value, _) => url = value,
                        _ => {}
                    }
                }
                keep.contains(&(source, String::from_utf8_lossy(url).into_owned()))
            }
            // every library has its own Default, restoring it would add a second
            CATEGORIES => !Fields(value).any(|f| matches!(f, Some((1, b"Default", _)))),
            SOURCES => true,
            _ => false,
        };
        if wanted {
            out.extend_from_slice(whole);
        }
    }
    Some(out)
}

/// The fields of a protobuf message: number, value and the bytes of the whole field.
struct Fields<'a>(&'a [u8]);

impl<'a> Iterator for Fields<'a> {
    type Item = Option<(u64, &'a [u8], &'a [u8])>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.0.is_empty() {
            return None;
        }
        let field = split(self.0);
        self.0 = field.map_or(&[][..], |(_, _, whole)| &self.0[whole.len()..]);
        Some(field)
    }
}

fn split(data: &[u8]) -> Option<(u64, &[u8], &[u8])> {
    let mut rest = data;
    let key = varint(&mut rest)?;
    let length = match key & 7 {
        0 => {
            let mut after = rest;
            varint(&mut after)?;
            rest.len() - after.len()
        }
        1 => 8,
        2 => usize::try_from(varint(&mut rest)?).ok()?,
        5 => 4,
        _ => return None,
    };
    let value = rest.get(..length)?;
    let used = data.len() - rest.len() + length;
    Some((key >> 3, value, &data[..used]))
}

fn varint(data: &mut &[u8]) -> Option<u64> {
    let mut value = 0;
    for shift in (0..64).step_by(7) {
        let (&byte, rest) = data.split_first()?;
        *data = rest;
        value |= u64::from(byte & 0x7f) << shift;
        if byte < 0x80 {
            return Some(value);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(mut value: u64) -> Vec<u8> {
        let mut bytes = Vec::new();
        while value >= 0x80 {
            bytes.push(value as u8 | 0x80);
            value >>= 7;
        }
        bytes.push(value as u8);
        bytes
    }

    fn message(field: u64, value: &[u8]) -> Vec<u8> {
        [
            &number(field << 3 | 2)[..],
            &number(value.len() as u64),
            value,
        ]
        .concat()
    }

    fn manga(source: i64, url: &str) -> Vec<u8> {
        let inner = [
            number(1 << 3),
            number(source as u64),
            message(2, url.as_bytes()),
        ];
        message(SERIES, &inner.concat())
    }

    #[test]
    fn keeps_only_the_chosen_series() {
        // source ids can use the whole 64 bits, sign included
        let wanted = manga(-5, "/berserk");
        let categories = message(CATEGORIES, &message(1, b"Reading"));
        let built_in = message(CATEGORIES, &message(1, b"Default"));
        let meta = message(9000, b"theme");
        let backup = [
            wanted.clone(),
            manga(7, "/berserk"),
            manga(-5, "/other"),
            categories.clone(),
            built_in,
            meta,
        ]
        .concat();
        let keep = HashSet::from([(-5, "/berserk".to_string())]);

        let mut packed = GzEncoder::new(Vec::new(), Compression::default());
        packed.write_all(&backup).unwrap();
        assert_eq!(count(&packed.finish().unwrap()), 3);

        assert_eq!(only(&backup, &keep).unwrap(), [wanted, categories].concat());
        assert_eq!(only(&backup[..backup.len() - 1], &keep), None);
    }
}
