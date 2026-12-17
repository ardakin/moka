// Moka: back up and restore the game's saves (<install>\data\7952987A\saves).
// Backups go to <install>\save-backups\<stamp>; a restore first backs up what is there.
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Backup {
    pub name: String,
    pub files: usize,
    pub bytes: u64,
}

pub fn saves_dir(install: &Path) -> PathBuf {
    install.join("data").join(crate::moka_install::TITLE_ID).join("saves")
}

pub fn backups_dir(install: &Path) -> PathBuf {
    install.join("save-backups")
}

pub(crate) fn copy_tree(from: &Path, to: &Path) -> Result<(usize, u64)> {
    fs::create_dir_all(to).with_context(|| format!("Creating {}", to.display()))?;
    let (mut files, mut bytes) = (0, 0);
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            let (f, b) = copy_tree(&entry.path(), &target)?;
            files += f;
            bytes += b;
        } else {
            bytes += fs::copy(entry.path(), &target).with_context(|| format!("Copying {}", entry.path().display()))?;
            files += 1;
        }
    }
    Ok((files, bytes))
}

fn count(dir: &Path) -> Result<(usize, u64)> {
    let (mut files, mut bytes) = (0, 0);
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            let (f, b) = count(&entry.path())?;
            files += f;
            bytes += b;
        } else {
            files += 1;
            bytes += entry.metadata()?.len();
        }
    }
    Ok((files, bytes))
}

const PARTIAL: &str = ".partial";

fn plain_name(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\\', ':']) && name != "." && name != ".." && !name.ends_with(PARTIAL)
}

/// Copies saves to save-backups\<stamp>, through <stamp>.partial so a copy that stops
/// halfway is never listed as a backup. Refused while the game runs: it writes saves.
pub fn backup(install: &Path, game_running: bool, stamp: &str) -> Result<Backup> {
    ensure!(!game_running, "The game is running: close it before a backup");
    ensure!(plain_name(stamp), "Bad backup name {stamp}");
    let saves = saves_dir(install);
    ensure!(saves.is_dir(), "No saves in {}", saves.display());
    let target = backups_dir(install).join(stamp);
    ensure!(!target.exists(), "Backup {stamp} already exists");
    let partial = backups_dir(install).join(format!("{stamp}{PARTIAL}"));
    if partial.exists() {
        fs::remove_dir_all(&partial)?;
    }
    let (files, bytes) = copy_tree(&saves, &partial)?;
    fs::rename(&partial, &target).with_context(|| format!("Finishing backup {stamp}"))?;
    Ok(Backup { name: stamp.to_owned(), files, bytes })
}

pub fn list(install: &Path) -> Result<Vec<Backup>> {
    let dir = backups_dir(install);
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type()?.is_dir() && plain_name(&name) {
            let (files, bytes) = count(&entry.path())?;
            out.push(Backup { name, files, bytes });
        }
    }
    out.sort_by(|a, b| b.name.cmp(&a.name));
    Ok(out)
}

/// Puts a backup back. What is in saves now is backed up first under `stamp`. The swap is
/// two renames, so a failure (a file held open by antivirus or OneDrive) leaves the old
/// saves whole.
pub fn restore(install: &Path, name: &str, stamp: &str, game_running: bool) -> Result<()> {
    ensure!(!game_running, "The game is running: close it first");
    ensure!(plain_name(name), "Bad backup name {name}");
    let source = backups_dir(install).join(name);
    ensure!(source.is_dir(), "No backup {name}");
    let saves = saves_dir(install);
    if saves.is_dir() {
        backup(install, false, stamp)?;
    }
    let staging = saves.with_file_name("saves.moka-restoring");
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    if let Err(error) = copy_tree(&source, &staging) {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }
    swap_in(&saves, &staging)
}

/// Puts `staging` in place of `saves` with two renames, so a failure (a file held open by
/// antivirus or OneDrive) leaves the old saves whole. The caller has backed them up.
pub(crate) fn swap_in(saves: &Path, staging: &Path) -> Result<()> {
    let old = saves.with_file_name("saves.moka-old");
    if old.exists() {
        fs::remove_dir_all(&old)?;
    }
    let had_saves = saves.exists();
    if had_saves && let Err(error) = fs::rename(saves, &old) {
        let _ = fs::remove_dir_all(staging);
        return Err(error).with_context(|| format!("{} is in use: close what holds it and try again", saves.display()));
    }
    if let Err(error) = fs::rename(staging, saves) {
        if had_saves {
            let _ = fs::rename(&old, saves);
        }
        let _ = fs::remove_dir_all(staging);
        return Err(error).with_context(|| format!("Putting the saves into {}", saves.display()));
    }
    // The old saves are already in a backup; a leftover is harmless.
    let _ = fs::remove_dir_all(&old);
    Ok(())
}

