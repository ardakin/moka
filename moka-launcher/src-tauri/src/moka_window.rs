// SPDX-License-Identifier: GPL-3.0-or-later
// Remembers the launcher window's size, position and maximized state between runs.
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

/// A monitor as (x, y, width, height) in physical pixels.
type Monitor = (i32, i32, u32, u32);

/// True when the middle of the window's top edge lies on a monitor, so the title bar can be grabbed.
/// A window saved on a monitor that is gone now fails this and gets the default place.
pub fn reachable(saved: &Saved, monitors: &[Monitor]) -> bool {
    let px = i64::from(saved.x) + i64::from(saved.width / 2);
    let py = i64::from(saved.y) + 20;
    monitors.iter().any(|&(x, y, w, h)| {
        px >= i64::from(x) && px < i64::from(x) + i64::from(w) && py >= i64::from(y) && py < i64::from(y) + i64::from(h)
    })
}

/// What to write when the window closes: a maximized window keeps the size it had before, so
/// un-maximizing next time gives a normal window instead of a screen-sized one.
pub fn to_save(now: Saved, before: Option<Saved>) -> Saved {
    if now.maximized {
        Saved { maximized: true, ..before.unwrap_or(Saved { maximized: false, ..now }) }
    } else {
        now
    }
}

fn file(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("window.json"))
}

fn load(app: &AppHandle) -> Option<Saved> {
    serde_json::from_slice(&std::fs::read(file(app)?).ok()?).ok()
}

fn monitors(window: &WebviewWindow) -> Vec<Monitor> {
    window
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| (m.position().x, m.position().y, m.size().width, m.size().height))
        .collect()
}

/// Puts the window where it was. Call once at start-up.
pub fn restore(app: &AppHandle) {
    let (Some(window), Some(saved)) = (app.get_webview_window("main"), load(app)) else { return };
    if !reachable(&saved, &monitors(&window)) {
        return;
    }
    let _ = window.set_size(PhysicalSize::new(saved.width, saved.height));
    let _ = window.set_position(PhysicalPosition::new(saved.x, saved.y));
    if saved.maximized {
        let _ = window.maximize();
    }
}

/// Writes the window's place. Call when it closes.
pub fn remember(window: &WebviewWindow) {
    let (Ok(pos), Ok(size)) = (window.outer_position(), window.inner_size()) else { return };
    let now = Saved {
        x: pos.x,
        y: pos.y,
        width: size.width,
        height: size.height,
        maximized: window.is_maximized().unwrap_or(false),
    };
    let app = window.app_handle();
    let Some(path) = file(app) else { return };
    let saved = to_save(now, load(app));
    if let (Some(dir), Ok(json)) = (path.parent(), serde_json::to_vec(&saved)) {
        let _ = std::fs::create_dir_all(dir);
        let _ = std::fs::write(path, json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIN: Saved = Saved { x: 100, y: 80, width: 1040, height: 700, maximized: false };

    #[test]
    fn window_on_a_monitor_is_reachable() {
        assert!(reachable(&WIN, &[(0, 0, 1920, 1200)]));
    }

    #[test]
    fn window_saved_on_a_removed_second_monitor_is_not() {
        let far = Saved { x: 2000, ..WIN };
        assert!(!reachable(&far, &[(0, 0, 1920, 1200)]));
        assert!(reachable(&far, &[(0, 0, 1920, 1200), (1920, 0, 1920, 1200)]));
    }

    #[test]
    fn monitor_left_of_the_main_one_has_negative_coordinates() {
        let left = Saved { x: -1500, ..WIN };
        assert!(reachable(&left, &[(-1920, 0, 1920, 1080), (0, 0, 1920, 1200)]));
    }

    #[test]
    fn window_above_every_monitor_is_not_reachable() {
        let up = Saved { y: -900, ..WIN };
        assert!(!reachable(&up, &[(0, 0, 1920, 1200)]));
    }

    #[test]
    fn no_monitor_info_means_do_not_move_the_window() {
        assert!(!reachable(&WIN, &[]));
    }

    #[test]
    fn maximized_window_keeps_the_size_it_had_before() {
        let max = Saved { x: 0, y: 0, width: 1920, height: 1200, maximized: true };
        let kept = to_save(max, Some(WIN));
        assert_eq!(kept, Saved { maximized: true, ..WIN });
    }

    #[test]
    fn maximized_with_nothing_saved_before_keeps_what_it_has() {
        let max = Saved { x: 0, y: 0, width: 1920, height: 1200, maximized: true };
        assert_eq!(to_save(max, None), max);
    }

    #[test]
    fn normal_window_is_saved_as_it_is() {
        assert_eq!(to_save(WIN, Some(Saved { x: 5, ..WIN })), WIN);
    }
}
