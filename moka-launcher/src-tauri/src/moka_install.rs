// Moka: the LMB install folder Moka drives, and the game folder it names.
use anyhow::{Result, ensure};
use serde::Serialize;
use std::path::{Path, PathBuf};

pub const GAME_EXE: &str = "game_scarlett_master.exe";
pub const TITLE_ID: &str = "7952987A";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Install {
    pub root: PathBuf,
    pub bin: PathBuf,
    pub data: PathBuf,
    pub logs: PathBuf,
    pub game_dir: Option<PathBuf>,
    /// Set when game-dir.txt names a folder without the game in it (moved, or a typo).
    pub game_error: Option<String>,
}

pub fn inspect_install(dir: &Path) -> Result<Install> {
    let bin = dir.join("bin");
    ensure!(
        bin.join("launch.ps1").is_file(),
        "{} is not an LMB folder: bin\\launch.ps1 is missing",
        dir.display()
    );
    let game_dir = std::fs::read_to_string(dir.join("game-dir.txt"))
        .ok()
        .map(|text| text.trim_start_matches('\u{feff}').trim().to_owned())
        .filter(|text| !text.is_empty())
        .map(PathBuf::from);
    let game_error = game_dir.as_deref().and_then(|g| check_game_dir(g).err()).map(|e| format!("{e:#}"));
    Ok(Install {
        game_error,
        root: dir.to_path_buf(),
        bin,
        data: dir.join("data").join(TITLE_ID),
        logs: dir.join("logs"),
        game_dir,
    })
}

pub fn check_game_dir(dir: &Path) -> Result<()> {
    ensure!(
        dir.join(GAME_EXE).is_file(),
        "{} has no {GAME_EXE}: pick the game's folder",
        dir.display()
    );
    Ok(())
}

/// Written the way LMB's configure.cmd writes it: the path alone.
pub fn set_game_dir(install: &Path, game: &Path) -> Result<()> {
    inspect_install(install)?;
    check_game_dir(game)?;
    std::fs::write(install.join("game-dir.txt"), game.display().to_string())?;
    Ok(())
}

/// The folder the launcher exe sits in, when it is an LMB install (the Moka package is one).
pub fn own_install(exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent().filter(|d| !d.as_os_str().is_empty())?;
    dir.join("bin").join("launch.ps1").is_file().then(|| dir.to_path_buf())
}

#[tauri::command]
pub fn moka_own_install() -> Option<PathBuf> {
    own_install(&std::env::current_exe().ok()?)
}

#[tauri::command]
pub fn moka_inspect_install(install_dir: PathBuf) -> std::result::Result<Install, String> {
    inspect_install(&install_dir).map_err(|error| format!("{error:#}"))
}

#[tauri::command]
pub fn moka_set_game_dir(install_dir: PathBuf, game_dir: PathBuf) -> std::result::Result<Install, String> {
    set_game_dir(&install_dir, &game_dir)
        .and_then(|()| inspect_install(&install_dir))
        .map_err(|error| format!("{error:#}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn lmb(dir: &Path) {
        fs::create_dir_all(dir.join("bin")).unwrap();
        fs::write(dir.join("bin").join("launch.ps1"), "# launch").unwrap();
    }

    #[test]
    fn rejects_install_without_launch_ps1() {
        let dir = tempfile::tempdir().unwrap();
        let error = inspect_install(dir.path()).unwrap_err().to_string();
        assert!(error.contains("launch.ps1"), "{error}");
        lmb(dir.path());
        let install = inspect_install(dir.path()).unwrap();
        assert_eq!(install.bin, dir.path().join("bin"));
        assert_eq!(install.data, dir.path().join("data").join("7952987A"));
        assert_eq!(install.logs, dir.path().join("logs"));
        assert_eq!(install.game_dir, None);
    }

    #[test]
    fn rejects_game_dir_without_exe() {
        let dir = tempfile::tempdir().unwrap();
        let error = check_game_dir(dir.path()).unwrap_err().to_string();
        assert!(error.contains(GAME_EXE), "{error}");
        fs::write(dir.path().join(GAME_EXE), b"").unwrap();
        check_game_dir(dir.path()).unwrap();
    }

    #[test]
    fn reads_game_dir_txt() {
        let dir = tempfile::tempdir().unwrap();
        lmb(dir.path());
        // LMB's configure.cmd writes it with no newline; a BOM or CRLF must not matter.
        fs::write(dir.path().join("game-dir.txt"), "\u{feff}C:\\Games\\Grand Theft Auto VI\\game\r\n").unwrap();
        let install = inspect_install(dir.path()).unwrap();
        assert_eq!(install.game_dir, Some(PathBuf::from(r"C:\Games\Grand Theft Auto VI\game")));
    }

    #[test]
    fn set_game_dir_writes_txt_after_check() {
        let dir = tempfile::tempdir().unwrap();
        lmb(dir.path());
        let game = tempfile::tempdir().unwrap();
        assert!(set_game_dir(dir.path(), game.path()).is_err());
        assert!(!dir.path().join("game-dir.txt").exists());
        fs::write(game.path().join(GAME_EXE), b"").unwrap();
        set_game_dir(dir.path(), game.path()).unwrap();
        assert_eq!(inspect_install(dir.path()).unwrap().game_dir.as_deref(), Some(game.path()));
    }

    #[test]
    fn own_folder_is_the_install_when_it_has_launch_ps1() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("moka-launcher.exe");
        assert_eq!(own_install(&exe), None);
        lmb(dir.path());
        assert_eq!(own_install(&exe), Some(dir.path().to_path_buf()));
        assert_eq!(own_install(Path::new("moka-launcher.exe")), None);
    }

    #[test]
    fn inspect_flags_a_stale_game_dir() {
        let dir = tempfile::tempdir().unwrap();
        let game = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("bin")).unwrap();
        std::fs::write(dir.path().join("bin").join("launch.ps1"), "").unwrap();
        std::fs::write(dir.path().join("game-dir.txt"), game.path().display().to_string()).unwrap();
        let stale = inspect_install(dir.path()).unwrap();
        assert!(stale.game_error.as_deref().is_some_and(|e| e.contains(GAME_EXE)));
        std::fs::write(game.path().join(GAME_EXE), "").unwrap();
        assert_eq!(inspect_install(dir.path()).unwrap().game_error, None);
    }
}
