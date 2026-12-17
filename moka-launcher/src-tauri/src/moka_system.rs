// Moka: the System page. The PC (graphics card, driver, processor, memory, Windows), its
// recommendations with their fixes, the runtimes the package ships checked against
// SHA256SUMS.txt, and the NVIDIA driver profile larp.exe writes (as LMB's launcher does).
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// What the System page shows about the PC.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Facts {
    pub gpu: String,
    pub vram_mb: Option<u32>,
    pub driver: String,
    pub cpu: String,
    pub threads: u32,
    pub ram_mb: Option<u64>,
    pub os: String,
    pub build: u32,
    /// HwSchMode: 2 on, 1 off, none when Windows never set it.
    pub hags: Option<u32>,
    /// The pagefile's size in MB as Windows reports it; 0 when there is none.
    pub pagefile_mb: Option<u64>,
    /// The Windows graphics preference for larp.exe (UserGpuPreferences), as written.
    pub gpu_preference: Option<String>,
    /// The NVIDIA shader heap for larp.exe, MiB, from `larp nv-profile`.
    pub shader_heap_mb: Option<u32>,
}

/// One recommendation. The page words it from `id`; `value` is what was found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Check {
    pub id: &'static str,
    pub ok: bool,
    pub value: String,
    /// A fix the page can offer, and whether it needs administrator rights or a restart.
    pub fix: Option<&'static str>,
    pub admin: bool,
    pub reboot: bool,
}

impl Check {
    fn new(id: &'static str, ok: bool, value: impl Into<String>) -> Self {
        Self { id, ok, value: value.into(), fix: None, admin: false, reboot: false }
    }
    fn fix(mut self, fix: &'static str, admin: bool, reboot: bool) -> Self {
        if !self.ok {
            self.fix = Some(fix);
            self.admin = admin;
            self.reboot = reboot;
        }
        self
    }
}

/// The GPU preference Windows keeps for larp.exe: 2 is the high-performance card.
pub fn gpu_preference_high(value: Option<&str>) -> bool {
    value.is_some_and(|v| v.split(';').any(|part| part.trim() == "GpuPreference=2"))
}

pub fn checks(facts: &Facts, install: &Path) -> Vec<Check> {
    let nvidia = facts.gpu.to_ascii_lowercase().contains("nvidia") || facts.gpu.contains("RTX") || facts.gpu.contains("GTX");
    let rtx = facts.gpu.contains("RTX");
    let latewarp = install.join(crate::moka_checks::LATEWARP_DLL);
    vec![
        Check::new("gpu", rtx, facts.gpu.clone()),
        Check::new("driver", nvidia && !facts.driver.is_empty(), facts.driver.clone()),
        Check::new("memory", facts.ram_mb.is_some_and(|mb| mb >= 15 * 1024), facts.ram_mb.map_or(String::new(), |mb| format!("{:.0} GB", mb as f64 / 1024.0))),
        Check::new("hags", facts.hags != Some(1), match facts.hags {
            Some(2) => "on",
            Some(1) => "off",
            _ => "default",
        })
        .fix("hags", true, true),
        Check::new("pagefile", facts.pagefile_mb != Some(0), facts.pagefile_mb.map_or(String::new(), |mb| format!("{mb} MB")))
            .fix("pagefile", true, true),
        Check::new("gpupref", gpu_preference_high(facts.gpu_preference.as_deref()), facts.gpu_preference.clone().unwrap_or_default())
            .fix("gpupref", false, false),
        Check::new("nvprofile", !nvidia || facts.shader_heap_mb.is_some_and(|mb| mb >= 1024), facts.shader_heap_mb.map_or(String::new(), |mb| format!("{mb} MiB")))
            .fix("nvprofile", true, false),
        Check::new("reflex2", latewarp.is_file(), latewarp.display().to_string()),
    ]
}

/// The JSON the facts script prints, read leniently: a missing field stays unknown.
pub fn parse_facts(json: &str) -> Facts {
    serde_json::from_str(json.trim_start_matches('\u{feff}')).unwrap_or_default()
}

