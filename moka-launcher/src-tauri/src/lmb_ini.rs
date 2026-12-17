// Moka: line-based read/write for LMB's options.ini and settings.ini.
// Lines the launcher does not change are written back byte for byte.
use anyhow::{Context, Result};
use std::fs;
use std::io::Write;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IniDoc {
    lines: Vec<String>,
    newline: &'static str,
    trailing_newline: bool,
}

pub fn parse(text: &str) -> IniDoc {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let trailing_newline = text.is_empty() || text.ends_with('\n');
    let lines = text
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line).to_owned())
        .collect::<Vec<_>>();
    let mut lines = lines;
    if trailing_newline {
        lines.pop();
    }
    IniDoc { lines, newline, trailing_newline }
}

pub fn read(path: &Path) -> Result<IniDoc> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(parse(&text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(parse("")),
        Err(error) => Err(error).with_context(|| format!("Reading {}", path.display())),
    }
}

pub fn write(path: &Path, doc: &IniDoc) -> Result<()> {
    let parent = path.parent().context("Destination has no parent directory")?;
    fs::create_dir_all(parent).with_context(|| format!("Creating {}", parent.display()))?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(doc.render().as_bytes())?;
    file.as_file().sync_all()?;
    file.persist(path)
        .map_err(|error| error.error)
        .with_context(|| format!("Writing {}", path.display()))?;
    Ok(())
}

fn header(line: &str) -> Option<&str> {
    let line = line.trim();
    line.strip_prefix('[')?.strip_suffix(']').map(str::trim)
}

fn key_value(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim_start();
    if trimmed.starts_with(';') || trimmed.starts_with('#') {
        return None;
    }
    let (key, value) = trimmed.split_once('=')?;
    Some((key.trim(), value.trim()))
}

impl IniDoc {
    /// Line range of a section's body: `None` is the part before the first header.
    fn section_range(&self, section: Option<&str>) -> Option<(usize, usize)> {
        let mut start = match section {
            None => Some(0),
            Some(_) => None,
        };
        for (i, line) in self.lines.iter().enumerate() {
            if let Some(name) = header(line) {
                if let Some(begin) = start {
                    return Some((begin, i));
                }
                if Some(name) == section {
                    start = Some(i + 1);
                }
            }
        }
        start.map(|begin| (begin, self.lines.len()))
    }

    fn find(&self, section: Option<&str>, key: &str) -> Option<usize> {
        let (begin, end) = self.section_range(section)?;
        (begin..end).find(|&i| key_value(&self.lines[i]).is_some_and(|(k, _)| k == key))
    }

    pub fn get(&self, section: Option<&str>, key: &str) -> Option<&str> {
        let i = self.find(section, key)?;
        key_value(&self.lines[i]).map(|(_, value)| value)
    }

    /// All keys of a section, in file order.
    pub fn entries(&self, section: Option<&str>) -> Vec<(String, String)> {
        let Some((begin, end)) = self.section_range(section) else {
            return Vec::new();
        };
        self.lines[begin..end]
            .iter()
            .filter_map(|line| key_value(line))
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect()
    }

    pub fn set(&mut self, section: Option<&str>, key: &str, value: Option<&str>) {
        match (self.find(section, key), value) {
            (Some(i), Some(value)) => {
                let indent = self.lines[i].len() - self.lines[i].trim_start().len();
                self.lines[i] = format!("{}{key} = {value}", &self.lines[i][..indent]);
            }
            (Some(i), None) => {
                self.lines.remove(i);
            }
            (None, None) => {}
            (None, Some(value)) => {
                let line = format!("{key} = {value}");
                match self.section_range(section) {
                    Some((begin, end)) => {
                        let at = (begin..end)
                            .rev()
                            .find(|&i| !self.lines[i].trim().is_empty())
                            .map_or(begin, |i| i + 1);
                        self.lines.insert(at, line);
                    }
                    None => {
                        let name = section.expect("the top part always exists");
                        if self.lines.last().is_some_and(|last| !last.trim().is_empty()) {
                            self.lines.push(String::new());
                        }
                        self.lines.push(format!("[{name}]"));
                        self.lines.push(line);
                    }
                }
                self.trailing_newline = true;
            }
        }
    }

    pub fn render(&self) -> String {
        let mut out = self.lines.join(self.newline);
        if self.trailing_newline && !self.lines.is_empty() {
            out.push_str(self.newline);
        }
        out
    }
}

pub type Values = std::collections::BTreeMap<String, String>;

/// The settings.ini part of the generated schema: key, section and listed values.
#[derive(serde::Deserialize)]
struct SchemaEntry {
    key: String,
    file: String,
    section: Option<String>,
    values: Option<Vec<String>>,
    range: Option<(f64, f64)>,
}

fn settings_schema() -> Vec<SchemaEntry> {
    let all: Vec<SchemaEntry> =
        serde_json::from_str(include_str!("../../src/settings-schema.json")).expect("valid schema");
    all.into_iter().filter(|e| e.file == "settings").collect()
}

/// Every key of every section; settings.ini keys are unique across its sections.
pub fn values(doc: &IniDoc) -> Values {
    let mut out: Values = doc.entries(None).into_iter().collect();
    for name in doc.lines.iter().filter_map(|line| header(line)) {
        out.extend(doc.entries(Some(name)));
    }
    out
}

/// settings.ini keys with their sections, in the template's order.
pub fn settings_layout() -> Vec<(String, String)> {
    settings_schema()
        .into_iter()
        .filter_map(|e| e.section.map(|section| (e.key, section)))
        .collect()
}

/// The settings.ini section the schema gives a key.
pub fn settings_section(key: &str) -> Option<String> {
    settings_schema().into_iter().find(|e| e.key == key).and_then(|e| e.section)
}

