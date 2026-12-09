//! A139 (Launcher 3.0, Settings > Themes): every colour scheme the launcher ships, one table per theme. The GUI
//! reads the chosen theme's colours every frame, so a change shows at once.
//!
//! **Original** is the launcher's palette since 2.0 (purple on black, unchanged). The other four follow the
//! tester's descriptions of the 2026-12-09 mockups; their exact values are this file's until the mockup's own
//! table replaces them.

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// Window background, cards, input fields, menus, raised controls.
    pub page: [u8; 3],
    pub card: [u8; 3],
    pub field: [u8; 3],
    pub menu: [u8; 3],
    pub raised: [u8; 3],
    /// Lines between things, control edges.
    pub line: [u8; 3],
    pub edge: [u8; 3],
    /// Text, strongest to faintest.
    pub ink: [u8; 3],
    pub silver: [u8; 3],
    pub muted: [u8; 3],
    pub faint: [u8; 3],
    /// The accent: selected things, links, main buttons, the logo's highlight.
    pub accent: [u8; 3],
    pub accent_text: [u8; 3],
    pub fill: [u8; 3],
    pub fill_hover: [u8; 3],
    pub selection: [u8; 3],
    pub hover: [u8; 3],
    pub neon: [u8; 3],
    pub warn: [u8; 3],
    pub bad: [u8; 3],
    pub good: [u8; 3],
    /// A light theme (egui's light widgets, dark text on light).
    pub light: bool,
}

const fn rgb(v: u32) -> [u8; 3] {
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}

pub const ORIGINAL: Palette = Palette {
    page: rgb(0x0B0B0D),
    card: rgb(0x101013),
    field: rgb(0x0B0B0D),
    menu: rgb(0x15161A),
    raised: rgb(0x16171B),
    line: rgb(0x26272C),
    edge: rgb(0x3A3B43),
    ink: rgb(0xE4E5EA),
    silver: rgb(0xC3C5CE),
    muted: rgb(0x9C9EA8),
    faint: rgb(0x6B6D76),
    accent: rgb(0x5E3A96),
    accent_text: rgb(0xB79CF0),
    fill: rgb(0x4B2A7B),
    fill_hover: rgb(0x563290),
    selection: rgb(0x2A2238),
    hover: rgb(0x1E1F25),
    neon: rgb(0xB57BFF),
    warn: rgb(0xFF8040),
    bad: rgb(0xFF5C6C),
    good: rgb(0x8FE3A8),
    light: false,
};

/// Lighter grey-blue.
pub const SLATE: Palette = Palette {
    page: rgb(0x1E2430),
    card: rgb(0x252C3A),
    field: rgb(0x1A202B),
    menu: rgb(0x2A3242),
    raised: rgb(0x2C3445),
    line: rgb(0x384255),
    edge: rgb(0x4C576D),
    ink: rgb(0xEEF1F6),
    silver: rgb(0xCDD3DE),
    muted: rgb(0xA3ACBD),
    faint: rgb(0x77819A),
    accent: rgb(0x4F7BC9),
    accent_text: rgb(0x9FC0F5),
    fill: rgb(0x3E66AD),
    fill_hover: rgb(0x4A74BD),
    selection: rgb(0x2F3C55),
    hover: rgb(0x303A4C),
    neon: rgb(0x8DB6FF),
    warn: rgb(0xF5A04A),
    bad: rgb(0xF26D7A),
    good: rgb(0x8FD9A8),
    light: false,
};

/// Light.
pub const DAYLIGHT: Palette = Palette {
    page: rgb(0xF4F4F7),
    card: rgb(0xFFFFFF),
    field: rgb(0xF7F7FA),
    menu: rgb(0xFFFFFF),
    raised: rgb(0xECECF1),
    line: rgb(0xDDDDE4),
    edge: rgb(0xC3C3CF),
    ink: rgb(0x16161C),
    silver: rgb(0x34343E),
    muted: rgb(0x5C5C68),
    faint: rgb(0x8A8A96),
    accent: rgb(0x6A3FB5),
    accent_text: rgb(0x5A2FA5),
    fill: rgb(0x6A3FB5),
    fill_hover: rgb(0x7A4CC8),
    selection: rgb(0xE6DCF7),
    hover: rgb(0xEDEAF4),
    neon: rgb(0x7B45D6),
    warn: rgb(0xC25E0E),
    bad: rgb(0xC8303F),
    good: rgb(0x1F8A4C),
    light: true,
};

