//! Colour tokens for the dark and light themes.

/// Straight (non-premultiplied) RGBA colour, components in 0.0..=1.0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    /// Builds a colour from a `0xRRGGBB` value and an alpha.
    pub const fn hex(rgb: u32, alpha: f32) -> Self {
        Self {
            r: ((rgb >> 16) & 0xFF) as f32 / 255.0,
            g: ((rgb >> 8) & 0xFF) as f32 / 255.0,
            b: (rgb & 0xFF) as f32 / 255.0,
            a: alpha,
        }
    }

    pub const fn with_alpha(self, a: f32) -> Self {
        Self { a, ..self }
    }

    pub fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }

    /// WCAG relative luminance of the colour, ignoring alpha.
    pub fn luminance(self) -> f32 {
        fn channel(c: f32) -> f32 {
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(self.r) + 0.7152 * channel(self.g) + 0.0722 * channel(self.b)
    }
}

/// WCAG contrast ratio between two colours (1.0 – 21.0).
pub fn contrast_ratio(a: Color, b: Color) -> f32 {
    let (la, lb) = (a.luminance(), b.luminance());
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

pub use crate::settings::ThemeMode;

/// A resolved theme (never "auto").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appearance {
    Dark,
    Light,
}

/// Resolving the stored preference against the system appearance.
pub trait ThemeModeExt {
    fn resolve(self, system: Appearance) -> Appearance;
}

impl ThemeModeExt for ThemeMode {
    /// Resolves the preference given the system appearance.
    fn resolve(self, system: Appearance) -> Appearance {
        match self {
            Self::Auto => system,
            Self::Dark => Appearance::Dark,
            Self::Light => Appearance::Light,
        }
    }
}

/// Semantic colours used by the interface: the tokens of the Arena design
/// (`design/guia-de-rediseño.md`, §5.1). The fields after the tokens are the
/// old names, each pointing at a token while the screens move over; they go in
/// the last block of `docs/ARENA_PLAN.md`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    pub appearance: Appearance,
    // ---- Arena tokens ----
    /// `fondo`: behind everything.
    pub bg: Color,
    /// `panel`.
    pub panel: Color,
    /// `panel-visor`: pieces over the picture of the Viewer.
    pub panel_viewer: Color,
    /// `panel2-creador`.
    pub panel2_creator: Color,
    /// `panel2-estudio` (also Settings and the Viewer).
    pub panel2_studio: Color,
    /// `franja`: the stripes of "no signal".
    pub stripe: Color,
    /// `texto`.
    pub ink: Color,
    /// `texto-sec`.
    pub ink_dim: Color,
    /// `acento-texto`: the accent where it is a text, a bar or a line.
    pub accent_ink: Color,
    /// `borde`: the outline of a field.
    pub field_border: Color,
    /// `alerta-texto`.
    pub alert_ink: Color,
    /// `acento`: the accent as a fill.
    pub accent: Color,
    /// `tinta-acento`: text over `accent`.
    pub on_accent: Color,
    /// `grabar`.
    pub rec: Color,
    /// `punto-grabar`.
    pub rec_dot: Color,
    /// `fallo`: the fill of the fault notice.
    pub fault: Color,
    /// Text over `fault`.
    pub on_fault: Color,
    /// `punto-desconectado`.
    pub dot_off: Color,
    /// `punto-listo`.
    pub dot_ready: Color,
    /// `tras-video`: the bands around the picture.
    pub behind_video: Color,
    /// Text over `rec`.
    pub on_rec: Color,
    // ---- Old names, pointing at tokens ----
    pub surface: Color,
    pub surface_solid: Color,
    pub border: Color,
    pub text: Color,
    pub text_dim: Color,
    pub live: Color,
    pub error: Color,
    pub warn: Color,
    pub track: Color,
    pub hover: Color,
    pub segment_track: Color,
    pub segment_active: Color,
    pub shadow: Color,
    pub chrome: Color,
    pub chrome_line: Color,
    pub chip: Color,
    pub chip_line: Color,
    pub backdrop: Color,
    pub brand: Color,
    pub on_brand: Color,
}

/// The tokens that do not change with the theme.
const ACCENT: Color = Color::hex(0x00E5A8, 1.0);
const ON_ACCENT: Color = Color::hex(0x04231A, 1.0);
const REC: Color = Color::hex(0xC9302A, 1.0);
const REC_DOT: Color = Color::hex(0xF0473C, 1.0);
const FAULT: Color = Color::hex(0xFFB45C, 1.0);
const ON_FAULT: Color = Color::hex(0x2B1600, 1.0);
const DOT_OFF: Color = Color::hex(0xE08A1E, 1.0);
const DOT_READY: Color = Color::hex(0x00A87B, 1.0);
const BEHIND_VIDEO: Color = Color::hex(0x05090D, 1.0);
const ON_REC: Color = Color::hex(0xFFFFFF, 1.0);

impl Theme {
    pub fn for_appearance(appearance: Appearance) -> Self {
        match appearance {
            Appearance::Dark => Self::dark(),
            Appearance::Light => Self::light(),
        }
    }

