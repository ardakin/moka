// Painted overlay palette.
//! What a painted panel is drawn from: the figures of the moment ([`Snapshot`]) and the palette.

/// The figures a painted panel is drawn from, taken every half second.
#[derive(Clone)]
pub(super) struct Snapshot {
    /// The title's frame rate, its frame time and the 1 % low's rate.
    pub(super) fps: f64,
    pub(super) frame_ms: f64,
    pub(super) low1_fps: f64,
    /// Frame generation: frames shown for each of the title's (0: off), and whether it is AMD's.
    pub(super) generation: (u32, bool),
    /// The frames a second the screen shows (generated ones included).
    pub(super) screen_fps: f64,
    /// Whether any frame counts yet (until then the figures show "--").
    pub(super) counted: bool,
    pub(super) height: u32,
}

/// The small HUD's figures, labels and generated rate (sRGB 0..255): its own pink when no
/// launcher theme is set, else the theme's text and accent.
pub(super) fn hud_colours(p: &larp_ui::theme::Palette) -> [[u8; 3]; 3] {
    if *p == larp_ui::theme::Palette::LMB {
        return [[255, 255, 255], [213, 162, 212], [253, 116, 175]];
    }
    let rgb = |c: larp_ui::theme::Rgba| [c.r, c.g, c.b];
    [rgb(p.text_primary), rgb(p.text_secondary.mix_srgb(p.accent, 0.35)), rgb(p.accent)]
}

fn hud() -> &'static [[u8; 3]; 3] {
    static HUD: std::sync::OnceLock<[[u8; 3]; 3]> = std::sync::OnceLock::new();
    HUD.get_or_init(|| hud_colours(larp_ui::theme::palette()))
}

#[allow(non_snake_case)]
pub(super) fn O_WHITE() -> [u8; 3] {
    hud()[0]
}
#[allow(non_snake_case)]
pub(super) fn O_LABEL() -> [u8; 3] {
    hud()[1]
}
#[allow(non_snake_case)]
pub(super) fn O_CYAN() -> [u8; 3] {
    hud()[2]
}
