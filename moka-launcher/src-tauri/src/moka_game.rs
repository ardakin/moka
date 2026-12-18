// SPDX-License-Identifier: GPL-3.0-or-later
// The running game, as VODKA's Play card shows it: is it running, the Stop button, and why the last
// run ended. The crash rules are adapted from VODKA's launcher (skuza-oss/vodka,
// launcher/src-tauri/src/process/crash.rs): exit status first, the log's evidence before it.
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::moka_launch::{GAME_PROCESSES, Host};

/// Why the last run ended, for the crash card. `id` and `steps` are locale keys.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Crash {
    pub id: &'static str,
    /// The exit status as Windows shows it (0xC0000005...).
    pub code: u32,
    /// A driver or frame generation module the log names near its end, if any.
    pub module: Option<String>,
    /// The last error line of logs\play.log.
    pub error: Option<String>,
    /// false: the code alone says what happened, not why.
    pub likely: bool,
    pub steps: Vec<&'static str>,
    /// Changes with every run: the card the player dismissed stays dismissed for that run only.
    pub run: u64,
}

#[derive(Debug, Serialize)]
pub struct Status {
    pub running: bool,
    pub crash: Option<Crash>,
}

const ACCESS: u32 = 0xC000_0005;
/// Modules that frame generation and the NVIDIA driver run in.
const FRAME_GEN: [&str; 4] = ["nvwgf2umx.dll", "sl.interposer.dll", "mfgunlocker.dll", "nvngx_latewarp.dll"];

/// The last `exit N` launch.ps1 wrote: N is a signed Int32 there.
pub fn parse_exit(launch_log: &str) -> Option<u32> {
    launch_log
        .lines()
        .rev()
        .find_map(|line| line.trim().strip_prefix("exit "))
        .and_then(|n| n.trim().parse::<i64>().ok())
        .map(|n| n as u32)
}

/// The run ended with `code`; `play_log` is the engine's log of that run.
pub fn classify(code: u32, play_log: &str) -> Option<Crash> {
    if code == 0 {
        return None;
    }
    let tail: String = {
        let lines: Vec<&str> = play_log.lines().collect();
        lines[lines.len().saturating_sub(200)..].join("\n").to_ascii_lowercase()
    };
    let module = FRAME_GEN.iter().find(|m| tail.contains(*m)).map(|m| (*m).to_owned());
    let has = |s: &str| tail.contains(s);
    let (id, likely, steps): (&str, bool, &[&str]) = if matches!(code, 0x887A_0005..=0x887A_0007)
        || has("device removed")
        || has("device lost")
        || has("host gpu failure")
    {
        ("gpu", true, &["system", "nvprofile", "profile"])
    } else if has("commit limit") || has("os error 1455") || has("out of memory") {
        ("memory", true, &["closeApps", "pagefile"])
    } else if has(" panicked at ") {
        ("panic", true, &["logs", "update"])
    } else if code == ACCESS && module.is_some() {
        ("frameGen", true, &["frameGen", "system"])
    } else if code == ACCESS {
        ("access", false, &["logs", "system"])
    } else if matches!(code, 0xC000_001D | 0x4E4F_4350) {
        ("instruction", true, &["cpu"])
    } else if code == 0x8000_0003 {
        ("breakpoint", false, &["logs", "verify"])
    } else if code == 0xE06D_7363 {
        ("cpp", false, &["logs", "update"])
    } else if code == 0xC000_0409 {
        ("stack", false, &["logs", "frameGen"])
    } else {
        ("unknown", false, &["logs", "update"])
    };
    let mut steps = steps.to_vec();
    steps.push("report");
    Some(Crash {
        id,
        code,
        module,
        error: crate::lmb_log::last_error(play_log),
        likely,
        steps,
        run: 0,
    })
}

fn logs(install: &Path) -> PathBuf {
    install.join("logs")
}

/// Written by Stop: a run the player ended is not a crash.
fn stopped_marker(install: &Path) -> PathBuf {
    logs(install).join("moka-stopped")
}

/// A new run starts: forget the last Stop.
pub fn forget_stop(install: &Path) {
    let _ = std::fs::remove_file(stopped_marker(install));
}

pub fn status(install: &Path, host: &dyn Host) -> Status {
    if host.running() {
        return Status { running: true, crash: None };
    }
    let launch = logs(install).join("moka-launch.log");
    let crash = (!stopped_marker(install).exists())
        .then(|| std::fs::read_to_string(&launch).ok())
        .flatten()
        .and_then(|text| parse_exit(&text))
        .and_then(|code| {
            let play = std::fs::read(logs(install).join("play.log")).unwrap_or_default();
            classify(code, &String::from_utf8_lossy(&play))
        })
        .map(|mut crash| {
            crash.run = std::fs::metadata(&launch)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs());
            crash
        });
    Status { running: false, crash }
}

fn taskkill(force: bool) {
    let mut command = std::process::Command::new("taskkill");
    if force {
        command.args(["/F", "/T"]);
    }
    for exe in GAME_PROCESSES {
        command.args(["/IM", exe]);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let _ = command.output();
}

/// Runs `larp zip-logs` (logs and settings in one zip, the Windows user name removed) and shows the
/// zip in Explorer. Returns the zip's path.
#[tauri::command]
pub async fn moka_diagnostics(install_dir: PathBuf) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || diagnostics(&install_dir))
        .await
        .map_err(|e| e.to_string())?
}

