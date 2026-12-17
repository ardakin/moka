// SPDX-License-Identifier: GPL-3.0-or-later
// Bring story saves over from another install (VODKA, LMB, another Moka), as VODKA's Saves page
// does (skuza-oss/vodka, launcher/src-tauri/src/save_import.rs): a preview first (how many story
// slots, how recent, which of ours they replace), then an import that backs up the current saves,
// keeps our story slots the source does not have, and swaps the result in with two renames.
// The layout is the same everywhere: saves\<profile>\<title>\SARCnnnn~<hash>\v<n>\...
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use crate::moka_saves::{backup, copy_tree, saves_dir, swap_in};

/// A story slot by where it lives: profile/title/SARCnnnn (the storage hash left out: the same
/// slot can sit under another hash after an update).
type Slots = BTreeMap<String, (PathBuf, u64)>;

fn newest(dir: &Path) -> u64 {
    let mut best = 0;
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else { continue };
        let at = if meta.is_dir() {
            newest(&path)
        } else {
            meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs())
        };
        best = best.max(at);
    }
    best
}

fn dirs(dir: &Path) -> impl Iterator<Item = fs::DirEntry> {
    fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
}

/// Story slots (SARC containers) under a saves folder, each with its newest file time.
pub fn slots(saves: &Path) -> Slots {
    let mut out = Slots::new();
    for profile in dirs(saves) {
        for title in dirs(&profile.path()) {
            for slot in dirs(&title.path()) {
                let file = slot.file_name().to_string_lossy().into_owned();
                let name = file.split('~').next().unwrap_or("");
                if !name.starts_with("SARC") || file.contains('.') {
                    continue;
                }
                let at = newest(&slot.path());
                if at == 0 {
                    continue; // nothing written in it
                }
                let key = format!("{}/{}/{name}", profile.file_name().to_string_lossy(), title.file_name().to_string_lossy());
                out.insert(key, (slot.path(), at));
            }
        }
    }
    out
}

