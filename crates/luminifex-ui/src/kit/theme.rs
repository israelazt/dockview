//! Luminifex's colours in the kit's theme, so both draw with the same ones.

use fx_ui::draw::Rgba;
use fx_ui::tokens::{Theme as KitTheme, DARK, LIGHT};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::theme::{Appearance, Color, Theme};

fn rgba(c: Color) -> Rgba {
    let channel = |v: f32| (v * 255.0).round().clamp(0.0, 255.0) as u8;
    Rgba {
        r: channel(c.r),
        g: channel(c.g),
        b: channel(c.b),
        a: channel(c.a),
    }
}

/// The kit's theme for a screen of `mode`: the second panel is the mode's own.
pub fn kit_theme(theme: &Theme, mode: AppMode, scale: f32, animations: bool) -> KitTheme {
    let mut kit = match theme.appearance {
        Appearance::Dark => KitTheme::dark(scale),
        Appearance::Light => KitTheme::light(scale),
    };
    let p = &mut kit.palette;
    // What Luminifex does not name keeps the kit's value.
    let base = match theme.appearance {
        Appearance::Dark => DARK,
        Appearance::Light => LIGHT,
    };
    *p = base;
    p.background = rgba(theme.bg);
    p.panel = rgba(theme.panel);
    p.panel2 = rgba(theme.panel2(mode));
    p.text = rgba(theme.ink);
    p.text_secondary = rgba(theme.ink_dim);
    p.accent_text = rgba(theme.accent_ink);
    p.border = rgba(theme.field_border);
    p.warning_text = rgba(theme.alert_ink);
    p.accent = rgba(theme.accent);
    p.on_accent = rgba(theme.on_accent);
    p.rec = rgba(theme.rec);
    p.rec_dot = rgba(theme.rec_dot);
    p.fault = rgba(theme.fault);
    p.on_fault = rgba(theme.on_fault);
    p.ready_dot = rgba(theme.dot_ready);
    p.behind_video = rgba(theme.behind_video);
    kit.reduced_motion = !animations;
    kit
}