    /// The panel that sits behind the controls of `mode`.
    pub fn panel2(&self, mode: crate::navigation::AppMode) -> Color {
        match mode {
            crate::navigation::AppMode::Creator => self.panel2_creator,
            _ => self.panel2_studio,
        }
    }

    pub const fn dark() -> Self {
        Self::build(
            Appearance::Dark,
            Tokens {
                bg: 0x0A121A,
                panel: 0x142230,
                panel_viewer: 0x0D1822,
                panel2_creator: 0x0E1923,
                panel2_studio: 0x22364A,
                stripe: 0x101C27,
                ink: 0xF2F8FB,
                ink_dim: 0xA3B4C0,
                accent_ink: 0x00E5A8,
                field_border: 0x7C90A0,
                alert_ink: 0xFFB45C,
            },
        )
    }

    pub const fn light() -> Self {
        Self::build(
            Appearance::Light,
            Tokens {
                bg: 0xD5E0E6,
                panel: 0xFFFFFF,
                panel_viewer: 0xFFFFFF,
                panel2_creator: 0xE6EDF1,
                panel2_studio: 0xBFCFD8,
                stripe: 0xC6D4DC,
                ink: 0x0D1A24,
                ink_dim: 0x465663,
                accent_ink: 0x00583F,
                field_border: 0x5C6E7B,
                alert_ink: 0x8A3B00,
            },
        )
    }

    const fn build(appearance: Appearance, t: Tokens) -> Self {
        let panel = Color::hex(t.panel, 1.0);
        let ink = Color::hex(t.ink, 1.0);
        let none = ink.with_alpha(0.0);
        Self {
            appearance,
            bg: Color::hex(t.bg, 1.0),
            panel,
            panel_viewer: Color::hex(t.panel_viewer, 1.0),
            panel2_creator: Color::hex(t.panel2_creator, 1.0),
            panel2_studio: Color::hex(t.panel2_studio, 1.0),
            stripe: Color::hex(t.stripe, 1.0),
            ink,
            ink_dim: Color::hex(t.ink_dim, 1.0),
            accent_ink: Color::hex(t.accent_ink, 1.0),
            field_border: Color::hex(t.field_border, 1.0),
            alert_ink: Color::hex(t.alert_ink, 1.0),
            accent: ACCENT,
            on_accent: ON_ACCENT,
            rec: REC,
            rec_dot: REC_DOT,
            fault: FAULT,
            on_fault: ON_FAULT,
            dot_off: DOT_OFF,
            dot_ready: DOT_READY,
            behind_video: BEHIND_VIDEO,
            on_rec: ON_REC,
            surface: panel,
            surface_solid: panel,
            border: Color::hex(t.field_border, 1.0),
            text: ink,
            text_dim: Color::hex(t.ink_dim, 1.0),
            live: DOT_READY,
            // Red stays apart from amber until the fault notice replaces the badge.
            error: REC_DOT,
            warn: Color::hex(t.alert_ink, 1.0),
            track: Color::hex(t.panel2_studio, 1.0),
            hover: ink.with_alpha(0.08),
            segment_track: Color::hex(t.panel2_studio, 1.0),
            segment_active: ACCENT,
            shadow: none,
            chrome: panel,
            chrome_line: none,
            chip: panel,
            chip_line: none,
            backdrop: Color::hex(t.bg, 1.0),
            brand: ACCENT,
            on_brand: ON_ACCENT,
        }
    }
}

/// The values of the tokens that change with the theme.
struct Tokens {
    bg: u32,
    panel: u32,
    panel_viewer: u32,
    panel2_creator: u32,
    panel2_studio: u32,
    stripe: u32,
    ink: u32,
    ink_dim: u32,
    accent_ink: u32,
    field_border: u32,
    alert_ink: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_parses_channels() {
        let c = Color::hex(0xFF8000, 0.5);
        assert_eq!((c.r, c.a), (1.0, 0.5));
        assert!((c.g - 128.0 / 255.0).abs() < 1e-6);
        assert_eq!(c.b, 0.0);
    }

    #[test]
    fn contrast_of_black_on_white_is_21() {
        let ratio = contrast_ratio(Color::hex(0x000000, 1.0), Color::hex(0xFFFFFF, 1.0));
        assert!((ratio - 21.0).abs() < 0.01);
    }

    fn themes() -> [Theme; 2] {
        [Theme::dark(), Theme::light()]
    }

