#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn hex(v: u32) -> Self {
        Self {
            r: (v >> 16) as u8,
            g: (v >> 8) as u8,
            b: v as u8,
            a: 255,
        }
    }

    pub const fn with_alpha(self, a: u8) -> Self {
        Self { a, ..self }
    }

    pub fn alpha(self, a: f32) -> Self {
        Self {
            a: (a.clamp(0.0, 1.0) * 255.0).round() as u8,
            ..self
        }
    }

    pub const fn pack(self) -> u32 {
        self.r as u32 | (self.g as u32) << 8 | (self.b as u32) << 16 | (self.a as u32) << 24
    }

    pub const fn unpack(v: u32) -> Self {
        Self {
            r: v as u8,
            g: (v >> 8) as u8,
            b: (v >> 16) as u8,
            a: (v >> 24) as u8,
        }
    }

    pub fn mix_srgb(self, other: Rgba, t: f32) -> Rgba {
        let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        Rgba {
            r: m(self.r, other.r),
            g: m(self.g, other.g),
            b: m(self.b, other.b),
            a: m(self.a, other.a),
        }
    }

    pub fn relative_luminance(self) -> f64 {
        let l = |c: u8| srgb_to_linear_f64(c as f64 / 255.0);
        0.2126 * l(self.r) + 0.7152 * l(self.g) + 0.0722 * l(self.b)
    }
}

