// Moka: Play. Writes the active profile into LMB's options.ini and settings.ini,
// then starts the engine the way LMB's own .cmd files do: bin\launch.ps1.
use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};

use crate::lmb_ini;
use crate::moka_profiles::{Map, Values};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    /// Environment for the game; launch.ps1 passes it on to larp.exe.
    pub env: Vec<(String, String)>,
}

/// Process names of the LMB engine; a running one owns settings.ini.
pub const GAME_PROCESSES: &[&str] = &["larp.exe", "larp-znver5.exe"];

pub trait Host {
    fn running(&self) -> bool;
    fn spawn(&mut self, plan: &Plan) -> Result<()>;
}

pub fn options_path(install: &Path) -> PathBuf {
    install.join("options.ini")
}

pub fn settings_path(install: &Path) -> PathBuf {
    install.join("data").join("7952987A").join("settings.ini")
}

/// `theme` is the launcher's theme for the in-game menu and FPS display (`LARP_OVERLAY_THEME`).
pub fn play_plan(install: &Path, values: &Values, theme: Option<&str>) -> Plan {
    let script = install.join("bin").join("launch.ps1");
    let mut args: Vec<String> = ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    args.push(script.display().to_string());
    // Moka's profile is the authority: launch.ps1 must not apply its own auto preset.
    args.push("-NoAutoPreset".into());
    if values.options.get("_console").and_then(Option::as_deref) == Some("s") {
        args.push("-SeriesS".into());
    }
    let env = theme
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(|t| ("LARP_OVERLAY_THEME".to_owned(), t.to_owned()))
        .into_iter()
        .collect();
    Plan { program: "powershell.exe".into(), args, cwd: install.to_path_buf(), env }
}

/// Writes the profile; keys starting with `_` are launcher-only (as `_console`).
pub fn apply(install: &Path, values: &Values) -> Result<()> {
    let mut options = lmb_ini::read(&options_path(install))?;
    let before = options.clone();
    for (key, value) in launcher_keys(&values.options) {
        options.set(None, key, value);
    }
    if options != before {
        lmb_ini::write(&options_path(install), &options)?;
    }
    let mut settings = lmb_ini::read(&settings_path(install))?;
    let before = settings.clone();
    // Keys outside the schema are skipped: Moka does not know their section or values.
    let layout = lmb_ini::settings_layout();
    // Template order, so a new settings.ini has its sections as LMB lays them out.
    for (key, section) in &layout {
        if let Some(value) = values.settings.get(key) {
            settings.set(Some(section), key, value.as_deref());
        }
    }
    if settings != before {
        lmb_ini::write(&settings_path(install), &settings)?;
    }
    Ok(())
}

fn launcher_keys(map: &Map) -> impl Iterator<Item = (&str, Option<&str>)> {
    map.iter()
        .filter(|(key, _)| !key.starts_with('_'))
        .map(|(key, value)| (key.as_str(), value.as_deref()))
}

/// Order matters: the running check first, so a running game never sees its files change.
pub fn play(install: &Path, values: &Values, theme: Option<&str>, host: &mut dyn Host) -> Result<()> {
    if host.running() {
        bail!("The game is running: close it first, it rewrites settings.ini");
    }
    apply(install, values)?;
    host.spawn(&play_plan(install, values, theme))
}

/// The files as they are now; settings keys outside the schema are left out (Moka cannot write them back).
pub fn on_disk(install: &Path) -> Result<Values> {
    let options = lmb_ini::read(&options_path(install))?;
    let settings = lmb_ini::read(&settings_path(install))?;
    let layout = lmb_ini::settings_layout();
    Ok(Values {
        options: options.entries(None).into_iter().map(|(k, v)| (k, Some(v))).collect(),
        settings: lmb_ini::values(&settings)
            .into_iter()
            .filter(|(k, _)| layout.iter().any(|(known, _)| known == k))
            .map(|(k, v)| (k, Some(v)))
            .collect(),
    })
}

/// Play with the profile store: in-game changes since the last Play go into the active
/// profile first, then the profile is written and the engine started.
pub fn play_store(
    install: &Path,
    store: &mut crate::moka_profiles::Store,
    presets: &crate::moka_profiles::Presets,
    theme: Option<&str>,
    host: &mut dyn Host,
) -> Result<()> {
    if store.applied.is_some() {
        store.absorb(&on_disk(install)?);
    }
    let values = store.active_values(presets);
    play(install, &values, theme, host)?;
    // The baseline is what Moka wrote, not a read racing launch.ps1's own rewrites.
    store.mark_applied(&values);
    Ok(())
}

/// Before Play: the install and the game folder it names must both be real.
pub fn preflight(install: &Path) -> Result<()> {
    let found = crate::moka_install::inspect_install(install)?;
    let game = found.game_dir.context("No game folder chosen yet: pick the game's folder")?;
    crate::moka_install::check_game_dir(&game)
}

