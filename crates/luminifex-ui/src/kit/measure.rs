//! The kit's text rules answered with Luminifex's text system: widths, metrics
//! and where a long text is cut or wrapped.

use std::cell::RefCell;

use fx_ui::draw::{Font, Measure, Metrics, Weight as KitWeight};

use crate::text::{Face, TextSystem, Weight};

/// Saira has no Regular here: it is drawn with the Medium.
pub(super) fn weight_of(weight: KitWeight) -> Weight {
    match weight {
        KitWeight::Regular | KitWeight::Medium => Weight::Medium,
        KitWeight::SemiBold => Weight::SemiBold,
        KitWeight::Bold => Weight::Bold,
        KitWeight::ExtraBold => Weight::ExtraBold,
    }
}

/// Extra space after each letter, in physical pixels.
pub(super) fn tracking_of(font: Font) -> f32 {
    f32::from(font.size_px) * f32::from(font.tracking) / 1000.0
}

fn width_of(text: &mut TextSystem, s: &str, font: Font) -> f32 {
    let face = Face::Text(weight_of(font.weight));
    let shaped = text.shape(s, f32::from(font.size_px), face, font.tabular);
    shaped.width + tracking_of(font) * s.chars().count() as f32
}

/// `s` if it fits in `max` pixels; if not, as much of it as fits with "…".
pub(super) fn cut(text: &mut TextSystem, s: &str, font: Font, max: i32) -> String {
    let max = max as f32;
    if width_of(text, s, font).ceil() <= max {
        return s.to_owned();
    }
    let mut end = s.len();
    while let Some((at, _)) = s[..end].char_indices().next_back() {
        end = at;
        let candidate = format!("{}…", s[..end].trim_end());
        if width_of(text, &candidate, font).ceil() <= max {
            return candidate;
        }
    }
    "…".to_owned()
}

/// The lines of `s` broken at words to `max` pixels wide, at most `lines`; the
/// last one ends in "…" if there is more.
pub(super) fn wrap(
    text: &mut TextSystem,
    s: &str,
    font: Font,
    max: i32,
    lines: usize,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    let mut words = s.split_whitespace().peekable();
    while let Some(word) = words.next() {
        let candidate = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if line.is_empty() || width_of(text, &candidate, font).ceil() <= max as f32 {
            line = candidate;
            continue;
        }
        if out.len() + 1 >= lines {
            // No room for another line: this one takes the rest and is cut.
            let mut rest = format!("{line} {word}");
            for more in words.by_ref() {
                rest.push(' ');
                rest.push_str(more);
            }
            line = rest;
            break;
        }
        out.push(std::mem::replace(&mut line, word.to_owned()));
    }
    if !line.is_empty() {
        out.push(cut(text, &line, font, max));
    }
    out
}

/// Lends the text system to a component while it measures.
pub struct KitMeasure<'a>(RefCell<&'a mut TextSystem>);

impl<'a> KitMeasure<'a> {
    pub(super) fn new(text: &'a mut TextSystem) -> Self {
        Self(RefCell::new(text))
    }
}

impl Measure for KitMeasure<'_> {
    fn width(&self, text: &str, font: Font) -> i32 {
        width_of(&mut self.0.borrow_mut(), text, font).ceil() as i32
    }

    fn metrics(&self, font: Font) -> Metrics {
        let m = self
            .0
            .borrow_mut()
            .face_metrics(f32::from(font.size_px), weight_of(font.weight));
        Metrics {
            ascent: m.ascent.round() as i32,
            descent: m.descent.round() as i32,
            cap_height: m.cap_height.round() as i32,
        }
    }

    fn wrapped_height(&self, text: &str, font: Font, width: i32, line_height: i32) -> i32 {
        let lines = wrap(&mut self.0.borrow_mut(), text, font, width, usize::MAX);
        lines.len().max(1) as i32 * line_height
    }
}
