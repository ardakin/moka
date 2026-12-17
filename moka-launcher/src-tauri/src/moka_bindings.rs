// SPDX-License-Identifier: GPL-3.0-or-later
// bindings.ini, the engine's mouse and keyboard keys (read when the game starts), for the Keybinds
// page. Lines are edited in place: comments, order and every line the page does not show are kept,
// as LMB's own Controls tab keeps them (packaging/frontier-launcher/bin/launcher.ps1).
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Serialize;

/// "Axis  INPUT_X" and "axis INPUT_X" are one key: single spaces, as written.
fn norm(key: &str) -> String {
    key.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn split(line: &str) -> Option<(String, &str)> {
    let body = line.split('#').next().unwrap_or("").trim();
    let (k, v) = body.split_once('=')?;
    let k = norm(k);
    (!k.is_empty()).then(|| (k, v.trim()))
}

/// Every key=value line, keyed in lower case (the engine ignores case). A key on several lines keeps
/// all their keys, joined, as the engine reads them.
pub fn read(text: &str) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    for line in text.lines() {
        if let Some((k, v)) = split(line) {
            out.entry(k.to_ascii_lowercase())
                .and_modify(|old| {
                    old.push_str(", ");
                    old.push_str(v);
                })
                .or_insert_with(|| v.to_owned());
        }
    }
    out
}

/// Sets each (key, value): the first line of a key takes the value (its trailing comment kept), later
/// lines of it go; a key with no line is added at the end. Empty value: the key's lines go.
pub fn set(text: &str, lines: &[(String, String)]) -> String {
    let wanted: BTreeMap<String, (&str, &str)> =
        lines.iter().map(|(k, v)| (norm(k).to_ascii_lowercase(), (k.as_str(), v.as_str()))).collect();
    let mut seen = std::collections::BTreeSet::new();
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let Some((k, _)) = split(line) else {
            out.push(line.to_owned());
            continue;
        };
        let lower = k.to_ascii_lowercase();
        let Some((_, value)) = wanted.get(&lower) else {
            out.push(line.to_owned());
            continue;
        };
        if !seen.insert(lower) || value.is_empty() {
            continue;
        }
        let comment = line.find('#').map(|at| format!("  {}", &line[at..])).unwrap_or_default();
        out.push(format!("{k} = {value}{comment}"));
    }
    for (lower, (key, value)) in &wanted {
        if !seen.contains(lower) && !value.is_empty() {
            out.push(format!("{} = {value}", norm(key)));
        }
    }
    let mut joined = out.join(newline);
    joined.push_str(newline);
    joined
}

fn file(install: &Path) -> PathBuf {
    install.join("bindings.ini")
}

#[derive(Serialize)]
pub struct Bindings {
    pub values: BTreeMap<String, String>,
    /// bin\presets\default.ini: what Reset puts back.
    pub defaults: BTreeMap<String, String>,
}

#[tauri::command]
pub fn moka_bindings_get(install_dir: PathBuf) -> Result<Bindings, String> {
    let text = std::fs::read_to_string(file(&install_dir)).unwrap_or_default();
    let defaults = std::fs::read_to_string(install_dir.join("bin").join("presets").join("default.ini")).unwrap_or_default();
    Ok(Bindings { values: read(&text), defaults: read(&defaults) })
}

/// Writes the lines; the first write keeps the old file as bindings.ini.bak.
#[tauri::command]
pub fn moka_bindings_set(install_dir: PathBuf, lines: Vec<(String, String)>) -> Result<Bindings, String> {
    let path = file(&install_dir);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let backup = install_dir.join("bindings.ini.bak");
    if path.exists() && !backup.exists() {
        std::fs::copy(&path, &backup).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, set(&text, &lines)).map_err(|e| e.to_string())?;
    moka_bindings_get(install_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INI: &str = "# Scheme = default\nSensitivity = 1.000\nRT = Mouse1\nA = Space, Enter  # jump\nA = J\nAxis  INPUT_VEH_FLY_PITCH_UD = Num5, Num8\nINPUT_DIVE = none, Ctrl\n";

    fn pair(k: &str, v: &str) -> (String, String) {
        (k.into(), v.into())
    }

    #[test]
    fn read_joins_repeated_keys_and_ignores_case_and_comments() {
        let b = read(INI);
        assert_eq!(b["a"], "Space, Enter, J");
        assert_eq!(b["rt"], "Mouse1");
        assert_eq!(b["axis input_veh_fly_pitch_ud"], "Num5, Num8");
        assert!(!b.contains_key("# scheme"));
    }

    #[test]
    fn set_edits_in_place_and_keeps_everything_else() {
        let out = set(INI, &[pair("a", "Space"), pair("RT", "Mouse1, F")]);
        assert_eq!(
            out,
            "# Scheme = default\nSensitivity = 1.000\nRT = Mouse1, F\nA = Space  # jump\nAxis  INPUT_VEH_FLY_PITCH_UD = Num5, Num8\nINPUT_DIVE = none, Ctrl\n"
        );
    }

    #[test]
    fn set_adds_missing_keys_and_drops_emptied_ones() {
        let out = set(INI, &[pair("LookUp", "Up"), pair("INPUT_DIVE", "")]);
        assert!(out.ends_with("LookUp = Up\n"));
        assert!(!out.contains("INPUT_DIVE"));
    }

    #[test]
    fn set_keeps_crlf_files_crlf() {
        assert_eq!(set("RT = Mouse1\r\n", &[pair("RT", "Q")]), "RT = Q\r\n");
    }

    #[test]
    fn first_write_keeps_a_backup() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("bindings.ini"), "RT = Mouse1\n").unwrap();
        moka_bindings_set(dir.path().into(), vec![pair("RT", "Q")]).unwrap();
        moka_bindings_set(dir.path().into(), vec![pair("RT", "E")]).unwrap();
        assert_eq!(std::fs::read_to_string(dir.path().join("bindings.ini.bak")).unwrap(), "RT = Mouse1\n");
        assert_eq!(std::fs::read_to_string(dir.path().join("bindings.ini")).unwrap(), "RT = E\n");
    }
}