/// `larp nv-profile` status: `larp.exe: profile "…", shader heap 1024 MiB (0x40000000)`.
pub fn parse_heap(status: &str, exe: &str) -> Option<u32> {
    let line = status.lines().find(|l| l.trim_start().starts_with(&format!("{exe}:")))?;
    let rest = line.split("shader heap ").nth(1)?;
    rest.split_whitespace().next()?.parse().ok()
}

/// Windows 11 still calls itself Windows 10 in the registry: the build tells them apart.
pub fn os_name(build: u32) -> String {
    match build {
        0 => String::new(),
        b if b >= 22000 => format!("Windows 11 · 10.0.{b}"),
        b => format!("Windows 10 · 10.0.{b}"),
    }
}

/// The PowerShell that gathers what nvidia-smi does not tell: one call, JSON out.
const FACTS_SCRIPT: &str = r#"
$ErrorActionPreference = 'SilentlyContinue'
$cpu = (Get-ItemProperty 'HKLM:\HARDWARE\DESCRIPTION\System\CentralProcessor\0').ProcessorNameString
$cv = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
$build = [int]$cv.CurrentBuildNumber
$ram = [uint64]((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1MB)
$hags = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers').HwSchMode
$pf = Get-CimInstance Win32_PageFileUsage
$pagefile = if ($pf) { [uint64](($pf | Measure-Object AllocatedBaseSize -Sum).Sum) } else { [uint64]0 }
$pref = $null
foreach ($exe in @(__EXES__)) { $v = (Get-ItemProperty 'HKCU:\Software\Microsoft\DirectX\UserGpuPreferences').$exe; if ($v) { $pref = $v; break } }
[pscustomobject]@{ cpu = "$cpu".Trim(); build = $build; ram_mb = $ram; hags = $hags; pagefile_mb = $pagefile; gpu_preference = $pref } | ConvertTo-Json -Compress
"#;

fn quiet(command: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command
}

fn engine(install: &Path) -> PathBuf {
    install.join("bin").join("larp.exe")
}

fn engines(install: &Path) -> Vec<PathBuf> {
    ["larp.exe", "larp-znver5.exe"].iter().map(|e| install.join("bin").join(e)).filter(|p| p.is_file()).collect()
}

pub fn gather(install: &Path) -> Facts {
    // -Command does not bind $args: the engines' paths go into the script as a literal array.
    let exes = engines(install)
        .iter()
        .map(|p| format!("'{}'", p.display().to_string().replace('\'', "''")))
        .collect::<Vec<_>>()
        .join(",");
    let script = FACTS_SCRIPT.replace("__EXES__", &exes);
    let out = quiet(&mut std::process::Command::new("powershell.exe")).args(["-NoProfile", "-Command", &script]).output();
    let mut facts = out.map(|o| parse_facts(&String::from_utf8_lossy(&o.stdout))).unwrap_or_default();
    if let Some(smi) = crate::moka_checks::nvidia_smi("--query-gpu=name,memory.total,driver_version") {
        let parts: Vec<&str> = smi.lines().next().unwrap_or("").split(',').map(str::trim).collect();
        if let [name, mem, driver] = parts[..] {
            facts.gpu = name.to_owned();
            facts.vram_mb = mem.parse().ok();
            facts.driver = driver.to_owned();
        }
    }
    facts.os = os_name(facts.build);
    facts.threads = std::thread::available_parallelism().map_or(0, |n| n.get() as u32);
    let status = quiet(&mut std::process::Command::new(engine(install)))
        .arg("nv-profile")
        .env("LARP_NO_MESSAGEBOX", "1")
        .output();
    facts.shader_heap_mb = status.ok().and_then(|o| parse_heap(&String::from_utf8_lossy(&o.stdout), "larp.exe"));
    facts
}

// ---- Runtimes ----

/// A runtime the package ships, checked file by file against SHA256SUMS.txt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Runtime {
    pub id: &'static str,
    pub title: &'static str,
    /// verified, changed (a file differs) or missing (a file is gone).
    pub status: &'static str,
    pub files: usize,
    pub version: String,
    pub folder: String,
}

