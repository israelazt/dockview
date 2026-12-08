use fx_ui::draw::{Align, DrawList, Font, Measure, Rect as KitRect, TextRun, Weight};
use fx_ui::tokens::Theme as KitTheme;
use luminifex_domain::navigation::AppMode;
use luminifex_domain::theme::Theme;

use super::*;

const INK: fx_ui::draw::Rgba = fx_ui::tokens::WHITE;

fn ui() -> Ui {
    let mut ui = Ui::new();
    ui.begin((1280, 720), 1.0);
    ui
}

/// The box of what was drawn: left, top, right, bottom.
fn bounds(ui: &Ui) -> [f32; 4] {
    ui.vertices().iter().fold(
        [f32::MAX, f32::MAX, f32::MIN, f32::MIN],
        |[l, t, r, b], v| {
            [
                l.min(v.pos[0]),
                t.min(v.pos[1]),
                r.max(v.pos[0]),
                b.max(v.pos[1]),
            ]
        },
    )
}

fn painted(text: &str, area: KitRect, run: TextRun) -> [f32; 4] {
    let mut ui = ui();
    let mut list = DrawList::default();
    list.text(area, text, run);
    ui.paint_kit(&list);
    bounds(&ui)
}

fn metrics(font: Font) -> fx_ui::draw::Metrics {
    let mut ui = ui();
    KitMeasure::new(&mut ui.text).metrics(font)
}

#[test]
fn the_baseline_is_where_the_contract_says() {
    let font = Font::ui(64, Weight::ExtraBold);
    let area = KitRect::new(100, 100, 300, 100);
    let [_, top, _, bottom] = painted("H", area, TextRun::new(font, INK).top());
    let m = metrics(font);
    let baseline = (area.y + m.ascent) as f32;
    assert!((bottom - baseline).abs() <= 1.0, "{bottom} {baseline}");
    assert!(
        (top - (baseline - m.cap_height as f32)).abs() <= 1.0,
        "{top}"
    );
}

#[test]
fn a_centred_capital_is_centred() {
    let font = Font::ui(64, Weight::Bold);
    let area = KitRect::new(0, 50, 300, 120);
    let [_, top, _, bottom] = painted("H", area, TextRun::new(font, INK));
    let above = top - area.y as f32;
    let below = (area.y + area.h) as f32 - bottom;
    assert!((above - below).abs() <= 1.5, "{above} {below}");
}

#[test]
fn a_long_text_is_cut_to_its_area() {
    let run = TextRun::new(Font::ui(20, Weight::SemiBold), INK);
    let area = KitRect::new(10, 10, 100, 30);
    let [left, _, right, _] = painted("a sentence far longer than its box", area, run);
    assert!(left >= 9.0 && right <= 111.0, "{left} {right}");
}

#[test]
fn an_aligned_text_ends_at_the_side_it_should() {
    let mut run = TextRun::new(Font::ui(20, Weight::SemiBold), INK);
    run.align = Align::End;
    let area = KitRect::new(0, 0, 400, 30);
    let [_, _, right, _] = painted("HH", area, run);
    assert!((right - 400.0).abs() <= 3.0, "{right}");
}

#[test]
fn letter_spacing_and_wrapping_are_measured_as_drawn() {
    let mut ui = ui();
    let measure = KitMeasure::new(&mut ui.text);
    let plain = Font::ui(20, Weight::SemiBold);
    let spaced = Font {
        tracking: 100,
        ..plain
    };
    assert_eq!(
        measure.width("HHHHH", spaced),
        measure.width("HHHHH", plain) + 10
    );
    let text = "one two three four five six seven eight";
    assert!(measure.wrapped_height(text, plain, 80, 24) > 48);
    assert_eq!(measure.wrapped_height(text, plain, 4000, 24), 24);
}

#[test]
fn every_icon_of_the_kit_is_in_the_cut_font() {
    let mut ui = ui();
    for (name, glyph) in fx_ui::assets::icons::KIT_ICONS {
        let shaped = ui.text.shape(&glyph.to_string(), 16.0, Face::Icons, false);
        assert!(
            shaped.glyphs.iter().all(|g| g.key.glyph_id != 0),
            "{name} is missing; add it to icons.rs and run tools/subset_fonts.py"
        );
    }
}

#[test]
fn the_kit_draws_with_luminifex_colours() {
    for theme in [Theme::dark(), Theme::light()] {
        for mode in [AppMode::Creator, AppMode::Studio] {
            let kit: KitTheme = kit_theme(&theme, mode, 1.0, true);
            let back = |c: fx_ui::draw::Rgba| f32::from(c.r) / 255.0;
            assert!((back(kit.palette.panel2) - theme.panel2(mode).r).abs() < 0.003);
            assert!((back(kit.palette.text) - theme.ink.r).abs() < 0.003);
        }
    }
}

#[test]
fn the_offset_and_the_scale_of_the_interface_apply() {
    let mut ui = Ui::new();
    ui.begin((2560, 1440), 2.0);
    assert_eq!(
        ui.kit_rect(crate::Rect::new(10.0, 20.0, 30.0, 40.0)),
        KitRect::new(20, 40, 60, 80)
    );
    ui.set_offset(5.0, 0.0);
    let mut list = DrawList::default();
    list.fill(KitRect::new(20, 40, 60, 80), INK);
    ui.paint_kit(&list);
    let [left, ..] = bounds(&ui);
    // The fill starts at 20 + 10 px of offset, less the quad's margin.
    assert!((left - 27.0).abs() <= 1.0, "{left}");
}
