// Moka: the Mods page. LMB's engine loads every .dll and .asi in its mods folders
// (<install>\mods, <install>\bin\mods, %LOCALAPPDATA%\larp\mods); a mod switched off here
// is renamed to <name>.disabled, never deleted. LARP_NO_MODS=1 (on Play) skips them all.
use anyhow::{Result, bail};
use serde::Serialize;
use std::path::{Path, PathBuf};

const DISABLED: &str = ".disabled";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Mod {
    /// The file name as the engine loads it (without .disabled).
    pub name: String,
    pub path: PathBuf,
    pub folder: PathBuf,
    pub enabled: bool,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Mods {
    pub folders: Vec<PathBuf>,
    pub mods: Vec<Mod>,
}

pub fn folders(install: &Path, local_app_data: Option<&Path>) -> Vec<PathBuf> {
    let mut list = vec![install.join("mods"), install.join("bin").join("mods")];
    if let Some(local) = local_app_data {
        list.push(local.join("larp").join("mods"));
    }
    list
}

fn loadable(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".dll") || lower.ends_with(".asi")
}

pub fn list(folders: &[PathBuf]) -> Vec<Mod> {
    let mut mods = Vec::new();
    for folder in folders {
        let Ok(entries) = std::fs::read_dir(folder) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let file = entry.file_name().to_string_lossy().into_owned();
            let (name, enabled) = match file.strip_suffix(DISABLED) {
                Some(base) => (base.to_owned(), false),
                None => (file.clone(), true),
            };
            if !loadable(&name) {
                continue;
            }
            let bytes = entry.metadata().map_or(0, |m| m.len());
            mods.push(Mod { name, path, folder: folder.clone(), enabled, bytes });
        }
    }
    mods.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()).then(a.folder.cmp(&b.folder)));
    mods
}

/// Switches one mod by renaming it; only a file directly in one of the mods folders.
pub fn toggle(folders: &[PathBuf], path: &Path, enabled: bool) -> Result<PathBuf> {
    let parent = path.parent().map(Path::to_path_buf).unwrap_or_default();
    if !folders.iter().any(|f| f == &parent) || !path.is_file() {
        bail!("{} is not a mod in a mods folder", path.display());
    }
    let file = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let target = match (file.strip_suffix(DISABLED), enabled) {
        (Some(base), true) => parent.join(base),
        (None, false) => parent.join(format!("{file}{DISABLED}")),
        _ => return Ok(path.to_path_buf()),
    };
    if target.exists() {
        bail!("{} is already there", target.display());
    }
    std::fs::rename(path, &target)?;
    Ok(target)
}

fn local_app_data() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
}

#[tauri::command]
pub fn moka_mods_list(install_dir: PathBuf) -> Mods {
    let folders = folders(&install_dir, local_app_data().as_deref());
    let mods = list(&folders);
    Mods { folders, mods }
}

#[tauri::command]
pub fn moka_mods_toggle(install_dir: PathBuf, path: PathBuf, enabled: bool) -> Result<(), String> {
    use crate::moka_launch::Host;
    if crate::moka_launch::System::default().running() {
        return Err("The game is running: close it first".into());
    }
    let folders = folders(&install_dir, local_app_data().as_deref());
    toggle(&folders, &path, enabled).map(|_| ()).map_err(|e| format!("{e:#}"))
}

/// Opens one of the mods folders in Explorer, making it first if it is not there yet.
#[tauri::command]
pub fn moka_mods_open(install_dir: PathBuf, folder: PathBuf) -> Result<(), String> {
    if !folders(&install_dir, local_app_data().as_deref()).contains(&folder) {
        return Err(format!("{} is not a mods folder", folder.display()));
    }
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    std::process::Command::new("explorer.exe").arg(&folder).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (tempfile::TempDir, Vec<PathBuf>) {
        let dir = tempfile::tempdir().unwrap();
        let f = folders(dir.path(), Some(&dir.path().join("local")));
        std::fs::create_dir_all(&f[0]).unwrap();
        std::fs::create_dir_all(&f[2]).unwrap();
        std::fs::write(f[0].join("Better.asi"), b"x").unwrap();
        std::fs::write(f[0].join("fps.dll.disabled"), b"yy").unwrap();
        std::fs::write(f[0].join("readme.txt"), b"z").unwrap();
        std::fs::write(f[2].join("aa.dll"), b"").unwrap();
        (dir, f)
    }

    #[test]
    fn lists_dll_and_asi_in_every_mods_folder() {
        let (_dir, f) = setup();
        let got: Vec<(String, bool, u64)> = list(&f).into_iter().map(|m| (m.name, m.enabled, m.bytes)).collect();
        assert_eq!(got, [("aa.dll".into(), true, 0), ("Better.asi".into(), true, 1), ("fps.dll".into(), false, 2)]);
    }

    #[test]
    fn switching_renames_and_switching_back_restores() {
        let (_dir, f) = setup();
        let off = toggle(&f, &f[0].join("Better.asi"), false).unwrap();
        assert_eq!(off, f[0].join("Better.asi.disabled"));
        assert!(off.is_file() && !f[0].join("Better.asi").exists());
        let on = toggle(&f, &off, true).unwrap();
        assert_eq!(on, f[0].join("Better.asi"));
        assert_eq!(toggle(&f, &on, true).unwrap(), on);
    }

    #[test]
    fn refuses_files_outside_the_mods_folders() {
        let (dir, f) = setup();
        std::fs::write(dir.path().join("evil.dll"), b"").unwrap();
        assert!(toggle(&f, &dir.path().join("evil.dll"), false).is_err());
        assert!(toggle(&f, &f[0].join("missing.dll"), false).is_err());
    }
}