/// The runtimes, the folder or file prefix they live under, and the file whose version is shown.
pub const RUNTIMES: &[(&str, &str, &str, &str)] = &[
    ("agility", "Direct3D 12 Agility SDK", "bin/D3D12/", "bin/D3D12/D3D12Core.dll"),
    ("sdl3", "SDL3", "bin/SDL3.dll", "bin/SDL3.dll"),
    ("dlss", "NVIDIA DLSS", "bin/dlss/", "bin/dlss/nvngx_dlss.dll"),
    ("streamline", "NVIDIA Streamline", "bin/streamline/", "bin/streamline/sl.interposer.dll"),
    ("reflex2", "NVIDIA Reflex 2 Frame Warp", "bin/reflex2/", "bin/reflex2/nvngx_latewarp.dll"),
    ("fsr", "AMD FidelityFX", "bin/fsr/", "bin/fsr/amd_fidelityfx_loader_dx12.dll"),
    ("vcruntime", "Microsoft Visual C++ Runtime", "bin/vcruntime140", "bin/vcruntime140.dll"),
];

/// `hash  path` lines; the paths use forward slashes.
pub fn parse_sums(text: &str) -> BTreeMap<String, String> {
    text.trim_start_matches('\u{feff}')
        .lines()
        .filter_map(|line| {
            let (hash, path) = line.trim().split_once(char::is_whitespace)?;
            Some((path.trim().trim_start_matches('*').replace('\\', "/"), hash.trim().to_ascii_lowercase()))
        })
        .collect()
}

/// Each runtime's status from the expected sums and what the files hash to now (None: missing).
pub fn runtime_status(
    sums: &BTreeMap<String, String>,
    actual: impl Fn(&str) -> Option<String>,
    version: impl Fn(&str) -> String,
) -> Vec<Runtime> {
    RUNTIMES
        .iter()
        .filter_map(|&(id, title, prefix, main)| {
            let files: Vec<(&String, &String)> = sums.iter().filter(|(p, _)| p.starts_with(prefix)).collect();
            if files.is_empty() {
                return None;
            }
            let mut status = "verified";
            for (path, hash) in &files {
                match actual(path) {
                    None => {
                        status = "missing";
                        break;
                    }
                    Some(h) if &h != *hash => status = "changed",
                    _ => {}
                }
            }
            let folder = prefix.rsplit_once('/').map_or("bin", |(dir, _)| dir).to_owned();
            Some(Runtime { id, title, status, files: files.len(), version: version(main), folder })
        })
        .collect()
}

fn sha256_of(path: &Path) -> Option<String> {
    use sha2::{Digest, Sha256};
    let bytes = std::fs::read(path).ok()?;
    Some(format!("{:x}", Sha256::digest(&bytes)))
}

/// File versions of the runtimes' main files, in one PowerShell call.
fn versions(install: &Path) -> BTreeMap<String, String> {
    // -Command does not bind $args: the paths go into the script as a literal array.
    let list = RUNTIMES
        .iter()
        .map(|r| format!("'{}'", install.join(r.3).display().to_string().replace('\'', "''")))
        .collect::<Vec<_>>()
        .join(",");
    let script = format!(
        "@({list}) | ForEach-Object {{ $v = (Get-Item -LiteralPath $_ -ErrorAction SilentlyContinue).VersionInfo; \"$_|$(if ($v) {{ $v.FileVersion }})\" }}"
    );
    let out = quiet(&mut std::process::Command::new("powershell.exe")).args(["-NoProfile", "-Command", &script]).output();
    let text = out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    let mut found = BTreeMap::new();
    for (rel, line) in RUNTIMES.iter().map(|r| r.3).zip(text.lines()) {
        let v = line.rsplit_once('|').map_or("", |(_, v)| v.trim());
        found.insert(rel.to_owned(), v.replace(", ", ".").replace(',', "."));
    }
    found
}