pub(crate) fn stamp() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    format!("moka-{}", now.as_secs())
}

#[tauri::command]
pub fn moka_saves_list(install_dir: PathBuf) -> std::result::Result<Vec<Backup>, String> {
    list(&install_dir).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn moka_saves_backup(install_dir: PathBuf) -> std::result::Result<Backup, String> {
    let running = crate::moka_launch::Host::running(&crate::moka_launch::System::default());
    backup(&install_dir, running, &stamp()).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn moka_saves_restore(install_dir: PathBuf, name: String) -> std::result::Result<(), String> {
    let running = crate::moka_launch::Host::running(&crate::moka_launch::System::default());
    restore(&install_dir, &name, &format!("{}-before-restore", stamp()), running).map_err(|e| format!("{e:#}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn install_with_save(text: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        write(&saves_dir(dir.path()).join("SARC0015").join("slot.bin"), text);
        dir
    }

    #[test]
    fn backup_copies_every_file() {
        let dir = install_with_save("v1373");
        write(&saves_dir(dir.path()).join("Player").join("p.bin"), "v161");
        let made = backup(dir.path(), false, "20261217-1500").unwrap();
        assert_eq!(made, Backup { name: "20261217-1500".into(), files: 2, bytes: 9 });
        let copy = backups_dir(dir.path()).join("20261217-1500").join("SARC0015").join("slot.bin");
        assert_eq!(fs::read_to_string(copy).unwrap(), "v1373");
        assert_eq!(list(dir.path()).unwrap(), [made]);
        assert!(backup(dir.path(), false, "20261217-1500").is_err(), "never overwrites a backup");
    }

    #[test]
    fn restore_backs_up_current_first() {
        let dir = install_with_save("old");
        backup(dir.path(), false, "a").unwrap();
        write(&saves_dir(dir.path()).join("SARC0015").join("slot.bin"), "new");
        write(&saves_dir(dir.path()).join("extra.bin"), "x");
        restore(dir.path(), "a", "b", false).unwrap();
        let slot = saves_dir(dir.path()).join("SARC0015").join("slot.bin");
        assert_eq!(fs::read_to_string(slot).unwrap(), "old");
        assert!(!saves_dir(dir.path()).join("extra.bin").exists());
        let kept = backups_dir(dir.path()).join("b").join("SARC0015").join("slot.bin");
        assert_eq!(fs::read_to_string(kept).unwrap(), "new");
    }

    #[test]
    fn restore_refused_while_game_runs_or_unknown_backup() {
        let dir = install_with_save("old");
        backup(dir.path(), false, "a").unwrap();
        assert!(restore(dir.path(), "a", "b", true).is_err());
        assert!(restore(dir.path(), "nope", "b", false).is_err());
        assert!(restore(dir.path(), "..", "b", false).is_err());
        assert_eq!(fs::read_to_string(saves_dir(dir.path()).join("SARC0015").join("slot.bin")).unwrap(), "old");
        assert!(!backups_dir(dir.path()).join("b").exists());
    }

    #[test]
    fn backup_refused_while_game_runs() {
        let dir = install_with_save("v1");
        assert!(backup(dir.path(), true, "a").is_err());
        assert!(!backups_dir(dir.path()).join("a").exists());
    }

    #[test]
    fn unfinished_backups_are_not_listed() {
        let dir = install_with_save("v1");
        write(&backups_dir(dir.path()).join("b.partial").join("slot.bin"), "half");
        backup(dir.path(), false, "a").unwrap();
        let names: Vec<String> = list(dir.path()).unwrap().into_iter().map(|b| b.name).collect();
        assert_eq!(names, ["a"]);
        assert!(restore(dir.path(), "b.partial", "c", false).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn failed_restore_keeps_every_save() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = install_with_save("old");
        write(&saves_dir(dir.path()).join("Player").join("p.bin"), "player");
        backup(dir.path(), false, "a").unwrap();
        // A file held open without sharing (antivirus, OneDrive) stops the swap.
        let locked = saves_dir(dir.path()).join("SARC0015").join("slot.bin");
        // FILE_SHARE_READ only: it can be copied, but not deleted or moved with its folder.
        let hold = fs::OpenOptions::new().read(true).share_mode(1).open(&locked).unwrap();
        assert!(restore(dir.path(), "a", "b", false).is_err());
        drop(hold);
        assert_eq!(fs::read_to_string(saves_dir(dir.path()).join("Player").join("p.bin")).unwrap(), "player");
        assert_eq!(fs::read_to_string(&locked).unwrap(), "old");
        assert!(!saves_dir(dir.path()).with_file_name("saves.moka-restoring").exists());
    }
}
