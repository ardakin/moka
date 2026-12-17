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

fn copy_tree(from: &Path, to: &Path) -> Result<(usize, u64)> {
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

fn plain_name(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\\', ':']) && name != "." && name != ".."
}

pub fn backup(install: &Path, stamp: &str) -> Result<Backup> {
    ensure!(plain_name(stamp), "Bad backup name {stamp}");
    let saves = saves_dir(install);
    ensure!(saves.is_dir(), "No saves in {}", saves.display());
    let target = backups_dir(install).join(stamp);
    ensure!(!target.exists(), "Backup {stamp} already exists");
    let (files, bytes) = copy_tree(&saves, &target)?;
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
        if entry.file_type()?.is_dir() {
            let (files, bytes) = count(&entry.path())?;
            out.push(Backup { name: entry.file_name().to_string_lossy().into_owned(), files, bytes });
        }
    }
    out.sort_by(|a, b| b.name.cmp(&a.name));
    Ok(out)
}

/// Puts a backup back. What is in saves now is backed up first under `stamp`.
pub fn restore(install: &Path, name: &str, stamp: &str, game_running: bool) -> Result<()> {
    ensure!(!game_running, "The game is running: close it first");
    ensure!(plain_name(name), "Bad backup name {name}");
    let source = backups_dir(install).join(name);
    ensure!(source.is_dir(), "No backup {name}");
    let saves = saves_dir(install);
    if saves.is_dir() {
        backup(install, stamp)?;
    }
    let staging = saves.with_file_name("saves.moka-restoring");
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    copy_tree(&source, &staging)?;
    if saves.exists() {
        fs::remove_dir_all(&saves).with_context(|| format!("Clearing {}", saves.display()))?;
    }
    fs::rename(&staging, &saves).with_context(|| format!("Restoring into {}", saves.display()))?;
    Ok(())
}

fn stamp() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    format!("moka-{}", now.as_secs())
}

#[tauri::command]
pub fn moka_saves_list(install_dir: PathBuf) -> std::result::Result<Vec<Backup>, String> {
    list(&install_dir).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn moka_saves_backup(install_dir: PathBuf) -> std::result::Result<Backup, String> {
    backup(&install_dir, &stamp()).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn moka_saves_restore(install_dir: PathBuf, name: String) -> std::result::Result<(), String> {
    let running = crate::moka_launch::Host::running(&crate::moka_launch::System);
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
        let made = backup(dir.path(), "20261217-1500").unwrap();
        assert_eq!(made, Backup { name: "20261217-1500".into(), files: 2, bytes: 9 });
        let copy = backups_dir(dir.path()).join("20261217-1500").join("SARC0015").join("slot.bin");
        assert_eq!(fs::read_to_string(copy).unwrap(), "v1373");
        assert_eq!(list(dir.path()).unwrap(), [made]);
        assert!(backup(dir.path(), "20261217-1500").is_err(), "never overwrites a backup");
    }

    #[test]
    fn restore_backs_up_current_first() {
        let dir = install_with_save("old");
        backup(dir.path(), "a").unwrap();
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
        backup(dir.path(), "a").unwrap();
        assert!(restore(dir.path(), "a", "b", true).is_err());
        assert!(restore(dir.path(), "nope", "b", false).is_err());
        assert!(restore(dir.path(), "..", "b", false).is_err());
        assert_eq!(fs::read_to_string(saves_dir(dir.path()).join("SARC0015").join("slot.bin")).unwrap(), "old");
        assert!(!backups_dir(dir.path()).join("b").exists());
    }
}