pub fn runtimes(install: &Path) -> Result<Vec<Runtime>> {
    let text = std::fs::read_to_string(install.join("SHA256SUMS.txt")).context("SHA256SUMS.txt is missing from the Moka folder")?;
    let sums = parse_sums(&text);
    let versions = versions(install);
    Ok(runtime_status(&sums, |rel| sha256_of(&install.join(rel)), |rel| versions.get(rel).cloned().unwrap_or_default()))
}

// ---- NVIDIA driver profile ----

/// The driver settings for the profile, from the options as LMB's launcher writes them.
pub fn nv_driver_sets(options: &BTreeMap<String, String>) -> Vec<String> {
    let get = |k: &str| options.get(k).map(String::as_str).filter(|v| !v.is_empty() && *v != "default");
    let mut sets = Vec::new();
    if let Some(v) = get("nv_power") {
        sets.push(format!("0x1057EB71={v}"));
    }
    if let Some(v) = get("nv_low_latency")
        && let Ok(m) = v.parse::<u32>()
    {
        sets.push(format!("0x007BA09E={}", u32::from(m >= 1)));
        sets.push(format!("0x0005F543={m}"));
        sets.push(format!("0x10835000={}", u32::from(m == 2)));
    }
    if let Some(v) = get("nv_vsync") {
        sets.push(format!("0x00A879CF={v}"));
    }
    if let Some(v) = get("nv_shader_cache") {
        sets.push(format!("0x00AC8497={v}"));
    }
    if let Some(v) = get("nv_smooth_motion") {
        sets.push(format!("0xB0D384C0={v}"));
        if v == "1" {
            sets.push("0xB0CC0875=1".into());
        }
    }
    sets
}

/// `larp.exe nv-profile` arguments: the shader heap, both engines by name, then the settings.
pub fn nv_profile_args(heap_mb: u32, sets: &[String]) -> Vec<String> {
    let mut args = vec!["nv-profile".into(), "--mb".into(), heap_mb.to_string(), "--exe".into(), "larp-znver5.exe".into()];
    for s in sets {
        args.push("--set".into());
        args.push(s.clone());
    }
    args
}

/// Runs a program elevated (one UAC prompt) and waits; Ok when it exits with 0.
fn run_elevated(program: &Path, args: &[String]) -> Result<()> {
    let quote = |s: &str| format!("'{}'", s.replace('\'', "''"));
    let list = args.iter().map(|a| quote(a)).collect::<Vec<_>>().join(",");
    let script = format!(
        "$p = Start-Process -FilePath {} -ArgumentList @({}) -Verb RunAs -Wait -PassThru; exit $p.ExitCode",
        quote(&program.display().to_string()),
        list
    );
    let status = quiet(&mut std::process::Command::new("powershell.exe")).args(["-NoProfile", "-Command", &script]).status()?;
    if !status.success() {
        bail!("not done (exit {:?}): administrator rights were refused or the command failed", status.code());
    }
    Ok(())
}

fn options_map(install: &Path) -> Result<BTreeMap<String, String>> {
    let ini = crate::lmb_ini::read(&crate::moka_launch::options_path(install))?;
    Ok(ini.entries(None).into_iter().collect())
}

pub fn write_nv_profile(install: &Path, heap_mb: u32) -> Result<usize> {
    let sets = nv_driver_sets(&options_map(install)?);
    run_elevated(&engine(install), &nv_profile_args(heap_mb, &sets))?;
    Ok(sets.len())
}

