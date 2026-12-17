// Moka: prepare shaders before play with the engine's own `larp precompile`,
// into the shared cache launch.ps1 gives the game (%LOCALAPPDATA%\larp-epoch3-frontier\cache-v06).
use anyhow::Result;
use serde::Serialize;
use std::path::{Path, PathBuf};

use crate::moka_launch::Plan;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Full,
    Essential,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Progress {
    pub done: u64,
    pub total: u64,
}

/// The cache folder launch.ps1 (tracks.ps1 Get-SharedCache) gives the game.
pub fn shared_cache(local_app_data: &Path) -> PathBuf {
    local_app_data.join("larp-epoch3-frontier").join("cache-v06")
}

/// Same reading as launch.ps1 Parse-CpuVariantOutput.
pub fn parse_cpu_variant(output: &str, exit_code: i32) -> &'static str {
    if exit_code != 0 {
        return "x86-64-v3";
    }
    output
        .lines()
        .map(|line| line.trim().to_ascii_lowercase())
        .find_map(|line| ["znver5", "alderlake", "x86-64-v3"].into_iter().find(|v| *v == line))
        .unwrap_or("x86-64-v3")
}

/// Same choice as launch.ps1 Resolve-CpuBinary for the variants Moka ships.
pub fn pick_exe(bin: &Path, variant: &str) -> PathBuf {
    let zen5 = bin.join("larp-znver5.exe");
    if variant == "znver5" && zen5.is_file() {
        return zen5;
    }
    bin.join("larp.exe")
}

pub fn shaders_plan(install: &Path, exe: &Path, cache: &Path, tier: Tier) -> Plan {
    let tier = match tier {
        Tier::Full => "full",
        Tier::Essential => "essential",
    };
    Plan {
        program: exe.display().to_string(),
        args: vec![
            "precompile".into(),
            "--cache-dir".into(),
            cache.display().to_string(),
            "--tier".into(),
            tier.into(),
        ],
        cwd: install.join("bin"),
        env: Vec::new(),
    }
}

/// "precompile: 1200/5400 compiled, 3 made, 0 faulty, 812.4/s"
pub fn parse_progress(line: &str) -> Option<Progress> {
    let rest = line.split("precompile: ").nth(1)?;
    let (counts, tail) = rest.split_once(' ')?;
    if !tail.starts_with("compiled") {
        return None;
    }
    let (done, total) = counts.split_once('/')?;
    let (done, total) = (done.parse().ok()?, total.parse().ok()?);
    (total > 0 && done <= total).then_some(Progress { done, total })
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ShaderEvent {
    Progress { done: u64, total: u64 },
    Line { text: String },
    Finished { ok: bool, message: String },
}

fn variant(bin: &Path) -> &'static str {
    let mut command = std::process::Command::new(bin.join("larp.exe"));
    command.arg("cpu-variant").env("LARP_NO_MESSAGEBOX", "1");
    quiet(&mut command);
    match command.output() {
        Ok(out) => parse_cpu_variant(&String::from_utf8_lossy(&out.stdout), out.status.code().unwrap_or(1)),
        Err(_) => "x86-64-v3",
    }
}

fn quiet(command: &mut std::process::Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
}