pub fn srgb_to_linear_f64(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn contrast_ratio(a: Rgba, b: Rgba) -> f64 {
    let (la, lb) = (a.relative_luminance(), b.relative_luminance());
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The in-game colours. LMB's own by default; a launcher can hand its theme over in
/// `LARP_OVERLAY_THEME` (`name;bg=#rrggbb;surface=#rrggbb;...`, its CSS tokens), as VODKA does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub surface_void: Rgba,
    pub surface_base: Rgba,
    pub surface_raised: Rgba,
    pub surface_overlay: Rgba,
    pub surface_hover: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_tertiary: Rgba,
    pub text_disabled: Rgba,
    pub border_hairline: Rgba,
    pub border_strong: Rgba,
    pub border_control: Rgba,
    pub border_control_glass: Rgba,
    pub focus_ring: Rgba,
    pub sunset: Rgba,
    pub coral: Rgba,
    pub magenta: Rgba,
    /// The main accent (LMB's cyan).
    pub accent: Rgba,
    pub on_accent: Rgba,
    pub success: Rgba,
    pub warning: Rgba,
    pub danger: Rgba,
    pub danger_text: Rgba,
    pub glass_tint_sheet: Rgba,
    pub glass_tint_full: Rgba,
    pub glass_worst_case: Rgba,
    pub focus_fill: Rgba,
    pub focus_glow: Rgba,
    pub play_glow: Rgba,
}

const GLASS_A: u8 = 219;

impl Palette {
    pub const LMB: Self = Self {
        surface_void: Rgba::hex(0x07060B),
        surface_base: Rgba::hex(0x0D0B14),
        surface_raised: Rgba::hex(0x15121F),
        surface_overlay: Rgba::hex(0x1D1929),
        surface_hover: Rgba::hex(0x262136),
        text_primary: Rgba::hex(0xF7F2EE),
        text_secondary: Rgba::hex(0xBDB4C8),
        text_tertiary: Rgba::hex(0x958CA3),
        text_disabled: Rgba::hex(0x6A6377),
        border_hairline: Rgba::hex(0x2E2840),
        border_strong: Rgba::hex(0x4A4160),
        border_control: Rgba::hex(0x756B8C),
        border_control_glass: Rgba::hex(0x8A80A0),
        focus_ring: Rgba::hex(0x5EEAF4),
        sunset: Rgba::hex(0xFFA27A),
        coral: Rgba::hex(0xFF7F8E),
        magenta: Rgba::hex(0xFF5FA2),
        accent: Rgba::hex(0x4FE3F0),
        on_accent: Rgba::hex(0x14090C),
        success: Rgba::hex(0x3DDC97),
        warning: Rgba::hex(0xFFC24B),
        danger: Rgba::hex(0xFF4D5E),
        danger_text: Rgba::hex(0xFF7A86),
        glass_tint_sheet: Rgba::hex(0x15121F).with_alpha(GLASS_A),
        glass_tint_full: Rgba::hex(0x0D0B14).with_alpha(GLASS_A),
        glass_worst_case: Rgba::hex(0x292732),
        focus_fill: Rgba::hex(0x5EEAF4).with_alpha(26),
        focus_glow: Rgba::hex(0x5EEAF4).with_alpha(89),
        play_glow: Rgba::hex(0xFF5FA2).with_alpha(89),
    };

    /// The palette for a `LARP_OVERLAY_THEME` value; none (or no usable colour) keeps LMB's.
    pub fn from_theme(theme: Option<&str>) -> Self {
        let mut tokens = std::collections::HashMap::new();
        for part in theme.unwrap_or("").split(';').skip(1) {
            if let Some((key, value)) = part.split_once('=') {
                if let Some(colour) = parse_hex(value) {
                    tokens.insert(key.trim().to_ascii_lowercase(), colour);
                }
            }
        }
        if tokens.is_empty() {
            return Self::LMB;
        }
        let l = Self::LMB;
        let t = |key: &str, fallback: Rgba| tokens.get(key).copied().unwrap_or(fallback);
        let bg = t("bg", l.surface_base);
        let raised = t("bg_elevated", l.surface_raised);
        let surface = t("surface", l.surface_overlay);
        let hover = t("surface_hover", l.surface_hover);
        let fg = t("fg", l.text_primary);
        let muted = t("fg_muted", l.text_secondary);
        let subtle = t("fg_subtle", l.text_tertiary);
        let strong = t("border_strong", l.border_strong);
        let accent = t("accent", l.accent);
        let warn = t("warn", l.warning);
        let danger = t("danger", l.danger);
        let black = Rgba::hex(0x000000);
        Self {
            surface_void: bg.mix_srgb(black, 0.45),
            surface_base: bg,
            surface_raised: raised,
            surface_overlay: surface,
            surface_hover: hover,
            text_primary: fg,
            text_secondary: muted,
            text_tertiary: subtle,
            text_disabled: subtle.mix_srgb(bg, 0.4),
            border_hairline: t("border", l.border_hairline),
            border_strong: strong,
            border_control: strong.mix_srgb(muted, 0.4),
            border_control_glass: strong.mix_srgb(muted, 0.55),
            focus_ring: accent.mix_srgb(Rgba::hex(0xFFFFFF), 0.12),
            sunset: accent.mix_srgb(warn, 0.5),
            coral: accent.mix_srgb(danger, 0.45),
            magenta: accent,
            accent,
            on_accent: t("accent_fg", l.on_accent),
            success: t("ok", l.success),
            warning: warn,
            danger,
            danger_text: danger.mix_srgb(fg, 0.2),
            glass_tint_sheet: raised.with_alpha(GLASS_A),
            glass_tint_full: bg.with_alpha(GLASS_A),
            glass_worst_case: hover.mix_srgb(fg, 0.03),
            focus_fill: accent.with_alpha(26),
            focus_glow: accent.with_alpha(89),
            play_glow: accent.with_alpha(89),
        }
    }
}

fn parse_hex(value: &str) -> Option<Rgba> {
    let hex = value.trim().strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    u32::from_str_radix(hex, 16).ok().map(Rgba::hex)
}

/// This run's palette, read once from `LARP_OVERLAY_THEME`.
pub fn palette() -> &'static Palette {
    static PALETTE: std::sync::OnceLock<Palette> = std::sync::OnceLock::new();
    PALETTE.get_or_init(|| Palette::from_theme(std::env::var("LARP_OVERLAY_THEME").ok().as_deref()))
}

