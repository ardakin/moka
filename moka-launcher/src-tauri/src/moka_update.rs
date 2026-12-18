// SPDX-License-Identifier: GPL-3.0-or-later
// "Check for updates": asks GitHub for Moka's latest release. Only when the user presses the button,
// and nothing about the user or the PC is sent (the request is a plain GET with a generic client name).
use serde::Serialize;

const LATEST: &str = "https://api.github.com/repos/ardakin/moka/releases/latest";
const REPO_URL: &str = "https://github.com/ardakin/moka";

/// A 404 means no release is published yet: that is an answer ('{}'), not an error.
const SCRIPT: &str = "$ProgressPreference = 'SilentlyContinue'; \
try { (Invoke-WebRequest -UseBasicParsing -TimeoutSec 15 -Headers @{'User-Agent'='moka-launcher'} -Uri $env:MOKA_URL).Content } \
catch { \
  $r = $_.Exception.Response; \
  if ($r -and [int]$r.StatusCode -eq 404) { '{}' } \
  elseif ($r) { [Console]::Error.WriteLine('GitHub answered HTTP ' + [int]$r.StatusCode + ' (too many checks from this network? try again later)'); exit 1 } \
  else { [Console]::Error.WriteLine('could not reach GitHub'); exit 1 } \
}";

#[derive(Debug, PartialEq, Serialize)]
pub struct Update {
    pub current: String,
    /// The latest release's tag, or None when no release is published.
    pub latest: Option<String>,
    pub url: Option<String>,
    pub newer: bool,
}

/// The numbers of a version tag: "v0.2.1" -> [0, 2, 1]. A suffix such as "-rc1" is dropped.
fn numbers(tag: &str) -> Vec<u64> {
    let core = tag.trim().trim_start_matches(['v', 'V']).split(['-', '+']).next().unwrap_or("");
    core.split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

/// True when `tag` is a later version than `current`. A pre-release of the same numbers (`0.2.0-rc1`
/// against `0.2.0`) is not later.
pub fn is_newer(tag: &str, current: &str) -> bool {
    let (mut a, mut b) = (numbers(tag), numbers(current));
    let len = a.len().max(b.len());
    a.resize(len, 0);
    b.resize(len, 0);
    a > b
}

/// The tag and page of a release from GitHub's JSON; None for `{}` or anything else.
pub fn parse_release(json: &str) -> Option<(String, String)> {
    let v: serde_json::Value = serde_json::from_str(json.trim_start_matches('\u{feff}')).ok()?;
    let tag = v.get("tag_name")?.as_str()?.to_owned();
    let url = v.get("html_url").and_then(|u| u.as_str()).filter(|u| u.starts_with(REPO_URL)).unwrap_or(REPO_URL).to_owned();
    Some((tag, url))
}

pub fn answer(json: &str, current: &str) -> Update {
    match parse_release(json) {
        Some((tag, url)) => Update { newer: is_newer(&tag, current), current: current.into(), latest: Some(tag), url: Some(url) },
        None => Update { current: current.into(), latest: None, url: None, newer: false },
    }
}

#[tauri::command]
pub async fn moka_update_check() -> Result<Update, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let mut command = std::process::Command::new("powershell.exe");
        command.args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT]).env("MOKA_URL", LATEST);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000);
        }
        let out = command.output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            return Err(err.lines().next().unwrap_or("could not reach GitHub").trim().to_string());
        }
        Ok(answer(&String::from_utf8_lossy(&out.stdout), env!("CARGO_PKG_VERSION")))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Opens a page of Moka's own repository in the browser. Nothing else is opened.
#[tauri::command]
pub fn moka_open_release(url: String) -> Result<(), String> {
    if url != REPO_URL && !url.starts_with(&format!("{REPO_URL}/")) {
        return Err("only Moka's own GitHub pages open from here".into());
    }
    std::process::Command::new("explorer.exe").arg(&url).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn later_numbers_are_newer() {
        assert!(is_newer("v0.2.0", "0.1.0"));
        assert!(is_newer("0.1.1", "0.1.0"));
        assert!(is_newer("v1.0", "0.9.9"));
        assert!(is_newer("v0.10.0", "0.9.0"), "numbers compare as numbers, not as text");
    }

    #[test]
    fn same_or_earlier_is_not_newer() {
        assert!(!is_newer("v0.1.0", "0.1.0"));
        assert!(!is_newer("v0.1", "0.1.0"), "a missing part counts as 0");
        assert!(!is_newer("v0.0.9", "0.1.0"));
    }

    #[test]
    fn pre_release_of_the_same_numbers_is_not_newer() {
        assert!(!is_newer("v0.2.0-rc1", "0.2.0"));
        assert!(is_newer("v0.2.0-rc1", "0.1.0"));
    }

    #[test]
    fn no_release_is_an_answer_not_an_error() {
        assert_eq!(answer("{}", "0.1.0"), Update { current: "0.1.0".into(), latest: None, url: None, newer: false });
    }

    #[test]
    fn release_json_gives_tag_and_page() {
        let json = "\u{feff}{\"tag_name\":\"v0.2.0\",\"html_url\":\"https://github.com/ardakin/moka/releases/tag/v0.2.0\",\"prerelease\":false}";
        let u = answer(json, "0.1.0");
        assert_eq!((u.latest.as_deref(), u.newer), (Some("v0.2.0"), true));
        assert_eq!(u.url.as_deref(), Some("https://github.com/ardakin/moka/releases/tag/v0.2.0"));
    }

    #[test]
    fn a_page_outside_moka_is_replaced_by_the_repository() {
        let json = "{\"tag_name\":\"v0.2.0\",\"html_url\":\"https://evil.example/x\"}";
        assert_eq!(answer(json, "0.1.0").url.as_deref(), Some(REPO_URL));
    }

    #[test]
    fn only_moka_pages_open() {
        assert!(moka_open_release("https://evil.example/".into()).is_err());
        assert!(moka_open_release("https://github.com/ardakin/moka-evil".into()).is_err());
        assert!(moka_open_release("file:///C:/Windows/notepad.exe".into()).is_err());
    }

    #[test]
    fn script_takes_the_address_from_the_environment() {
        assert!(SCRIPT.contains("$env:MOKA_URL"));
    }
}