fn diagnostics(install: &Path) -> Result<String, String> {
    let exe = install.join("bin").join("larp.exe");
    if !exe.is_file() {
        return Err(format!("{} not found", exe.display()));
    }
    let mut command = std::process::Command::new(&exe);
    command.arg("zip-logs").current_dir(install);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let out = command.output().map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout);
    let path = zip_path(&text).ok_or_else(|| format!("larp zip-logs made no zip: {}", text.trim()))?;
    let _ = std::process::Command::new("explorer.exe").arg(format!("/select,{path}")).spawn();
    Ok(path)
}

/// The zip's path from `larp zip-logs` output: "Logs zipped (12 KB, ...): C:\\...\\larp-logs-1.zip".
fn zip_path(stdout: &str) -> Option<String> {
    stdout
        .lines()
        .rev()
        .find_map(|l| l.split_once("Logs zipped ("))
        .and_then(|(_, rest)| rest.split_once("): "))
        .map(|(_, path)| path.trim().to_string())
}

#[tauri::command]
pub fn moka_game_status(install_dir: PathBuf) -> Status {
    status(&install_dir, &crate::moka_launch::System::default())
}

/// Asks the game to close (as its window's close button does), then ends it after 8 s.
#[tauri::command]
pub async fn moka_stop(install_dir: PathBuf) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || stop(&install_dir))
        .await
        .map_err(|e| e.to_string())?
}

fn stop(install: &Path) -> Result<(), String> {
    let host = crate::moka_launch::System::default();
    if !host.running() {
        return Ok(());
    }
    std::fs::create_dir_all(logs(install)).map_err(|e| e.to_string())?;
    std::fs::write(stopped_marker(install), b"").map_err(|e| e.to_string())?;
    let wait = |ticks: u32| {
        (0..ticks).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(500));
            !host.running()
        })
    };
    taskkill(false);
    if wait(16) {
        return Ok(());
    }
    taskkill(true);
    if wait(4) { Ok(()) } else { Err("The game did not close.".into()) }
}

#[cfg(test)]
mod tests {
    #[test]
    fn zip_path_is_the_path_larp_zip_logs_prints() {
        let out = "in the zip: logs/play.log\nLogs zipped (12 KB, Windows username stripped): C:\\Games\\Moka-0.1\\logs\\larp-logs-1.zip\n";
        assert_eq!(zip_path(out).as_deref(), Some("C:\\Games\\Moka-0.1\\logs\\larp-logs-1.zip"));
        assert_eq!(zip_path("No log files found yet.\n"), None);
    }

    use super::*;

    #[test]
    fn exit_line_is_read_as_windows_shows_it() {
        assert_eq!(parse_exit("larp: x\nexit 0\n"), Some(0));
        assert_eq!(parse_exit("exit -1073741819\r\n"), Some(0xC000_0005));
        assert_eq!(parse_exit("game: y\nlog: z\n"), None);
    }

    #[test]
    fn a_clean_exit_is_no_crash() {
        assert_eq!(classify(0, "ERROR something"), None);
    }

    #[test]
    fn log_evidence_comes_before_the_code() {
        let gpu = classify(ACCESS, "INFO a\nERROR larp_gpu::device: device removed\n").unwrap();
        assert_eq!((gpu.id, gpu.likely), ("gpu", true));
        assert_eq!(gpu.error.as_deref(), Some("larp_gpu::device: device removed"));
        assert_eq!(classify(1, "windows commit limit reached").unwrap().id, "memory");
        assert_eq!(classify(101, "thread 'main' panicked at x.rs:1:1:\nboom").unwrap().id, "panic");
    }

    #[test]
    fn access_violation_in_frame_generation_is_named() {
        let c = classify(ACCESS, "fault in sl.interposer.dll+0x1234").unwrap();
        assert_eq!((c.id, c.module.as_deref()), ("frameGen", Some("sl.interposer.dll")));
        let plain = classify(ACCESS, "").unwrap();
        assert_eq!((plain.id, plain.likely, plain.module), ("access", false, None));
    }

    #[test]
    fn codes_without_evidence_and_the_report_step() {
        assert_eq!(classify(0xC000_001D, "").unwrap().id, "instruction");
        assert_eq!(classify(0x4E4F_4350, "").unwrap().id, "instruction");
        assert_eq!(classify(0xC000_0409, "").unwrap().id, "stack");
        let u = classify(7, "").unwrap();
        assert_eq!(u.id, "unknown");
        assert_eq!(u.steps.last(), Some(&"report"));
    }

    struct Still(bool);
    impl Host for Still {
        fn running(&self) -> bool {
            self.0
        }
        fn spawn(&mut self, _: &crate::moka_launch::Plan) -> anyhow::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn status_reads_the_last_run_and_respects_stop() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("logs")).unwrap();
        std::fs::write(dir.path().join("logs/moka-launch.log"), "exit -1073741819\n").unwrap();
        assert!(status(dir.path(), &Still(true)).crash.is_none());
        let crash = status(dir.path(), &Still(false)).crash.unwrap();
        assert_eq!(crash.id, "access");
        assert!(crash.run > 0);
        std::fs::write(stopped_marker(dir.path()), b"").unwrap();
        assert!(status(dir.path(), &Still(false)).crash.is_none());
        forget_stop(dir.path());
        assert!(status(dir.path(), &Still(false)).crash.is_some());
    }
}