#[allow(non_snake_case)]
pub mod vd {
    use super::{Rgba, palette};

    macro_rules! themed {
        ($($name:ident => $field:ident),* $(,)?) => {
            $(#[inline] pub fn $name() -> Rgba { palette().$field })*
        };
    }

    themed! {
        SURFACE_VOID => surface_void,
        SURFACE_BASE => surface_base,
        SURFACE_RAISED => surface_raised,
        SURFACE_OVERLAY => surface_overlay,
        SURFACE_HOVER => surface_hover,
        TEXT_PRIMARY => text_primary,
        TEXT_SECONDARY => text_secondary,
        TEXT_TERTIARY => text_tertiary,
        TEXT_DISABLED => text_disabled,
        BORDER_HAIRLINE => border_hairline,
        BORDER_STRONG => border_strong,
        BORDER_CONTROL => border_control,
        BORDER_CONTROL_GLASS => border_control_glass,
        FOCUS_RING => focus_ring,
        ACCENT_SUNSET => sunset,
        ACCENT_CORAL => coral,
        ACCENT_MAGENTA => magenta,
        ACCENT_CYAN => accent,
        ON_ACCENT => on_accent,
        STATUS_SUCCESS => success,
        STATUS_WARNING => warning,
        STATUS_DANGER => danger,
        STATUS_DANGER_TEXT => danger_text,
        GLASS_TINT_SHEET => glass_tint_sheet,
        GLASS_TINT_FULL => glass_tint_full,
        GLASS_WORST_CASE => glass_worst_case,
        FOCUS_FILL => focus_fill,
        FOCUS_GLOW => focus_glow,
        PLAY_GLOW => play_glow,
    }

    pub fn SUNSET_STOPS() -> [Rgba; 3] {
        let p = palette();
        [p.sunset, p.coral, p.magenta]
    }
    pub const SUNSET_ANGLE_DEG: f32 = 135.0;

    pub const STATUS_INFO: Rgba = Rgba::hex(0x6CB8FF);
    pub const STATUS_EXPERIMENTAL: Rgba = Rgba::hex(0xB79CFF);

    pub const GLASS_DIM: f32 = 0.35;
    pub const GLASS_TINT_ALPHA: f32 = 0.86;
    pub const GLASS_EDGE: Rgba = Rgba {
        r: 255,
        g: 255,
        b: 255,
        a: 20,
    };
    pub const SHEEN_MIN: f32 = 0.04;
    pub const SHEEN_MAX: f32 = 0.10;

    pub const RADIUS_XS: f32 = 6.0;
    pub const RADIUS_S: f32 = 10.0;
    pub const RADIUS_M: f32 = 14.0;
    pub const RADIUS_L: f32 = 20.0;
    pub const RADIUS_PILL: f32 = 999.0;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringToken {
    pub name: &'static str,
    pub k: f64,
    pub zeta: f64,
}

pub const SPRING_FOCUS: SpringToken = SpringToken {
    name: "vd.spring.focus",
    k: 1400.0,
    zeta: 1.0,
};
pub const SPRING_SNAP: SpringToken = SpringToken {
    name: "vd.spring.snap",
    k: 900.0,
    zeta: 0.82,
};
pub const SPRING_TOGGLE: SpringToken = SpringToken {
    name: "vd.spring.toggle",
    k: 1000.0,
    zeta: 0.70,
};
pub const SPRING_SHEET: SpringToken = SpringToken {
    name: "vd.spring.sheet",
    k: 380.0,
    zeta: 0.90,
};
pub const SPRING_TOAST: SpringToken = SpringToken {
    name: "vd.spring.toast",
    k: 520.0,
    zeta: 0.72,
};
pub const SPRING_PAGE: SpringToken = SpringToken {
    name: "vd.spring.page",
    k: 260.0,
    zeta: 1.0,
};
pub const SPRING_GENTLE: SpringToken = SpringToken {
    name: "vd.spring.gentle",
    k: 170.0,
    zeta: 1.0,
};

pub const SPRINGS: [SpringToken; 7] = [
    SPRING_FOCUS,
    SPRING_SNAP,
    SPRING_TOGGLE,
    SPRING_SHEET,
    SPRING_TOAST,
    SPRING_PAGE,
    SPRING_GENTLE,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeToken {
    pub size: f32,
    pub line: f32,
    pub semibold: bool,
}

pub mod ty {
    use super::TypeToken;

    pub const DISPLAY: TypeToken = TypeToken {
        size: 48.0,
        line: 52.0,
        semibold: true,
    };
    pub const TITLE_L: TypeToken = TypeToken {
        size: 28.0,
        line: 34.0,
        semibold: true,
    };
    pub const TITLE_M: TypeToken = TypeToken {
        size: 21.0,
        line: 28.0,
        semibold: true,
    };
    pub const LABEL: TypeToken = TypeToken {
        size: 17.0,
        line: 24.0,
        semibold: true,
    };
    pub const BODY: TypeToken = TypeToken {
        size: 16.0,
        line: 24.0,
        semibold: false,
    };
    pub const CAPTION: TypeToken = TypeToken {
        size: 15.0,
        line: 20.0,
        semibold: false,
    };
    pub const OVERLINE: TypeToken = TypeToken {
        size: 13.0,
        line: 16.0,
        semibold: true,
    };

    pub const TV_DISPLAY: TypeToken = TypeToken {
        size: 72.0,
        line: 76.0,
        semibold: true,
    };
    pub const TV_TITLE_L: TypeToken = TypeToken {
        size: 44.0,
        line: 50.0,
        semibold: true,
    };
    pub const TV_TITLE_M: TypeToken = TypeToken {
        size: 34.0,
        line: 40.0,
        semibold: true,
    };
    pub const TV_LABEL: TypeToken = TypeToken {
        size: 30.0,
        line: 36.0,
        semibold: true,
    };
    pub const TV_BODY: TypeToken = TypeToken {
        size: 28.0,
        line: 36.0,
        semibold: false,
    };
    pub const TV_CAPTION: TypeToken = TypeToken {
        size: 28.0,
        line: 34.0,
        semibold: false,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_04_hex_values_are_exact() {
        assert_eq!(vd::SURFACE_VOID(), Rgba::hex(0x07060B));
        assert_eq!(vd::SURFACE_BASE(), Rgba::hex(0x0D0B14));
        assert_eq!(vd::SURFACE_RAISED(), Rgba::hex(0x15121F));
        assert_eq!(vd::SURFACE_OVERLAY(), Rgba::hex(0x1D1929));
        assert_eq!(vd::TEXT_PRIMARY(), Rgba::hex(0xF7F2EE));
        assert_eq!(vd::TEXT_SECONDARY(), Rgba::hex(0xBDB4C8));
        assert_eq!(vd::TEXT_TERTIARY(), Rgba::hex(0x958CA3));
        assert_eq!(vd::BORDER_CONTROL(), Rgba::hex(0x756B8C));
        assert_eq!(vd::FOCUS_RING(), Rgba::hex(0x5EEAF4));
        assert_eq!(
            vd::SUNSET_STOPS(),
            [
                Rgba::hex(0xFFA27A),
                Rgba::hex(0xFF7F8E),
                Rgba::hex(0xFF5FA2)
            ]
        );
        assert_eq!(vd::ON_ACCENT(), Rgba::hex(0x14090C));
        assert_eq!(
            [
                vd::STATUS_SUCCESS(),
                vd::STATUS_INFO,
                vd::STATUS_WARNING(),
                vd::STATUS_DANGER(),
                vd::STATUS_EXPERIMENTAL
            ],
            [
                Rgba::hex(0x3DDC97),
                Rgba::hex(0x6CB8FF),
                Rgba::hex(0xFFC24B),
                Rgba::hex(0xFF4D5E),
                Rgba::hex(0xB79CFF)
            ]
        );
    }

    #[test]
    fn glass_tint_alpha_is_086() {
        assert_eq!(
            (vd::GLASS_TINT_ALPHA * 255.0).round() as u8,
            vd::GLASS_TINT_SHEET().a
        );
    }

    #[test]
    fn spring_tokens_match_report_05() {
        let table: Vec<(f64, f64)> = SPRINGS.iter().map(|s| (s.k, s.zeta)).collect();
        assert_eq!(
            table,
            vec![
                (1400.0, 1.0),
                (900.0, 0.82),
                (1000.0, 0.70),
                (380.0, 0.90),
                (520.0, 0.72),
                (260.0, 1.0),
                (170.0, 1.0)
            ]
        );
    }

    #[test]
    fn report_04_contrast_claims_hold() {
        let raised = vd::SURFACE_RAISED();
        assert!((contrast_ratio(vd::TEXT_PRIMARY(), raised) - 16.60).abs() < 0.05);
        assert!((contrast_ratio(vd::TEXT_TERTIARY(), raised) - 5.76).abs() < 0.05);
        assert!((contrast_ratio(vd::TEXT_TERTIARY(), vd::GLASS_WORST_CASE()) - 4.58).abs() < 0.05);
        assert!(contrast_ratio(vd::ON_ACCENT(), vd::ACCENT_MAGENTA()) > 6.8);
    }

    #[test]
    fn no_theme_keeps_the_lmb_palette() {
        assert_eq!(Palette::from_theme(None), Palette::LMB);
        assert_eq!(Palette::from_theme(Some("  ")), Palette::LMB);
        assert_eq!(Palette::LMB.accent, Rgba::hex(0x4FE3F0));
        assert_eq!(Palette::LMB.surface_raised, Rgba::hex(0x15121F));
    }

    #[test]
    fn launcher_theme_tokens_drive_the_palette() {
        let p = Palette::from_theme(Some(
            "moka;bg=#0f0e13;bg_elevated=#15141b;surface=#1d1b24;surface_hover=#26232f;fg=#f4f1f7;accent=#ff5fa2;accent_fg=#1a0610;ok=#5fd38d",
        ));
        assert_eq!(p.surface_base, Rgba::hex(0x0F0E13));
        assert_eq!(p.surface_raised, Rgba::hex(0x15141B));
        assert_eq!(p.surface_overlay, Rgba::hex(0x1D1B24));
        assert_eq!(p.surface_hover, Rgba::hex(0x26232F));
        assert_eq!(p.text_primary, Rgba::hex(0xF4F1F7));
        assert_eq!(p.accent, Rgba::hex(0xFF5FA2));
        assert_eq!(p.on_accent, Rgba::hex(0x1A0610));
        assert_eq!(p.success, Rgba::hex(0x5FD38D));
        assert_eq!(p.glass_tint_sheet, Rgba::hex(0x15141B).with_alpha(219));
        assert_eq!(p.focus_fill, Rgba::hex(0xFF5FA2).with_alpha(26));
    }

    #[test]
    fn bad_theme_values_are_ignored() {
        let p = Palette::from_theme(Some("x;bg=zzz;accent=#12345;fg=#ABCDEF"));
        assert_eq!(p.surface_base, Palette::LMB.surface_base);
        assert_eq!(p.accent, Palette::LMB.accent);
        assert_eq!(p.text_primary, Rgba::hex(0xABCDEF));
    }

    #[test]
    fn pack_round_trips() {
        let c = Rgba {
            r: 1,
            g: 2,
            b: 3,
            a: 4,
        };
        assert_eq!(Rgba::unpack(c.pack()), c);
        assert_eq!(c.pack(), 0x04030201);
    }
}
