// SPDX-License-Identifier: GPL-3.0-or-later
// A Moka shortcut on the user's Desktop (made through Windows' own shell object, so a OneDrive-moved
// Desktop is found too).

/// The launcher's path comes in through the environment, so no quote in it can end the script early.
const SCRIPT: &str = "$d = [Environment]::GetFolderPath('Desktop'); \
$p = Join-Path $d 'Moka.lnk'; \
$s = (New-Object -ComObject WScript.Shell).CreateShortcut($p); \
$s.TargetPath = $env:MOKA_EXE; \
$s.WorkingDirectory = Split-Path $env:MOKA_EXE; \
$s.IconLocation = $env:MOKA_EXE; \
$s.Description = 'Moka'; \
$s.Save(); \
Write-Output $p";

/// Makes (or renews) `Moka.lnk` on the Desktop and returns its path.
#[tauri::command]
pub async fn moka_desktop_shortcut() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(make).await.map_err(|e| e.to_string())?
}

fn make() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut command = std::process::Command::new("powershell.exe");
    command.args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT]).env("MOKA_EXE", &exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let out = command.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if path.is_empty() { Err("no shortcut path came back".into()) } else { Ok(path) }
}

#[cfg(test)]
mod tests {
    use super::SCRIPT;

    #[test]
    fn script_takes_the_exe_from_the_environment_not_from_text() {
        assert!(SCRIPT.contains("$env:MOKA_EXE"));
        assert!(!SCRIPT.contains(":\\"), "no literal path in the script");
    }
}