/// A recommendation's fix. Each changes one Windows or driver setting and asks first in the page.
pub fn fix(install: &Path, id: &str) -> Result<()> {
    match id {
        "gpupref" => {
            for exe in engines(install) {
                let status = quiet(&mut std::process::Command::new("reg.exe"))
                    .args(["add", r"HKCU\Software\Microsoft\DirectX\UserGpuPreferences", "/v"])
                    .arg(exe.display().to_string())
                    .args(["/t", "REG_SZ", "/d", "GpuPreference=2;", "/f"])
                    .status()?;
                if !status.success() {
                    bail!("could not write the graphics preference");
                }
            }
            Ok(())
        }
        "hags" => run_elevated(
            Path::new("reg.exe"),
            &["add", r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "/v", "HwSchMode", "/t", "REG_DWORD", "/d", "2", "/f"]
                .map(str::to_owned),
        ),
        "pagefile" => run_elevated(
            Path::new("powershell.exe"),
            &["-NoProfile", "-Command", "Set-CimInstance -Query 'SELECT * FROM Win32_ComputerSystem' -Property @{AutomaticManagedPagefile=$true}"]
                .map(str::to_owned),
        ),
        "nvprofile" => write_nv_profile(install, 1024).map(|_| ()),
        _ => bail!("no fix for {id}"),
    }
}

// ---- Commands ----

#[derive(Serialize)]
pub struct System {
    pub facts: Facts,
    pub checks: Vec<Check>,
}