/// The saves folder inside a folder the player picked: the folder itself, or saves, 7952987A\saves,
/// data\7952987A\saves under it.
pub fn resolve(folder: &Path) -> Option<PathBuf> {
    let title = crate::moka_install::TITLE_ID;
    [
        folder.to_path_buf(),
        folder.join("saves"),
        folder.join(title).join("saves"),
        folder.join("data").join(title).join("saves"),
    ]
    .into_iter()
    .find(|p| !slots(p).is_empty())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Source {
    pub name: String,
    pub path: PathBuf,
    pub slots: usize,
    pub newest: u64,
}

fn same(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// VODKA's data folder: launcher-config.json's dataDir, else its default.
fn vodka_data(app_data: &Path) -> PathBuf {
    let root = app_data.join("app.skuza.vodka");
    fs::read_to_string(root.join("launcher-config.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|v| v.get("dataDir").and_then(|d| d.as_str()).map(PathBuf::from))
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| root.join("data"))
}

/// Saves found without asking: VODKA's, and the installs beside this one (one or two levels
/// down from its parent folder, as C:\Games\LMB or C:\Games\Vodka\vodka-win64).
pub fn sources(install: &Path, app_data: Option<&Path>) -> Vec<Source> {
    let mut found: Vec<(String, PathBuf)> = Vec::new();
    if let Some(app_data) = app_data {
        found.push(("VODKA".into(), vodka_data(app_data).join(crate::moka_install::TITLE_ID).join("saves")));
    }
    if let Some(parent) = install.parent() {
        for dir in dirs(parent) {
            let p = dir.path();
            let near: Vec<PathBuf> = std::iter::once(p.clone()).chain(dirs(&p).map(|d| d.path())).collect();
            for candidate in near {
                let label = candidate.strip_prefix(parent).unwrap_or(&candidate).display().to_string();
                found.push((label, saves_dir(&candidate)));
            }
        }
    }
    let own = saves_dir(install);
    let mut out: Vec<Source> = Vec::new();
    for (name, path) in found {
        if same(&path, &own) || out.iter().any(|s| same(&s.path, &path)) {
            continue;
        }
        let s = slots(&path);
        if s.is_empty() {
            continue;
        }
        let newest = s.values().map(|v| v.1).max().unwrap_or(0);
        out.push(Source { name, path, slots: s.len(), newest });
    }
    out.sort_by(|a, b| b.newest.cmp(&a.newest));
    out
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Preview {
    pub source: PathBuf,
    pub slots: usize,
    pub newest: u64,
    pub current_slots: usize,
    pub current_newest: u64,
    /// The source's newest save is older than ours.
    pub older: bool,
    /// Our story slots the import replaces (profile/title/SARCnnnn).
    pub replaced: Vec<String>,
    /// Our story slots the source lacks: kept.
    pub kept: usize,
}

fn compare(source: &Path, incoming: &Slots, current: &Slots) -> Preview {
    let newest = incoming.values().map(|v| v.1).max().unwrap_or(0);
    let current_newest = current.values().map(|v| v.1).max().unwrap_or(0);
    Preview {
        source: source.to_path_buf(),
        slots: incoming.len(),
        newest,
        current_slots: current.len(),
        current_newest,
        older: current_newest > 0 && newest < current_newest,
        replaced: incoming.keys().filter(|k| current.contains_key(*k)).cloned().collect(),
        kept: current.keys().filter(|k| !incoming.contains_key(*k)).count(),
    }
}

pub fn preview(install: &Path, source: &Path) -> Result<Preview> {
    let own = saves_dir(install);
    ensure!(!same(source, &own), "Choose saves other than this install's own");
    let incoming = slots(source);
    ensure!(!incoming.is_empty(), "No story saves in {}", source.display());
    Ok(compare(source, &incoming, &slots(&own)))
}

#[derive(Debug, Serialize)]
pub struct Imported {
    pub slots: usize,
    pub kept: usize,
    /// The backup of the saves that were here (save-backups\<name>).
    pub backup: Option<String>,
}

/// Imports what `expected` showed; refused if the source or our saves changed since.
pub fn import(install: &Path, expected: &Preview, running: bool, stamp: &str) -> Result<Imported> {
    ensure!(!running, "The game is running: close it first, it writes the saves");
    let now = preview(install, &expected.source)?;
    ensure!(now == *expected, "The saves changed since the preview: look at it again");
    let saves = saves_dir(install);
    let staging = saves.with_file_name("saves.moka-importing");
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    let result = (|| -> Result<()> {
        copy_tree(&expected.source, &staging).context("Copying the saves")?;
        let incoming = slots(&staging);
        for (key, (path, _)) in slots(&saves) {
            if incoming.contains_key(&key) {
                continue;
            }
            let target = staging.join(path.strip_prefix(&saves)?);
            copy_tree(&path, &target).with_context(|| format!("Keeping {key}"))?;
        }
        Ok(())
    })();
    if let Err(error) = result {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }
    let backup = if saves.is_dir() { Some(backup(install, false, stamp)?.name) } else { None };
    swap_in(&saves, &staging)?;
    Ok(Imported { slots: expected.slots, kept: expected.kept, backup })
}

fn app_data() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(PathBuf::from)
}

#[tauri::command]
pub async fn moka_saves_sources(install_dir: PathBuf) -> Vec<Source> {
    tauri::async_runtime::spawn_blocking(move || sources(&install_dir, app_data().as_deref())).await.unwrap_or_default()
}

/// A folder the player picked: its saves folder, or an error saying none is there.
#[tauri::command]
pub fn moka_saves_resolve(folder: PathBuf) -> Result<PathBuf, String> {
    resolve(&folder).ok_or_else(|| format!("No story saves in {}", folder.display()))
}

#[tauri::command]
pub fn moka_saves_preview(install_dir: PathBuf, source: PathBuf) -> Result<Preview, String> {
    preview(&install_dir, &source).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn moka_saves_import(install_dir: PathBuf, preview: Preview) -> Result<Imported, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let running = crate::moka_launch::Host::running(&crate::moka_launch::System::default());
        import(&install_dir, &preview, running, &format!("{}-before-import", crate::moka_saves::stamp()))
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| format!("{e:#}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GAME: &str = "0009000000000001/00000000-0000-0000-0000-00007952987a";

    fn write(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// An install (data\7952987A\saves) with these slots, each holding `text`.
    fn install(root: &Path, slots: &[(&str, &str)]) -> PathBuf {
        let saves = saves_dir(root);
        for (dir, text) in slots {
            write(&saves.join(GAME).join(dir).join("v1/0"), text);
        }
        write(&saves.join(GAME).join("Player~1/v1/0"), "player");
        root.to_path_buf()
    }

    fn read(root: &Path, dir: &str) -> String {
        fs::read_to_string(saves_dir(root).join(GAME).join(dir).join("v1/0")).unwrap()
    }

    #[test]
    fn slots_are_story_containers_by_name_without_the_hash() {
        let t = tempfile::tempdir().unwrap();
        let root = install(t.path(), &[("SARC0000~aa", "a"), ("SARC0015~bb", "b")]);
        write(&saves_dir(&root).join(GAME).join("SARC0003~cc/v1/.partial"), "");
        let keys: Vec<String> = slots(&saves_dir(&root)).into_keys().collect();
        assert_eq!(keys, [format!("{GAME}/SARC0000"), format!("{GAME}/SARC0003"), format!("{GAME}/SARC0015")].map(|k| k.to_owned()));
    }

    #[test]
    fn picked_folders_resolve_to_their_saves() {
        let t = tempfile::tempdir().unwrap();
        let root = install(&t.path().join("lmb"), &[("SARC0000~aa", "a")]);
        let saves = saves_dir(&root);
        assert_eq!(resolve(&root).as_deref(), Some(saves.as_path()));
        assert_eq!(resolve(&root.join("data")).as_deref(), Some(saves.as_path()));
        assert_eq!(resolve(&saves).as_deref(), Some(saves.as_path()));
        assert_eq!(resolve(t.path()), None);
    }

    #[test]
    fn sources_find_vodka_and_sibling_installs_but_not_ourselves() {
        let t = tempfile::tempdir().unwrap();
        let games = t.path().join("Games");
        let me = install(&games.join("Moka-0.1"), &[("SARC0000~aa", "me")]);
        install(&games.join("Vodka").join("vodka-win64"), &[("SARC0001~aa", "v")]);
        install(&games.join("LMB"), &[("SARC0002~aa", "l")]);
        let app_data = t.path().join("AppData");
        let vodka = app_data.join("app.skuza.vodka/data/7952987A/saves");
        write(&vodka.join(GAME).join("SARC0009~zz/v1/0"), "vodka");
        let names: Vec<String> = sources(&me, Some(&app_data)).into_iter().map(|s| s.name).collect();
        assert!(names.contains(&"VODKA".to_owned()), "{names:?}");
        assert!(names.iter().any(|n| n.ends_with("vodka-win64")), "{names:?}");
        assert!(names.contains(&"LMB".to_owned()), "{names:?}");
        assert!(!names.iter().any(|n| n.contains("Moka")), "{names:?}");
    }

    #[test]
    fn import_replaces_shared_slots_keeps_ours_and_backs_up_first() {
        let t = tempfile::tempdir().unwrap();
        let me = install(&t.path().join("me"), &[("SARC0000~aa", "mine-0"), ("SARC0001~aa", "mine-1")]);
        let other = install(&t.path().join("other"), &[("SARC0000~bb", "theirs-0"), ("SARC0002~aa", "theirs-2")]);
        let p = preview(&me, &saves_dir(&other)).unwrap();
        assert_eq!((p.slots, p.current_slots, p.kept), (2, 2, 1));
        assert_eq!(p.replaced, [format!("{GAME}/SARC0000")]);
        let done = import(&me, &p, false, "moka-1-before-import").unwrap();
        assert_eq!(done.backup.as_deref(), Some("moka-1-before-import"));
        assert_eq!(read(&me, "SARC0000~bb"), "theirs-0");
        assert_eq!(read(&me, "SARC0002~aa"), "theirs-2");
        assert_eq!(read(&me, "SARC0001~aa"), "mine-1");
        assert!(!saves_dir(&me).join(GAME).join("SARC0000~aa").exists());
        let kept = me.join("save-backups/moka-1-before-import").join(GAME).join("SARC0000~aa/v1/0");
        assert_eq!(fs::read_to_string(kept).unwrap(), "mine-0");
    }

    #[test]
    fn import_is_refused_while_running_or_after_a_change() {
        let t = tempfile::tempdir().unwrap();
        let me = install(&t.path().join("me"), &[("SARC0000~aa", "mine")]);
        let other = install(&t.path().join("other"), &[("SARC0001~aa", "theirs")]);
        let p = preview(&me, &saves_dir(&other)).unwrap();
        assert!(import(&me, &p, true, "s1").is_err());
        write(&saves_dir(&other).join(GAME).join("SARC0003~aa/v1/0"), "new");
        assert!(import(&me, &p, false, "s2").is_err());
        assert_eq!(read(&me, "SARC0000~aa"), "mine");
    }

    #[test]
    fn own_saves_are_not_a_source() {
        let t = tempfile::tempdir().unwrap();
        let me = install(&t.path().join("me"), &[("SARC0000~aa", "mine")]);
        assert!(preview(&me, &saves_dir(&me)).is_err());
    }
}
