// Moka: the Custom profile and non-destructive presets.
// A preset is only tried on top: Custom is never changed by a preset unless the
// person confirms "Copy to Custom". `None` means the key is not written (engine default).
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::lmb_ini;

pub type Map = BTreeMap<String, Option<String>>;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Values {
    /// options.ini keys (read by launch.ps1).
    pub options: Map,
    /// settings.ini keys; the section comes from the schema when written.
    pub settings: Map,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "name", rename_all = "lowercase")]
pub enum Active {
    Custom,
    Preset(String),
    Saved(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "file", content = "key", rename_all = "lowercase")]
pub enum SettingKey {
    Options(String),
    Settings(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum EditOutcome {
    Applied,
    NeedsChoice,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Store {
    pub custom: Values,
    pub saved: BTreeMap<String, Values>,
    pub active: Active,
    /// What Moka last wrote; a file value that differs was changed in game (F10).
    #[serde(default)]
    pub applied: Option<Values>,
    /// The profile `applied` was written for: in-game changes go back to it, not to
    /// whatever profile is active now.
    #[serde(default)]
    pub applied_for: Option<Active>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Preset {
    pub id: String,
    pub title: String,
    pub note: String,
    pub values: Values,
}

pub type Presets = Vec<Preset>;

/// The Moka defaults put into a new Custom profile.
fn moka_defaults(values: &mut Values) {
    values.options.insert("reflex2".into(), Some("ngx".into()));
    values.options.insert("frame_warp".into(), None);
    values.options.insert("mfg_unlocker".into(), Some("off".into()));
    values.settings.insert("overlay_style".into(), Some("quick".into()));
    // Arda plays as Xbox Series S (8 GB card); passed as -SeriesS, never written to options.ini.
    values.options.entry("_console".into()).or_insert(Some("s".into()));
}

fn values_of(doc: &lmb_ini::IniDoc, sectioned: bool) -> Map {
    let map = if sectioned {
        lmb_ini::values(doc)
    } else {
        doc.entries(None).into_iter().collect()
    };
    map.into_iter().map(|(k, v)| (k, Some(v))).collect()
}

/// The file view of a profile: launcher-only keys (`_console`) dropped, a removed key as None.
fn written(values: &Values) -> Values {
    let keep = |m: &Map| -> Map { m.iter().filter(|(k, _)| !k.starts_with('_')).map(|(k, v)| (k.clone(), v.clone())).collect() };
    Values { options: keep(&values.options), settings: keep(&values.settings) }
}

fn merge(target: &mut Map, disk: &Map, applied: &Map) {
    let keys: std::collections::BTreeSet<&String> = disk.keys().chain(applied.keys()).collect();
    for key in keys {
        let now = disk.get(key).cloned().flatten();
        let wrote = applied.get(key).cloned().flatten();
        let mine = target.get(key).cloned().flatten();
        if now != wrote && mine == wrote {
            target.insert(key.clone(), now);
        }
    }
}

impl Store {
    /// A first store: Custom starts from the person's own files, then the Moka defaults.
    pub fn first(options: &lmb_ini::IniDoc, settings: &lmb_ini::IniDoc) -> Store {
        let layout = lmb_ini::settings_layout();
        let mut custom = Values {
            options: values_of(options, false),
            // Keys outside the schema (e.g. ray_reconstruction from an older LMB) stay in the
            // file untouched; Moka neither shows nor writes them.
            settings: values_of(settings, true)
                .into_iter()
                .filter(|(k, _)| layout.iter().any(|(known, _)| known == k))
                .collect(),
        };
        moka_defaults(&mut custom);
        Store { custom, saved: BTreeMap::new(), active: Active::Custom, applied: None, applied_for: None }
    }

    pub fn active_values(&self, presets: &Presets) -> Values {
        match &self.active {
            Active::Custom => self.custom.clone(),
            Active::Saved(name) => self.saved.get(name).cloned().unwrap_or_else(|| self.custom.clone()),
            Active::Preset(id) => presets
                .iter()
                .find(|p| &p.id == id)
                .map(|p| p.values.clone())
                .unwrap_or_else(|| self.custom.clone()),
        }
    }

    pub fn try_preset(&mut self, id: &str) {
        self.active = Active::Preset(id.to_owned());
    }

    pub fn back_to_custom(&mut self) {
        self.active = Active::Custom;
    }

    pub fn copy_preset_to_custom(&mut self, presets: &Presets, id: &str, confirmed: bool) -> Result<()> {
        ensure!(confirmed, "Copying a preset replaces Custom: confirm first");
        let preset = presets.iter().find(|p| p.id == id).with_context(|| format!("No preset {id}"))?;
        self.custom = preset.values.clone();
        self.active = Active::Custom;
        Ok(())
    }

    pub fn save_as(&mut self, presets: &Presets, name: &str) -> Result<()> {
        let name = name.trim();
        ensure!(!name.is_empty(), "A profile needs a name");
        ensure!(!name.eq_ignore_ascii_case("custom"), "Custom is already a profile");
        ensure!(
            !self.saved.keys().any(|k| k.eq_ignore_ascii_case(name)),
            "A profile named {name} already exists: pick another name"
        );
        let values = self.active_values(presets);
        self.saved.insert(name.to_owned(), values);
        self.active = Active::Saved(name.to_owned());
        Ok(())
    }

    /// Records what Play is about to write, and for which profile.
    pub fn mark_applied(&mut self, wrote: &Values) {
        self.applied = Some(written(wrote));
        self.applied_for = Some(self.active.clone());
    }

    /// Takes changes made in game (the files differ from what Moka last wrote) into the
    /// profile that was written. Three-way: a key is taken only where that profile still
    /// holds the written value, so an edit made in Moka after the session wins. A preset
    /// takes nothing: presets never change. The files then become the new baseline.
    pub fn absorb(&mut self, on_disk: &Values) {
        let (Some(applied), Some(owner)) = (self.applied.clone(), self.applied_for.clone()) else {
            return;
        };
        let disk = written(on_disk);
        let target = match &owner {
            Active::Preset(_) => None,
            Active::Custom => Some(&mut self.custom),
            Active::Saved(name) => self.saved.get_mut(name),
        };
        if let Some(target) = target {
            merge(&mut target.options, &disk.options, &applied.options);
            merge(&mut target.settings, &disk.settings, &applied.settings);
        }
        self.applied = Some(disk);
    }

    /// Edits the active profile. A preset is never edited: the person chooses
    /// save-as or copy-to-Custom first.
    pub fn edit(&mut self, key: SettingKey, value: Option<String>) -> EditOutcome {
        let target = match &self.active {
            Active::Preset(_) => return EditOutcome::NeedsChoice,
            Active::Custom => &mut self.custom,
            Active::Saved(name) => match self.saved.get_mut(name) {
                Some(values) => values,
                None => &mut self.custom,
            },
        };
        match key {
            SettingKey::Options(k) => target.options.insert(k, value),
            SettingKey::Settings(k) => target.settings.insert(k, value),
        };
        EditOutcome::Applied
    }
}

/// Reads LMB's launcher preset format: `launcher.key = v` is options.ini,
/// a bare `key = v` is settings.ini, `launcher.* = default` / `game.* = default`
/// mean every other key keeps the engine default.
pub fn parse_preset(id: &str, text: &str) -> Preset {
    let mut values = Values::default();
    let mut title = id.to_owned();
    let mut note = String::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(comment) = line.strip_prefix(';') {
            // "; Launcher preset 'Series S' (8-12 GB GPUs / max FPS ...)"
            let comment = comment.trim();
            if let Some(rest) = comment.strip_prefix("Launcher preset '") {
                if let Some((name, tail)) = rest.split_once('\'') {
                    title = name.to_owned();
                    note = tail.trim().trim_start_matches('(').trim_end_matches(')').to_owned();
                }
            }
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        let (key, value) = (key.trim(), value.trim());
        if key.ends_with(".*") {
            continue;
        }
        let value = (value != "default").then(|| value.to_owned());
        match key.strip_prefix("launcher.") {
            Some(option) => values.options.insert(option.to_owned(), value),
            None => values.settings.insert(key.to_owned(), value),
        };
    }
    Preset { id: id.to_owned(), title, note, values }
}

/// LMB's own presets, shipped in the repo's packaging folder.
pub fn builtin_presets() -> Presets {
    const FILES: &[(&str, &str)] = &[
        ("series-s", include_str!("../../../packaging/frontier-launcher/bin/presets/launcher/Series S.ini")),
        ("series-x", include_str!("../../../packaging/frontier-launcher/bin/presets/launcher/XSX.ini")),
        ("low-end-6gb", include_str!("../../../packaging/frontier-launcher/bin/presets/launcher/Low-End (6 GB).ini")),
        ("ps5-pro", include_str!("../../../packaging/frontier-launcher/bin/presets/launcher/PS5 Pro.ini")),
        ("high-end", include_str!("../../../packaging/frontier-launcher/bin/presets/launcher/High End PC.ini")),
        ("default", include_str!("../../../packaging/frontier-launcher/bin/presets/launcher/Default.ini")),
    ];
    FILES.iter().map(|(id, text)| parse_preset(id, text)).collect()
}

pub fn store_path(install: &Path) -> PathBuf {
    install.join("moka-launcher.json")
}

pub fn load(install: &Path) -> Result<Store> {
    let path = store_path(install);
    match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).with_context(|| format!("Reading {}", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let options = lmb_ini::read(&install.join("options.ini"))?;
            let settings = lmb_ini::read(&install.join("data").join("7952987A").join("settings.ini"))?;
            Ok(Store::first(&options, &settings))
        }
        Err(error) => bail!("Reading {}: {error}", path.display()),
    }
}

pub fn save(install: &Path, store: &Store) -> Result<()> {
    let path = store_path(install);
    let mut file = tempfile::NamedTempFile::new_in(install)?;
    serde_json::to_writer_pretty(&mut file, store)?;
    file.persist(&path).map_err(|e| e.error).with_context(|| format!("Writing {}", path.display()))?;
    Ok(())
}

/// What the profile bar shows: the store, the presets and the values in force.
#[derive(Debug, Clone, Serialize)]
pub struct View {
    pub store: Store,
    pub presets: Presets,
    pub values: Values,
    pub outcome: Option<EditOutcome>,
}

fn change(install: &Path, f: impl FnOnce(&mut Store, &Presets) -> Result<Option<EditOutcome>>) -> Result<View> {
    let presets = builtin_presets();
    let mut store = load(install)?;
    // In-game changes first, into the profile they were made in, before anything switches.
    if store.applied.is_some() {
        store.absorb(&crate::moka_launch::on_disk(install)?);
    }
    let outcome = f(&mut store, &presets)?;
    save(install, &store)?;
    let values = store.active_values(&presets);
    Ok(View { store, presets, values, outcome })
}

fn ipc(result: Result<View>) -> std::result::Result<View, String> {
    result.map_err(|error| format!("{error:#}"))
}

#[tauri::command]
pub fn profiles_get(install_dir: PathBuf) -> std::result::Result<View, String> {
    ipc(change(&install_dir, |_, _| Ok(None)))
}

#[tauri::command]
pub fn profiles_try(install_dir: PathBuf, id: String) -> std::result::Result<View, String> {
    ipc(change(&install_dir, |s, presets| {
        ensure!(presets.iter().any(|p| p.id == id), "No preset {id}");
        s.try_preset(&id);
        Ok(None)
    }))
}

#[tauri::command]
pub fn profiles_back(install_dir: PathBuf) -> std::result::Result<View, String> {
    ipc(change(&install_dir, |s, _| {
        s.back_to_custom();
        Ok(None)
    }))
}

#[tauri::command]
pub fn profiles_copy(install_dir: PathBuf, id: String, confirmed: bool) -> std::result::Result<View, String> {
    ipc(change(&install_dir, |s, presets| s.copy_preset_to_custom(presets, &id, confirmed).map(|()| None)))
}

#[tauri::command]
pub fn profiles_edit(install_dir: PathBuf, key: SettingKey, value: Option<String>) -> std::result::Result<View, String> {
    if let (SettingKey::Settings(k), Some(v)) = (&key, &value) {
        lmb_ini::check_setting(k, v).map_err(|error| format!("{error:#}"))?;
    }
    ipc(change(&install_dir, |s, _| Ok(Some(s.edit(key, value)))))
}

#[tauri::command]
pub fn profiles_save_as(install_dir: PathBuf, name: String) -> std::result::Result<View, String> {
    ipc(change(&install_dir, |s, presets| s.save_as(presets, &name).map(|()| None)))
}

#[tauri::command]
pub fn profiles_select_saved(install_dir: PathBuf, name: String) -> std::result::Result<View, String> {
    ipc(change(&install_dir, |s, _| {
        ensure!(s.saved.contains_key(&name), "No saved profile {name}");
        s.active = Active::Saved(name);
        Ok(None)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> Store {
        let options = lmb_ini::parse("reflex2 = off\nframe_warp = on\naniso_16 = off\n");
        let settings = lmb_ini::parse("[picture]\nframe_rate = 30\nupscaler_mode = quality\n");
        Store::first(&options, &settings)
    }

    #[test]
    fn first_store_has_moka_defaults() {
        let s = store();
        assert_eq!(s.custom.options["reflex2"].as_deref(), Some("ngx"));
        assert_eq!(s.custom.options["frame_warp"], None);
        assert_eq!(s.custom.options["mfg_unlocker"].as_deref(), Some("off"));
        assert_eq!(s.custom.settings["overlay_style"].as_deref(), Some("quick"));
        assert_eq!(s.custom.options["_console"].as_deref(), Some("s"));
        assert_eq!(s.custom.options["aniso_16"].as_deref(), Some("off"));
        assert_eq!(s.custom.settings["upscaler_mode"].as_deref(), Some("quality"));
        assert_eq!(s.active, Active::Custom);
    }

    #[test]
    fn try_preset_leaves_custom_untouched() {
        let presets = builtin_presets();
        let mut s = store();
        let before = s.custom.clone();
        s.try_preset("series-s");
        assert_eq!(s.custom, before);
        let active = s.active_values(&presets);
        assert_eq!(active.settings["upscaler_mode"].as_deref(), Some("balanced"));
        assert_eq!(active.options["aniso_16"].as_deref(), Some("on"));
    }

    #[test]
    fn back_to_custom_restores_values() {
        let presets = builtin_presets();
        let mut s = store();
        let custom = s.active_values(&presets);
        s.try_preset("series-x");
        assert_ne!(s.active_values(&presets), custom);
        s.back_to_custom();
        assert_eq!(s.active_values(&presets), custom);
    }

    #[test]
    fn copy_requires_confirm() {
        let presets = builtin_presets();
        let mut s = store();
        let before = s.custom.clone();
        assert!(s.copy_preset_to_custom(&presets, "series-s", false).is_err());
        assert_eq!(s.custom, before);
        s.copy_preset_to_custom(&presets, "series-s", true).unwrap();
        assert_eq!(s.custom.settings["upscaler_mode"].as_deref(), Some("balanced"));
        assert_eq!(s.active, Active::Custom);
    }

    #[test]
    fn edit_in_preset_needs_choice() {
        let presets = builtin_presets();
        let mut s = store();
        s.try_preset("series-s");
        let before = s.clone();
        let outcome = s.edit(SettingKey::Settings("frame_rate".into()), Some("60".into()));
        assert_eq!(outcome, EditOutcome::NeedsChoice);
        assert_eq!(s, before);
        s.save_as(&presets, "Benim S").unwrap();
        assert_eq!(s.edit(SettingKey::Settings("frame_rate".into()), Some("60".into())), EditOutcome::Applied);
        assert_eq!(s.active_values(&presets).settings["frame_rate"].as_deref(), Some("60"));
        assert_eq!(s.custom.settings["frame_rate"].as_deref(), Some("30"));
    }

    #[test]
    fn edit_command_rejects_bad_settings_value() {
        let dir = tempfile::tempdir().unwrap();
        let bad = profiles_edit(dir.path().into(), SettingKey::Settings("upscaler_mode".into()), Some("silly".into()));
        assert!(bad.is_err());
        let unknown = profiles_edit(dir.path().into(), SettingKey::Settings("zz_nope".into()), Some("1".into()));
        assert!(unknown.is_err());
        assert!(!store_path(dir.path()).exists());
        let ok = profiles_edit(dir.path().into(), SettingKey::Settings("upscaler_mode".into()), Some("quality".into()));
        assert_eq!(ok.unwrap().values.settings["upscaler_mode"].as_deref(), Some("quality"));
    }

    #[test]
    fn template_never_mutated() {
        let mut presets = builtin_presets();
        let pristine = builtin_presets();
        let mut s = store();
        s.try_preset("series-s");
        s.save_as(&presets, "copy").unwrap();
        s.edit(SettingKey::Options("aniso_16".into()), Some("off".into()));
        s.copy_preset_to_custom(&presets, "series-s", true).unwrap();
        s.edit(SettingKey::Settings("frame_rate".into()), Some("60".into()));
        assert_eq!(presets, pristine);
        presets.clear();
    }

    #[test]
    fn presets_parse_lmb_format() {
        let presets = builtin_presets();
        let s = presets.iter().find(|p| p.id == "series-s").unwrap();
        assert_eq!(s.title, "Series S");
        assert!(s.note.contains("8 GB"), "{}", s.note);
        assert_eq!(s.values.options["kept_textures"], None);
        assert_eq!(s.values.options["_console"].as_deref(), Some("s"));
        assert_eq!(s.values.settings["frame_generation"].as_deref(), Some("2x"));
    }

    #[test]
    fn store_round_trips_beside_install() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("options.ini"), "reflex2 = off\n").unwrap();
        let mut s = load(dir.path()).unwrap();
        assert_eq!(s.custom.options["reflex2"].as_deref(), Some("ngx"));
        s.try_preset("series-s");
        save(dir.path(), &s).unwrap();
        assert_eq!(load(dir.path()).unwrap(), s);
    }

    /// What Play leaves on disk for these values: no launcher-only keys, no removed keys.
    fn disk_of(v: &Values) -> Values {
        let keep = |m: &Map| -> Map { m.iter().filter(|(k, v)| !k.starts_with('_') && v.is_some()).map(|(k, v)| (k.clone(), v.clone())).collect() };
        Values { options: keep(&v.options), settings: keep(&v.settings) }
    }

    fn played(s: &mut Store, presets: &Presets) -> Values {
        let wrote = s.active_values(presets);
        s.mark_applied(&wrote);
        disk_of(&wrote)
    }

    #[test]
    fn absorb_keeps_in_game_changes() {
        let presets = builtin_presets();
        let mut s = store();
        let mut disk = played(&mut s, &presets);
        disk.settings.insert("frame_rate".into(), Some("60".into()));
        disk.settings.insert("reflex".into(), Some("boost".into()));
        s.absorb(&disk);
        assert_eq!(s.custom.settings["frame_rate"].as_deref(), Some("60"));
        assert_eq!(s.custom.settings["reflex"].as_deref(), Some("boost"));
        assert_eq!(s.custom.options["reflex2"].as_deref(), Some("ngx"));
        assert_eq!(s.custom.options["_console"].as_deref(), Some("s"));
        assert_eq!(s.custom.options["frame_warp"], None);
    }

    #[test]
    fn absorb_never_changes_a_preset_or_custom_while_trying() {
        let presets = builtin_presets();
        let pristine = builtin_presets();
        let mut s = store();
        s.try_preset("series-s");
        let mut disk = played(&mut s, &presets);
        disk.settings.insert("frame_rate".into(), Some("60".into()));
        let custom = s.custom.clone();
        s.absorb(&disk);
        assert_eq!(s.custom, custom);
        assert_eq!(presets, pristine);
    }

    #[test]
    fn absorb_goes_to_the_profile_that_played() {
        let presets = builtin_presets();
        let mut s = store();
        s.try_preset("series-s");
        let mut disk = played(&mut s, &presets);
        s.back_to_custom();
        disk.settings.insert("frame_rate".into(), Some("60".into()));
        let custom = s.custom.clone();
        s.absorb(&disk);
        assert_eq!(s.custom, custom, "a preset session never lands in Custom");

        let mut s = store();
        s.save_as(&presets, "A").unwrap();
        s.back_to_custom();
        s.save_as(&presets, "B").unwrap();
        s.active = Active::Saved("A".into());
        let mut disk = played(&mut s, &presets);
        s.active = Active::Saved("B".into());
        disk.settings.insert("frame_rate".into(), Some("60".into()));
        s.absorb(&disk);
        assert_eq!(s.saved["A"].settings["frame_rate"].as_deref(), Some("60"));
        assert_eq!(s.saved["B"].settings["frame_rate"].as_deref(), Some("30"));
    }

    #[test]
    fn launcher_edit_after_session_wins() {
        let presets = builtin_presets();
        let mut s = store();
        let mut disk = played(&mut s, &presets);
        disk.settings.insert("frame_rate".into(), Some("60".into()));
        disk.settings.insert("upscaler_mode".into(), Some("balanced".into()));
        s.edit(SettingKey::Settings("frame_rate".into()), Some("45".into()));
        s.absorb(&disk);
        assert_eq!(s.custom.settings["frame_rate"].as_deref(), Some("45"));
        assert_eq!(s.custom.settings["upscaler_mode"].as_deref(), Some("balanced"));
    }

    #[test]
    fn absorb_takes_a_key_removed_by_hand() {
        let presets = builtin_presets();
        let mut s = store();
        let mut disk = played(&mut s, &presets);
        disk.options.remove("aniso_16");
        s.absorb(&disk);
        assert_eq!(s.custom.options["aniso_16"], None);
    }

    #[test]
    fn save_as_refuses_an_existing_name() {
        let presets = builtin_presets();
        let mut s = store();
        s.save_as(&presets, "Benim").unwrap();
        s.edit(SettingKey::Settings("frame_rate".into()), Some("45".into()));
        assert!(s.save_as(&presets, "benim").is_err());
        assert_eq!(s.saved["Benim"].settings["frame_rate"].as_deref(), Some("45"));
    }

    #[test]
    fn first_store_drops_settings_keys_moka_cannot_write() {
        let s = Store::first(&lmb_ini::parse(""), &lmb_ini::parse("[picture]\nframe_rate = 30\nray_reconstruction = on\n"));
        assert!(!s.custom.settings.contains_key("ray_reconstruction"));
        assert_eq!(s.custom.settings["frame_rate"].as_deref(), Some("30"));
    }

    #[test]
    fn opening_the_launcher_takes_in_game_changes() {
        let dir = tempfile::tempdir().unwrap();
        let settings = dir.path().join("data").join("7952987A").join("settings.ini");
        std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
        std::fs::write(&settings, "[picture]\nframe_rate = 30\n").unwrap();
        let presets = builtin_presets();
        let mut s = load(dir.path()).unwrap();
        crate::moka_launch::apply(dir.path(), &s.active_values(&presets)).unwrap();
        s.mark_applied(&s.active_values(&presets));
        save(dir.path(), &s).unwrap();
        std::fs::write(&settings, std::fs::read_to_string(&settings).unwrap().replace("frame_rate = 30", "frame_rate = 60")).unwrap();
        let view = profiles_get(dir.path().into()).unwrap();
        assert_eq!(view.store.custom.settings["frame_rate"].as_deref(), Some("60"));
    }
}
