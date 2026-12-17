// Moka: PC checks shown on the Play page.
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Check {
    pub id: &'static str,
    pub ok: bool,
    pub text: String,
}

pub const LATEWARP_DLL: &str = r"bin\reflex2\nvngx_latewarp.dll";

/// The NGX frame warp (Moka's reflex2 = ngx) needs NVIDIA's latewarp DLL in the install.
pub fn reflex2_dll_present(install: &Path) -> Check {
    let path = install.join(LATEWARP_DLL);
    let ok = path.is_file();
    let text = if ok {
        format!("Reflex 2 frame warp DLL: {}", path.display())
    } else {
        format!(
            "Reflex 2 frame warp (ngx) needs {}: copy nvngx_latewarp.dll there, or set reflex2 to native",
            path.display()
        )
    };
    Check { id: "reflex2_dll", ok, text }
}

/// `nvidia-smi --query-gpu=driver_version --format=csv,noheader` output.
pub fn nvidia_driver_version(output: Option<&str>) -> Check {
    match output.map(str::trim).filter(|v| !v.is_empty()) {
        Some(version) => Check { id: "nvidia_driver", ok: true, text: format!("NVIDIA driver {version}") },
        None => Check {
            id: "nvidia_driver",
            ok: false,
            text: "NVIDIA driver not found (nvidia-smi gave no version): DLSS and Reflex need an NVIDIA card".into(),
        },
    }
}

fn nvidia_smi() -> Option<String> {
    let mut command = std::process::Command::new("nvidia-smi");
    command.args(["--query-gpu=driver_version", "--format=csv,noheader"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let out = command.output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).lines().next().unwrap_or("").to_owned())
}

#[tauri::command]
pub fn moka_pc_checks(install_dir: std::path::PathBuf) -> Vec<Check> {
    vec![reflex2_dll_present(&install_dir), nvidia_driver_version(nvidia_smi().as_deref())]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pc_checks_moka() {
        let dir = tempfile::tempdir().unwrap();
        let missing = reflex2_dll_present(dir.path());
        assert!(!missing.ok);
        assert!(missing.text.contains(&dir.path().join(LATEWARP_DLL).display().to_string()), "{}", missing.text);
        std::fs::create_dir_all(dir.path().join(r"bin\reflex2")).unwrap();
        std::fs::write(dir.path().join(LATEWARP_DLL), b"MZ").unwrap();
        assert!(reflex2_dll_present(dir.path()).ok);
    }

    #[test]
    fn driver_version_read_from_nvidia_smi() {
        let found = nvidia_driver_version(Some("591.44\r\n"));
        assert!(found.ok);
        assert!(found.text.contains("591.44"));
        assert!(!nvidia_driver_version(None).ok);
        assert!(!nvidia_driver_version(Some("")).ok);
    }
}