pub fn load_settings(path: &Path) -> Result<Values> {
    Ok(values(&read(path)?))
}

/// Checks every change against the schema first: nothing is written if one is wrong.
pub fn save_settings(path: &Path, changes: &Values) -> Result<Values> {
    let schema = settings_schema();
    let mut doc = read(path)?;
    let before = doc.clone();
    for (key, value) in changes {
        let entry = schema
            .iter()
            .find(|e| &e.key == key)
            .with_context(|| format!("Unknown setting {key}"))?;
        if let Some(list) = &entry.values {
            anyhow::ensure!(list.iter().any(|v| v == value), "Invalid value for {key}: {value}");
        }
        if let Some((low, high)) = entry.range {
            let ok = value == "default"
                || value.parse::<f64>().is_ok_and(|n| (low..=high).contains(&n));
            anyhow::ensure!(ok, "{key} must be default or {low} to {high}: {value}");
        }
        doc.set(entry.section.as_deref(), key, Some(value));
    }
    if doc != before {
        write(path, &doc)?;
    }
    Ok(values(&doc))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "; header comment\nweird line without equals\ntop = 1\n\n[picture]\n; Frame-rate cap.\nframe_rate = 30\nunknown_key = keep me\n\n[layer]\npipeline_cache_dir = default\n";

    #[test]
    fn keeps_unknown_lines() {
        let mut doc = parse(SAMPLE);
        doc.set(Some("picture"), "frame_rate", Some("60"));
        let out = doc.render();
        assert!(out.contains("weird line without equals\n"));
        assert!(out.contains("unknown_key = keep me\n"));
        assert_eq!(doc.get(Some("picture"), "unknown_key"), Some("keep me"));
    }

    #[test]
    fn keeps_comments_and_order() {
        let mut doc = parse(SAMPLE);
        doc.set(Some("picture"), "frame_rate", Some("60"));
        assert_eq!(doc.render(), SAMPLE.replace("frame_rate = 30", "frame_rate = 60"));
    }

    #[test]
    fn replaces_existing_value() {
        let mut doc = parse(SAMPLE);
        assert_eq!(doc.get(Some("picture"), "frame_rate"), Some("30"));
        assert_eq!(doc.get(None, "top"), Some("1"));
        doc.set(None, "top", Some("2"));
        assert_eq!(doc.get(None, "top"), Some("2"));
        assert_eq!(doc.get(Some("layer"), "top"), None);
    }

    #[test]
    fn appends_missing_key_to_section() {
        let mut doc = parse(SAMPLE);
        doc.set(Some("picture"), "reflex", Some("boost"));
        let out = doc.render();
        assert!(out.contains("unknown_key = keep me\nreflex = boost\n\n[layer]"), "{out}");
        doc.set(Some("new"), "x", Some("y"));
        assert!(doc.render().ends_with("[new]\nx = y\n"), "{}", doc.render());
        let mut flat = parse("a = 1\n");
        flat.set(None, "b", Some("2"));
        assert_eq!(flat.render(), "a = 1\nb = 2\n");
    }

    #[test]
    fn none_removes_key() {
        let mut doc = parse("reflex2 = ngx\nframe_warp = on\nhdr = off\n");
        doc.set(None, "frame_warp", None);
        assert_eq!(doc.render(), "reflex2 = ngx\nhdr = off\n");
        doc.set(None, "missing", None);
        assert_eq!(doc.render(), "reflex2 = ngx\nhdr = off\n");
    }

    #[test]
    fn keeps_crlf() {
        let mut doc = parse("a = 1\r\nb = 2\r\n");
        doc.set(None, "b", Some("3"));
        doc.set(None, "c", Some("4"));
        assert_eq!(doc.render(), "a = 1\r\nb = 3\r\nc = 4\r\n");
    }

    #[test]
    fn no_bom_written() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("options.ini");
        std::fs::write(&path, "\u{feff}a = 1\n").unwrap();
        let mut doc = read(&path).unwrap();
        assert_eq!(doc.get(None, "a"), Some("1"));
        doc.set(None, "a", Some("2"));
        write(&path, &doc).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"a = 2\n");
    }

    #[test]
    fn missing_file_reads_empty() {
        let dir = tempfile::tempdir().unwrap();
        let doc = read(&dir.path().join("nope.ini")).unwrap();
        assert_eq!(doc.get(None, "a"), None);
    }

    #[test]
    fn values_flatten_every_section() {
        let values = values(&parse(SAMPLE));
        assert_eq!(values.get("frame_rate").map(String::as_str), Some("30"));
        assert_eq!(values.get("pipeline_cache_dir").map(String::as_str), Some("default"));
    }

    #[test]
    fn save_puts_new_key_in_its_schema_section() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.ini");
        std::fs::write(&path, "[picture]\nframe_rate = 30\n").unwrap();
        let changes = [("reflex".to_owned(), "boost".to_owned()), ("lod_scale".to_owned(), "1.5".to_owned())].into();
        let saved = save_settings(&path, &changes).unwrap();
        assert_eq!(saved.get("reflex").map(String::as_str), Some("boost"));
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, "[picture]\nframe_rate = 30\nreflex = boost\n\n[untested]\nlod_scale = 1.5\n");
    }

    #[test]
    fn save_rejects_unknown_key_and_bad_value() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.ini");
        let bad_key = [("zz_nope".to_owned(), "1".to_owned())].into();
        assert!(save_settings(&path, &bad_key).is_err());
        let bad_value = [("upscaler_mode".to_owned(), "silly".to_owned())].into();
        assert!(save_settings(&path, &bad_value).is_err());
        let out_of_range = [("gamma".to_owned(), "31".to_owned())].into();
        assert!(save_settings(&path, &out_of_range).is_err());
        assert!(!path.exists());
    }
}