/// Warm purple, pink buttons.
pub const LEONIDA_DUSK: Palette = Palette {
    page: rgb(0x1C1224),
    card: rgb(0x24182F),
    field: rgb(0x180F1F),
    menu: rgb(0x2B1D38),
    raised: rgb(0x2D1F3A),
    line: rgb(0x3B2A4A),
    edge: rgb(0x55406A),
    ink: rgb(0xF6EAF2),
    silver: rgb(0xE0CCDD),
    muted: rgb(0xB89DB5),
    faint: rgb(0x86708A),
    accent: rgb(0xD94F8C),
    accent_text: rgb(0xFF9CC6),
    fill: rgb(0xC9407C),
    fill_hover: rgb(0xDB4F8D),
    selection: rgb(0x40243F),
    hover: rgb(0x33233F),
    neon: rgb(0xFF7AB8),
    warn: rgb(0xFFA552),
    bad: rgb(0xFF5C6C),
    good: rgb(0x8FE3A8),
    light: false,
};

/// Dark grey; red only for the main actions, the selected tab, row and filters, the logo and bad ping.
pub const WARMING: Palette = Palette {
    page: rgb(0x161616),
    card: rgb(0x1E1E1E),
    field: rgb(0x141414),
    menu: rgb(0x242424),
    raised: rgb(0x262626),
    line: rgb(0x323232),
    edge: rgb(0x474747),
    ink: rgb(0xEDEDED),
    silver: rgb(0xCFCFCF),
    muted: rgb(0xA0A0A0),
    faint: rgb(0x707070),
    accent: rgb(0xB3261E),
    accent_text: rgb(0xD9574F),
    fill: rgb(0xA8231C),
    fill_hover: rgb(0xBF2C23),
    selection: rgb(0x3A2321),
    hover: rgb(0x2C2C2C),
    neon: rgb(0xE5483E),
    warn: rgb(0xE8A33D),
    bad: rgb(0xE5483E),
    good: rgb(0x7FCF95),
    light: false,
};

/// Every theme, in the order the Settings page shows them: (name stored in launcher.toml, label, palette).
pub const THEMES: [(&str, &str, Palette); 5] = [
    ("original", "Original", ORIGINAL),
    ("slate", "Slate", SLATE),
    ("daylight", "Daylight", DAYLIGHT),
    ("leonida-dusk", "Leonida dusk", LEONIDA_DUSK),
    ("warming", "Warming", WARMING),
];

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// The chosen theme's colours.
pub fn current() -> &'static Palette {
    &THEMES[(CURRENT.load(Ordering::Relaxed) as usize).min(THEMES.len() - 1)].2
}

/// Chooses a theme by its stored name (unknown names: Original). Returns its index.
pub fn set(name: &str) -> usize {
    let i = THEMES.iter().position(|(n, _, _)| *n == name).unwrap_or(0);
    CURRENT.store(i as u8, Ordering::Relaxed);
    i
}

pub fn current_name() -> &'static str {
    THEMES[(CURRENT.load(Ordering::Relaxed) as usize).min(THEMES.len() - 1)].0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_resolve_and_original_is_the_default() {
        assert_eq!(set("nonsense"), 0);
        assert_eq!(current().page, ORIGINAL.page);
        assert_eq!(set("warming"), 4);
        assert_eq!(current_name(), "warming");
        assert!(THEMES.iter().filter(|t| t.2.light).count() == 1);
        set("original");
    }

    /// Text must stand out from its background in every theme (contrast ratio, WCAG formula).
    #[test]
    fn text_is_readable_in_every_theme() {
        fn lum(c: [u8; 3]) -> f64 {
            let f = |v: u8| {
                let v = v as f64 / 255.0;
                if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
        }
        fn ratio(a: [u8; 3], b: [u8; 3]) -> f64 {
            let (x, y) = (lum(a), lum(b));
            (x.max(y) + 0.05) / (x.min(y) + 0.05)
        }
        for (name, _, p) in THEMES {
            assert!(ratio(p.ink, p.page) >= 7.0, "{name}: ink");
            assert!(ratio(p.ink, p.card) >= 7.0, "{name}: ink on cards");
            assert!(ratio(p.muted, p.card) >= 4.5, "{name}: muted on cards");
            assert!(ratio(p.accent_text, p.card) >= 3.0, "{name}: accent text");
        }
    }
}