/// Runs `larp precompile` and reports each progress line as a "moka-shaders" event.
#[tauri::command]
pub fn moka_prepare_shaders(app: tauri::AppHandle, install_dir: PathBuf, tier: Tier) -> std::result::Result<(), String> {
    use std::io::BufRead;
    use tauri::Emitter;
    let start = || -> Result<std::process::Child> {
        let install = crate::moka_install::inspect_install(&install_dir)?;
        anyhow::ensure!(!crate::moka_launch::Host::running(&crate::moka_launch::System::default()), "The game is running: close it first");
        let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).ok_or_else(|| anyhow::anyhow!("LOCALAPPDATA is not set"))?;
        let exe = pick_exe(&install.bin, variant(&install.bin));
        let plan = shaders_plan(&install_dir, &exe, &shared_cache(&local), tier);
        let mut command = std::process::Command::new(&plan.program);
        command
            .args(&plan.args)
            .current_dir(&plan.cwd)
            .env("LARP_NO_MESSAGEBOX", "1")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null());
        quiet(&mut command);
        Ok(command.spawn()?)
    };
    let mut child = start().map_err(|error| format!("{error:#}"))?;
    let stdout = child.stdout.take().expect("piped");
    std::thread::spawn(move || {
        for line in std::io::BufReader::new(stdout).lines().map_while(std::result::Result::ok) {
            let event = match parse_progress(&line) {
                Some(Progress { done, total }) => ShaderEvent::Progress { done, total },
                None if line.contains("precompile: ") => ShaderEvent::Line { text: line },
                None => continue,
            };
            let _ = app.emit("moka-shaders", event);
        }
        let (ok, message) = match child.wait() {
            Ok(status) if status.success() => (true, "Shaders ready".to_owned()),
            Ok(status) => (false, format!("larp precompile ended with {status}")),
            Err(error) => (false, error.to_string()),
        };
        let _ = app.emit("moka-shaders", ShaderEvent::Finished { ok, message });
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shaders_plan_uses_precompile_subcommand() {
        let install = Path::new(r"C:\Oyunlar\Moka Test");
        let exe = install.join("bin").join("larp-znver5.exe");
        let cache = Path::new(r"C:\Users\a\AppData\Local\larp-epoch3-frontier\cache-v06");
        let plan = shaders_plan(install, &exe, cache, Tier::Essential);
        assert_eq!(plan.program, r"C:\Oyunlar\Moka Test\bin\larp-znver5.exe");
        assert_eq!(
            plan.args,
            ["precompile", "--cache-dir", r"C:\Users\a\AppData\Local\larp-epoch3-frontier\cache-v06", "--tier", "essential"]
        );
        assert_eq!(plan.cwd, install.join("bin"));
        assert_eq!(shaders_plan(install, &exe, cache, Tier::Full).args[4], "full");
    }

    #[test]
    fn picks_znver5_on_zen5() {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path();
        std::fs::write(bin.join("larp.exe"), b"").unwrap();
        assert_eq!(pick_exe(bin, "znver5"), bin.join("larp.exe"), "no znver5 exe: universal");
        std::fs::write(bin.join("larp-znver5.exe"), b"").unwrap();
        assert_eq!(pick_exe(bin, "znver5"), bin.join("larp-znver5.exe"));
        assert_eq!(pick_exe(bin, "x86-64-v3"), bin.join("larp.exe"));
        assert_eq!(pick_exe(bin, "alderlake"), bin.join("larp.exe"));
        assert_eq!(parse_cpu_variant("INFO larp: allocator\r\nZNVER5\r\n", 0), "znver5");
        assert_eq!(parse_cpu_variant("znver5\n", 1), "x86-64-v3");
        assert_eq!(parse_cpu_variant("", 0), "x86-64-v3");
    }

    #[test]
    fn parse_progress_reads_pc_lines() {
        assert_eq!(
            // Captured from a real run (LMB 0.6.3 larp-znver5.exe, --tier essential --limit 300).
            parse_progress("precompile: 180/300 compiled, 180 made, 0 faulty, 89.7/s"),
            Some(Progress { done: 180, total: 300 })
        );
        assert_eq!(
            parse_progress("2026-12-17T12:30:19Z  INFO precompile: 5400/5400 compiled, 9 made, 1 faulty, 0.0/s\r"),
            Some(Progress { done: 5400, total: 5400 })
        );
    }

    #[test]
    fn ignores_other_lines() {
        assert_eq!(parse_progress("@pc done 42 1"), None);
        assert_eq!(parse_progress("precompile: workers finished 12 records in 1.00 s"), None);
        assert_eq!(parse_progress("precompile: 12/0 compiled"), None);
        assert_eq!(parse_progress("precompile: compiled=5 made=1 skipped_warm=0"), None);
    }

    #[test]
    fn cache_is_the_shared_one() {
        assert_eq!(
            shared_cache(Path::new(r"C:\Users\a\AppData\Local")),
            Path::new(r"C:\Users\a\AppData\Local\larp-epoch3-frontier\cache-v06")
        );
    }
}