    #[test]
    fn the_tokens_are_the_guides_values() {
        let hex = |c: Color| {
            let byte = |v: f32| (v * 255.0).round() as u32;
            (byte(c.r) << 16) | (byte(c.g) << 8) | byte(c.b)
        };
        let (d, l) = (Theme::dark(), Theme::light());
        let table = [
            ("bg", hex(d.bg), 0x0A121A, hex(l.bg), 0xD5E0E6),
            ("panel", hex(d.panel), 0x142230, hex(l.panel), 0xFFFFFF),
            (
                "panel_viewer",
                hex(d.panel_viewer),
                0x0D1822,
                hex(l.panel_viewer),
                0xFFFFFF,
            ),
            (
                "panel2_creator",
                hex(d.panel2_creator),
                0x0E1923,
                hex(l.panel2_creator),
                0xE6EDF1,
            ),
            (
                "panel2_studio",
                hex(d.panel2_studio),
                0x22364A,
                hex(l.panel2_studio),
                0xBFCFD8,
            ),
            ("stripe", hex(d.stripe), 0x101C27, hex(l.stripe), 0xC6D4DC),
            ("ink", hex(d.ink), 0xF2F8FB, hex(l.ink), 0x0D1A24),
            (
                "ink_dim",
                hex(d.ink_dim),
                0xA3B4C0,
                hex(l.ink_dim),
                0x465663,
            ),
            (
                "accent_ink",
                hex(d.accent_ink),
                0x00E5A8,
                hex(l.accent_ink),
                0x00583F,
            ),
            (
                "field_border",
                hex(d.field_border),
                0x7C90A0,
                hex(l.field_border),
                0x5C6E7B,
            ),
            (
                "alert_ink",
                hex(d.alert_ink),
                0xFFB45C,
                hex(l.alert_ink),
                0x8A3B00,
            ),
            ("accent", hex(d.accent), 0x00E5A8, hex(l.accent), 0x00E5A8),
            (
                "on_accent",
                hex(d.on_accent),
                0x04231A,
                hex(l.on_accent),
                0x04231A,
            ),
            ("rec", hex(d.rec), 0xC9302A, hex(l.rec), 0xC9302A),
            (
                "rec_dot",
                hex(d.rec_dot),
                0xF0473C,
                hex(l.rec_dot),
                0xF0473C,
            ),
            ("fault", hex(d.fault), 0xFFB45C, hex(l.fault), 0xFFB45C),
            (
                "on_fault",
                hex(d.on_fault),
                0x2B1600,
                hex(l.on_fault),
                0x2B1600,
            ),
            (
                "dot_off",
                hex(d.dot_off),
                0xE08A1E,
                hex(l.dot_off),
                0xE08A1E,
            ),
            (
                "dot_ready",
                hex(d.dot_ready),
                0x00A87B,
                hex(l.dot_ready),
                0x00A87B,
            ),
            (
                "behind_video",
                hex(d.behind_video),
                0x05090D,
                hex(l.behind_video),
                0x05090D,
            ),
            ("on_rec", hex(d.on_rec), 0xFFFFFF, hex(l.on_rec), 0xFFFFFF),
        ];
        for (name, dark, want_dark, light, want_light) in table {
            assert_eq!(dark, want_dark, "{name} dark");
            assert_eq!(light, want_light, "{name} light");
        }
    }

    #[test]
    fn each_mode_has_its_second_panel() {
        use crate::navigation::AppMode;
        let t = Theme::dark();
        assert_eq!(t.panel2(AppMode::Creator), t.panel2_creator);
        assert_eq!(t.panel2(AppMode::Studio), t.panel2_studio);
        assert_eq!(t.panel2(AppMode::Settings), t.panel2_studio);
        assert_eq!(t.panel2(AppMode::Viewer), t.panel2_studio);
    }

    #[test]
    fn the_text_is_readable_on_every_background_in_both_themes() {
        for t in themes() {
            for text in [t.ink, t.ink_dim] {
                for ground in [
                    t.bg,
                    t.panel,
                    t.panel_viewer,
                    t.panel2_creator,
                    t.panel2_studio,
                ] {
                    let ratio = contrast_ratio(text, ground);
                    assert!(ratio >= 4.5, "{:?} {ratio:.2}", t.appearance);
                }
            }
        }
    }

    #[test]
    fn the_accent_and_the_alerts_are_readable_as_text() {
        for t in themes() {
            for ground in [t.bg, t.panel] {
                assert!(
                    contrast_ratio(t.accent_ink, ground) >= 4.5,
                    "{:?}",
                    t.appearance
                );
            }
            assert!(
                contrast_ratio(t.alert_ink, t.panel) >= 4.5,
                "{:?}",
                t.appearance
            );
        }
    }

    #[test]
    fn the_text_over_a_fill_is_readable() {
        for t in themes() {
            assert!(contrast_ratio(t.on_accent, t.accent) >= 4.5);
            assert!(contrast_ratio(t.on_rec, t.rec) >= 4.5);
            assert!(contrast_ratio(t.on_fault, t.fault) >= 4.5);
            // The notice: the background of the window over the ink.
            assert!(contrast_ratio(t.bg, t.ink) >= 4.5);
        }
    }

    #[test]
    fn auto_follows_the_system_and_manual_overrides_it() {
        assert_eq!(
            ThemeMode::Auto.resolve(Appearance::Light),
            Appearance::Light
        );
        assert_eq!(ThemeMode::Auto.resolve(Appearance::Dark), Appearance::Dark);
        assert_eq!(ThemeMode::Dark.resolve(Appearance::Light), Appearance::Dark);
        assert_eq!(
            ThemeMode::Light.resolve(Appearance::Dark),
            Appearance::Light
        );
    }
}