/// The real machine: tasklist for the running check, powershell for the start.
#[derive(Default)]
pub struct System {
    /// LARP_NO_MODS=1: the engine loads no mods this run (the Mods page's switch).
    pub no_mods: bool,
}

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn quiet(command: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

/// tasklist /FO CSV lines start with the quoted image name.
pub fn names_running(tasklist_csv: &str) -> bool {
    tasklist_csv.lines().any(|line| {
        let name = line.split(',').next().unwrap_or("").trim_matches('"');
        GAME_PROCESSES.iter().any(|game| name.eq_ignore_ascii_case(game))
    })
}

impl Host for System {
    fn running(&self) -> bool {
        let output = quiet(&mut std::process::Command::new("tasklist"))
            .args(["/FO", "CSV", "/NH"])
            .output();
        // If the check cannot run, assume the game runs: a write could be lost otherwise.
        output.map_or(true, |out| names_running(&String::from_utf8_lossy(&out.stdout)))
    }

    fn spawn(&mut self, plan: &Plan) -> Result<()> {
        crate::moka_game::forget_stop(&plan.cwd);
        let logs = plan.cwd.join("logs");
        std::fs::create_dir_all(&logs)?;
        let log = std::fs::File::create(logs.join("moka-launch.log"))?;
        quiet(&mut std::process::Command::new(&plan.program))
            .args(&plan.args)
            .envs(plan.env.iter().map(|(k, v)| (k, v)))
            .envs(self.no_mods.then_some(("LARP_NO_MODS", "1")))
            .current_dir(&plan.cwd)
            .stdin(std::process::Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()?;
        Ok(())
    }
}

#[tauri::command]
pub fn moka_play(install_dir: PathBuf, theme: Option<String>, no_mods: Option<bool>) -> std::result::Result<(), String> {
    let run = || -> Result<()> {
        preflight(&install_dir)?;
        let mut store = crate::moka_profiles::load(&install_dir)?;
        let presets = crate::moka_profiles::builtin_presets();
        let mut host = System { no_mods: no_mods.unwrap_or(false) };
        play_store(&install_dir, &mut store, &presets, theme.as_deref(), &mut host)?;
        crate::moka_profiles::save(&install_dir, &store)
    };
    run().map_err(|error| format!("{error:#}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn values() -> Values {
        let mut v = Values::default();
        v.options.insert("reflex2".into(), Some("ngx".into()));
        v.options.insert("frame_warp".into(), None);
        v.options.insert("_console".into(), Some("s".into()));
        v.settings.insert("overlay_style".into(), Some("quick".into()));
        v.settings.insert("lod_scale".into(), Some("1.5".into()));
        v
    }

    struct Fake {
        running: bool,
        events: Rc<RefCell<Vec<String>>>,
        install: PathBuf,
    }

    impl Host for Fake {
        fn running(&self) -> bool {
            self.events.borrow_mut().push("check".into());
            self.running
        }
        fn spawn(&mut self, plan: &Plan) -> Result<()> {
            let options = std::fs::read_to_string(options_path(&self.install)).unwrap_or_default();
            self.events.borrow_mut().push(format!("spawn {} with options {options:?}", plan.program));
            Ok(())
        }
    }

    #[test]
    fn play_plan_hands_the_launcher_theme_to_the_game() {
        let install = Path::new(r"C:\Games\LMB");
        let plan = play_plan(install, &values(), Some("moka;bg=#0f0e13;accent=#ff5fa2"));
        assert_eq!(plan.env, [("LARP_OVERLAY_THEME".to_owned(), "moka;bg=#0f0e13;accent=#ff5fa2".to_owned())]);
        assert!(play_plan(install, &values(), None).env.is_empty());
        assert!(play_plan(install, &values(), Some("  ")).env.is_empty());
    }

    #[test]
    fn play_plan_runs_launch_ps1() {
        let install = Path::new(r"C:\Games\LMB");
        let plan = play_plan(install, &values(), None);
        assert_eq!(plan.program, "powershell.exe");
        assert_eq!(
            plan.args,
            ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", r"C:\Games\LMB\bin\launch.ps1", "-NoAutoPreset", "-SeriesS"]
        );
        assert_eq!(plan.cwd, install);
        let mut x = values();
        x.options.insert("_console".into(), Some("x".into()));
        assert!(!play_plan(install, &x, None).args.contains(&"-SeriesS".to_owned()));
    }

    #[test]
    fn quotes_paths_with_spaces() {
        let install = Path::new(r"C:\Oyunlar\Moka Test");
        let plan = play_plan(install, &values(), None);
        assert_eq!(plan.args[4], r"C:\Oyunlar\Moka Test\bin\launch.ps1");
        assert_eq!(plan.args.iter().filter(|a| a.contains("Moka Test")).count(), 1);
    }

    #[test]
    fn writes_profile_before_spawn() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(options_path(dir.path()), "frame_warp = on\nhdr = off\n").unwrap();
        let events = Rc::new(RefCell::new(Vec::new()));
        let mut host = Fake { running: false, events: events.clone(), install: dir.path().into() };
        play(dir.path(), &values(), None, &mut host).unwrap();
        assert_eq!(
            *events.borrow(),
            ["check".to_owned(), "spawn powershell.exe with options \"hdr = off\\nreflex2 = ngx\\n\"".to_owned()]
        );
        let settings = std::fs::read_to_string(settings_path(dir.path())).unwrap();
        assert_eq!(settings, "[picture]\noverlay_style = quick\n\n[untested]\nlod_scale = 1.5\n");
    }

    #[test]
    fn refuses_write_while_running() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(options_path(dir.path()), "frame_warp = on\n").unwrap();
        let events = Rc::new(RefCell::new(Vec::new()));
        let mut host = Fake { running: true, events: events.clone(), install: dir.path().into() };
        assert!(play(dir.path(), &values(), None, &mut host).is_err());
        assert_eq!(*events.borrow(), ["check".to_owned()]);
        assert_eq!(std::fs::read_to_string(options_path(dir.path())).unwrap(), "frame_warp = on\n");
        assert!(!settings_path(dir.path()).exists());
    }

    #[test]
    fn every_builtin_preset_key_has_a_section() {
        for preset in crate::moka_profiles::builtin_presets() {
            for key in preset.values.settings.keys() {
                assert!(lmb_ini::settings_section(key).is_some(), "{} has unknown settings key {key}", preset.id);
            }
        }
    }

    #[test]
    fn tasklist_csv_finds_either_exe() {
        assert!(names_running("\"System\",\"4\"\r\n\"larp-znver5.exe\",\"123\",\"Console\"\r\n"));
        assert!(names_running("\"LARP.EXE\",\"9\"\n"));
        assert!(!names_running("\"larp-launcher.exe\",\"9\"\n\"explorer.exe\",\"1\"\n"));
    }

    #[test]
    fn game_processes_match_lmb_exes() {
        assert_eq!(GAME_PROCESSES, ["larp.exe", "larp-znver5.exe"]);
    }

    #[test]
    fn apply_skips_settings_keys_moka_cannot_write() {
        let dir = tempfile::tempdir().unwrap();
        let mut v = values();
        v.settings.insert("ray_reconstruction".into(), Some("on".into()));
        apply(dir.path(), &v).unwrap();
        let settings = std::fs::read_to_string(settings_path(dir.path())).unwrap();
        assert!(settings.contains("overlay_style = quick"));
        assert!(!settings.contains("ray_reconstruction"));
        assert!(std::fs::read_to_string(options_path(dir.path())).unwrap().contains("reflex2 = ngx"));
    }

    #[test]
    fn preflight_needs_a_real_game_folder() {
        let dir = tempfile::tempdir().unwrap();
        let game = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("bin")).unwrap();
        std::fs::write(dir.path().join("bin").join("launch.ps1"), "").unwrap();
        let no_dir = preflight(dir.path()).unwrap_err().to_string();
        assert!(no_dir.contains("game"), "{no_dir}");
        std::fs::write(dir.path().join("game-dir.txt"), game.path().display().to_string()).unwrap();
        let stale = preflight(dir.path()).unwrap_err().to_string();
        assert!(stale.contains("game_scarlett_master.exe"), "{stale}");
        std::fs::write(game.path().join("game_scarlett_master.exe"), "").unwrap();
        preflight(dir.path()).unwrap();
    }

    #[test]
    fn in_game_change_survives_next_play() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("bin")).unwrap();
        let presets = crate::moka_profiles::builtin_presets();
        let mut store = crate::moka_profiles::Store::first(&lmb_ini::parse(""), &lmb_ini::parse("[picture]\nframe_rate = 30\n"));
        let events = Rc::new(RefCell::new(Vec::new()));
        let mut host = Fake { running: false, events, install: dir.path().into() };
        play_store(dir.path(), &mut store, &presets, None, &mut host).unwrap();
        // F10 in game writes 60 into settings.ini.
        let path = settings_path(dir.path());
        let text = std::fs::read_to_string(&path).unwrap().replace("frame_rate = 30", "frame_rate = 60");
        std::fs::write(&path, text).unwrap();
        play_store(dir.path(), &mut store, &presets, None, &mut host).unwrap();
        assert_eq!(store.custom.settings["frame_rate"].as_deref(), Some("60"));
        assert!(std::fs::read_to_string(&path).unwrap().contains("frame_rate = 60"));
    }
}
