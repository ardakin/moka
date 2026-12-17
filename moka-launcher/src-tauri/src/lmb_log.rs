// Moka: reads LMB's logs\play.log.err (tracing output with ANSI colours) for the
// VRAM page and the crash note.
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct VramSample {
    pub in_use_mb: u32,
    pub budget_mb: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Session {
    pub vram_max_mb: Option<u32>,
    pub budget_mb: Option<u32>,
    pub fits: Option<bool>,
    pub fps_avg: Option<f32>,
    pub fps_low: Option<f32>,
    pub last_error: Option<String>,
}

pub fn strip_ansi(text: &str) -> String {
    static ANSI: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"\x1b\[[0-9;]*[A-Za-z]").unwrap());
    ANSI.replace_all(text, "").into_owned()
}

pub fn vram_samples(text: &str) -> Vec<VramSample> {
    static VRAM: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"the card's own in use (\d+) MB of a budget of (\d+) MB").unwrap()
    });
    let text = strip_ansi(text);
    VRAM.captures_iter(&text)
        .filter_map(|c| Some(VramSample { in_use_mb: c[1].parse().ok()?, budget_mb: c[2].parse().ok()? }))
        .collect()
}

pub fn fps_samples(text: &str) -> Vec<f32> {
    static FPS: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"larp_gpu::host: ([0-9.]+) fps, ").unwrap());
    let text = strip_ansi(text);
    FPS.captures_iter(&text).filter_map(|c| c[1].parse().ok()).collect()
}

pub fn last_error(text: &str) -> Option<String> {
    static LEVEL: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"^(?:\S+\s+)?ERROR\s+(.+)$").unwrap());
    let text = strip_ansi(text);
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let mut found = None;
    for (i, line) in lines.iter().enumerate() {
        if let Some(at) = line.find("thread '").filter(|_| line.contains(" panicked at ")) {
            let next = lines.get(i + 1).copied().filter(|l| !l.is_empty()).unwrap_or("");
            found = Some(format!("{} {next}", &line[at..]).trim().to_owned());
        } else if let Some(c) = LEVEL.captures(line) {
            found = Some(c[1].to_owned());
        }
    }
    found
}

pub fn session(text: &str) -> Session {
    let vram = vram_samples(text);
    let mut fps = fps_samples(text);
    fps.sort_by(f32::total_cmp);
    let vram_max_mb = vram.iter().map(|s| s.in_use_mb).max();
    let budget_mb = vram.last().map(|s| s.budget_mb);
    let fps_avg = (!fps.is_empty()).then(|| fps.iter().sum::<f32>() / fps.len() as f32);
    Session {
        vram_max_mb,
        budget_mb,
        fits: vram_max_mb.zip(budget_mb).map(|(max, budget)| max <= budget),
        fps_avg,
        fps_low: fps.get(fps.len() / 10).copied(),
        last_error: last_error(text),
    }
}

/// The last `n` lines, colours removed, for the log view.
pub fn tail(text: &str, n: usize) -> Vec<String> {
    let clean = strip_ansi(text);
    let lines: Vec<&str> = clean.lines().map(|l| l.trim_end()).filter(|l| !l.is_empty()).collect();
    lines[lines.len().saturating_sub(n)..].iter().map(|l| (*l).to_owned()).collect()
}

#[tauri::command]
pub fn moka_log_tail(install_dir: std::path::PathBuf) -> std::result::Result<Vec<String>, String> {
    match std::fs::read(install_dir.join("logs").join("play.log.err")) {
        Ok(bytes) => Ok(tail(&String::from_utf8_lossy(&bytes), 400)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error.to_string()),
    }
}

/// The last session's play.log.err, read as text even when it holds stray bytes.
pub fn read_session(install: &Path) -> std::io::Result<Session> {
    let bytes = std::fs::read(install.join("logs").join("play.log.err"))?;
    Ok(session(&String::from_utf8_lossy(&bytes)))
}