#[tauri::command]
pub async fn moka_system(install_dir: PathBuf) -> Result<System, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let facts = gather(&install_dir);
        let checks = checks(&facts, &install_dir);
        System { facts, checks }
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn moka_runtimes(install_dir: PathBuf) -> Result<Vec<Runtime>, String> {
    tauri::async_runtime::spawn_blocking(move || runtimes(&install_dir))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn moka_system_fix(install_dir: PathBuf, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || fix(&install_dir, &id))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn moka_nv_profile_write(install_dir: PathBuf, heap_mb: u32) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || write_nv_profile(&install_dir, heap_mb))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn moka_open_folder(install_dir: PathBuf, folder: String) -> Result<(), String> {
    let path = install_dir.join(folder.replace('/', "\\"));
    if !path.starts_with(&install_dir) || folder.contains("..") {
        return Err("outside the Moka folder".into());
    }
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    std::process::Command::new("explorer.exe").arg(&path).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts() -> Facts {
        Facts {
            gpu: "NVIDIA GeForce RTX 5060 Laptop GPU".into(),
            vram_mb: Some(8151),
            driver: "621.47".into(),
            cpu: "AMD Ryzen AI 7 350".into(),
            threads: 16,
            ram_mb: Some(31_900),
            os: "Windows 11 · 10.0.26300".into(),
            build: 26300,
            hags: Some(2),
            pagefile_mb: Some(4864),
            gpu_preference: Some("GpuPreference=2;".into()),
            shader_heap_mb: Some(1024),
        }
    }

    fn by_id(list: &[Check], id: &str) -> Check {
        list.iter().find(|c| c.id == id).cloned().unwrap()
    }

    #[test]
    fn a_good_pc_passes_everything_but_what_the_install_lacks() {
        let dir = tempfile::tempdir().unwrap();
        let list = checks(&facts(), dir.path());
        for c in &list {
            assert_eq!(c.ok, c.id != "reflex2", "{c:?}");
            assert!(c.id == "reflex2" || c.fix.is_none(), "{c:?}");
        }
    }

    #[test]
    fn failing_checks_offer_their_fix() {
        let mut f = facts();
        f.hags = Some(1);
        f.gpu_preference = Some("GpuPreference=1;".into());
        f.shader_heap_mb = None;
        f.pagefile_mb = Some(0);
        let list = checks(&f, Path::new("C:/nowhere"));
        let hags = by_id(&list, "hags");
        assert_eq!((hags.ok, hags.fix, hags.admin, hags.reboot), (false, Some("hags"), true, true));
        let pref = by_id(&list, "gpupref");
        assert_eq!((pref.ok, pref.fix, pref.admin), (false, Some("gpupref"), false));
        assert_eq!(by_id(&list, "nvprofile").fix, Some("nvprofile"));
        assert_eq!(by_id(&list, "pagefile").fix, Some("pagefile"));
        assert!(!by_id(&list, "memory").admin);
    }

    #[test]
    fn hags_left_to_windows_is_not_a_problem() {
        let mut f = facts();
        f.hags = None;
        assert!(by_id(&checks(&f, Path::new(".")), "hags").ok);
    }

    #[test]
    fn facts_json_is_read_leniently() {
        let f = parse_facts("\u{feff}{\"cpu\":\"AMD Ryzen AI 7 350\",\"build\":26300,\"ram_mb\":31900,\"hags\":2,\"pagefile_mb\":0,\"gpu_preference\":null,\"extra\":1}");
        assert_eq!((f.cpu.as_str(), f.build, f.ram_mb, f.hags, f.pagefile_mb), ("AMD Ryzen AI 7 350", 26300, Some(31900), Some(2), Some(0)));
        assert_eq!(parse_facts("not json"), Facts::default());
    }

    #[test]
    fn windows_11_is_told_by_its_build() {
        assert_eq!(os_name(26300), "Windows 11 · 10.0.26300");
        assert_eq!(os_name(19045), "Windows 10 · 10.0.19045");
        assert_eq!(os_name(0), "");
    }

    #[test]
    fn shader_heap_is_read_from_nv_profile_status() {
        let out = "2026 INFO larp: x\nlarp.exe: profile \"Larp (shader heap)\", shader heap 1024 MiB (0x40000000)\nlarp-znver5.exe: shader heap 2048 MiB (0x80000000)\n";
        assert_eq!(parse_heap(out, "larp.exe"), Some(1024));
        assert_eq!(parse_heap(out, "larp-znver5.exe"), Some(2048));
        assert_eq!(parse_heap("larp.exe: shader heap the driver's default", "larp.exe"), None);
    }

    #[test]
    fn runtimes_are_verified_changed_or_missing() {
        let sums = parse_sums("\u{feff}AA  bin/D3D12/D3D12Core.dll\nBB  bin/D3D12/d3d12SDKLayers.dll\nCC  bin/SDL3.dll\nDD  bin/dlss/nvngx_dlss.dll\nEE  bin/launch.ps1\n");
        let list = runtime_status(
            &sums,
            |p| match p {
                "bin/D3D12/D3D12Core.dll" => Some("aa".into()),
                "bin/D3D12/d3d12SDKLayers.dll" => Some("bb".into()),
                "bin/SDL3.dll" => Some("ff".into()),
                _ => None,
            },
            |p| if p.ends_with("SDL3.dll") { "3.4.20.0".into() } else { String::new() },
        );
        let got: Vec<(&str, &str, usize)> = list.iter().map(|r| (r.id, r.status, r.files)).collect();
        assert_eq!(got, [("agility", "verified", 2), ("sdl3", "changed", 1), ("dlss", "missing", 1)]);
        assert_eq!(list[1].version, "3.4.20.0");
        assert_eq!((list[0].folder.as_str(), list[1].folder.as_str()), ("bin/D3D12", "bin"));
    }

    #[test]
    fn driver_settings_match_lmbs_launcher() {
        let o: BTreeMap<String, String> = [
            ("nv_power", "0x1"),
            ("nv_low_latency", "2"),
            ("nv_vsync", "default"),
            ("nv_smooth_motion", "1"),
            ("nv_shader_cache", "0x19000"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect();
        assert_eq!(
            nv_driver_sets(&o),
            ["0x1057EB71=0x1", "0x007BA09E=1", "0x0005F543=2", "0x10835000=1", "0x00AC8497=0x19000", "0xB0D384C0=1", "0xB0CC0875=1"]
        );
        assert!(nv_driver_sets(&BTreeMap::new()).is_empty());
        assert_eq!(
            nv_profile_args(1024, &["0xB0D384C0=0".into()]),
            ["nv-profile", "--mb", "1024", "--exe", "larp-znver5.exe", "--set", "0xB0D384C0=0"]
        );
    }
}