#[tauri::command]
pub fn moka_last_session(install_dir: std::path::PathBuf) -> std::result::Result<Option<Session>, String> {
    match read_session(&install_dir) {
        Ok(s) => Ok(Some(s)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Copied from C:\Games\_lmb-logs\20261217-063-eq-q\play.log.err (LMB 0.6.3).
    const VRAM: &str = "\x1b[2m2026-12-17T09:52:03.691205Z\x1b[0m \x1b[32m INFO\x1b[0m \x1b[2mlarp_gpu::host\x1b[0m\x1b[2m:\x1b[0m   card memory, the system's count: the card's own in use 1558 MB of a budget of 7131 MB, the PC's shared with the card in use 403 MB of 15114 MB";
    const FPS: &str = "\x1b[2m2026-12-17T09:52:08.794784Z\x1b[0m \x1b[32m INFO\x1b[0m \x1b[2mlarp_gpu::host\x1b[0m\x1b[2m:\x1b[0m 30.0 fps, 33.3 ms/frame (0.2 ms preparing: copies 0.0 ms 0.0 MB; 0.0 ms on the GPU; 0.0 ms copying back 0.0 MB), 11 draws/frame";
    const INTERVAL: &str = "\x1b[2m2026-12-17T09:51:54.356973Z\x1b[0m \x1b[32m INFO\x1b[0m \x1b[2mlarp_gpu::frame\x1b[0m\x1b[2m:\x1b[0m frame interval: applied startup LARP_FRAME_RATE setting \x1b[3mfps\x1b[0m\x1b[2m=\x1b[0m30";

    #[test]
    fn vram_line_parsed() {
        assert_eq!(vram_samples(VRAM), [VramSample { in_use_mb: 1558, budget_mb: 7131 }]);
        assert_eq!(vram_samples(FPS), []);
    }

    #[test]
    fn fps_line_parsed() {
        let text = format!("{VRAM}\n{FPS}\r\n{INTERVAL}\n");
        assert_eq!(fps_samples(&text), [30.0]);
    }

    #[test]
    fn ansi_stripped() {
        assert_eq!(
            strip_ansi(INTERVAL),
            "2026-12-17T09:51:54.356973Z  INFO larp_gpu::frame: frame interval: applied startup LARP_FRAME_RATE setting fps=30"
        );
    }

    #[test]
    fn last_error_finds_panic() {
        let text = format!(
            "{FPS}\n\x1b[2m2026-12-17T10:00:00Z\x1b[0m \x1b[31mERROR\x1b[0m \x1b[2mlarp_gpu::device\x1b[0m\x1b[2m:\x1b[0m device removed: DXGI_ERROR_DEVICE_HUNG\n\
             thread 'render' panicked at crates/larp-gpu/src/queue.rs:88:9:\nqueue lost\n{FPS}\n"
        );
        assert_eq!(last_error(&text).as_deref(), Some("thread 'render' panicked at crates/larp-gpu/src/queue.rs:88:9: queue lost"));
        let only_error = format!("{FPS}\n\x1b[31mERROR\x1b[0m larp_gpu::device: device removed\n");
        assert_eq!(last_error(&only_error).as_deref(), Some("larp_gpu::device: device removed"));
        assert_eq!(last_error(&format!("{FPS}\n{VRAM}\n")), None);
    }

    #[test]
    fn tail_keeps_last_lines_without_colours() {
        let text = format!("{VRAM}\n{FPS}\r\n{INTERVAL}\n");
        let lines = tail(&text, 2);
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("30.0 fps") && !lines[0].contains('\x1b'));
        assert!(lines[1].contains("frame interval"));
        assert_eq!(tail("", 5), Vec::<String>::new());
    }

    #[test]
    fn session_sums_up_vram_and_fps() {
        let text = format!(
            "{VRAM}\n{}\n{FPS}\n{}\n",
            VRAM.replace("in use 1558 MB", "in use 6900 MB"),
            FPS.replace("30.0 fps", "20.0 fps")
        );
        let s = session(&text);
        assert_eq!(s.vram_max_mb, Some(6900));
        assert_eq!(s.budget_mb, Some(7131));
        assert_eq!(s.fits, Some(true));
        assert_eq!(s.fps_avg, Some(25.0));
        assert_eq!(s.fps_low, Some(20.0));
        let over = session(&VRAM.replace("in use 1558 MB", "in use 7200 MB"));
        assert_eq!(over.fits, Some(false));
        assert_eq!(session("").fits, None);
    }
}

#[cfg(test)]
mod real_logs {
    /// Not a gate: prints what the VRAM page would show for Arda's archived runs.
    #[test]
    #[ignore]
    fn print_archived_sessions() {
        for dir in std::fs::read_dir(r"C:\Games\_lmb-logs").unwrap().flatten() {
            if let Ok(bytes) = std::fs::read(dir.path().join("play.log.err")) {
                let s = super::session(&String::from_utf8_lossy(&bytes));
                println!("{:?}: {:?}", dir.file_name(), s);
            }
        }
    }
}
