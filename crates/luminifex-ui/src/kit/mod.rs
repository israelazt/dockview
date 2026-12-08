//! The bridge to Fexarium Kit: its components draw into a list in physical
//! pixels, and this paints that list with Luminifex's own quads, so the kit
//! goes over the video like everything else.
//!
//! Offsets, insets, clip and opacity of [`Ui`] apply to what the kit draws.

mod measure;
mod theme;

#[cfg(test)]
mod tests;

use fx_ui::draw::{Align, Draw, DrawList, Frame, Lines, Rect as KitRect, Rgba, TextRun, VAlign};
use fx_ui::tokens::Theme as KitTheme;
use luminifex_domain::theme::Color;

pub use measure::KitMeasure;
pub use theme::kit_theme;

use crate::text::Face;
use crate::{Rect, Ui};

fn color(c: Rgba) -> Color {
    let channel = |v: u8| f32::from(v) / 255.0;
    Color {
        r: channel(c.r),
        g: channel(c.g),
        b: channel(c.b),
        a: channel(c.a),
    }
}

impl Ui {
    /// A logical rectangle in the physical pixels the kit works in.
    pub fn kit_rect(&self, r: Rect) -> KitRect {
        let s = self.scale;
        let (x, y) = ((r.x * s).round() as i32, (r.y * s).round() as i32);
        let right = ((r.x + r.w) * s).round() as i32;
        let bottom = ((r.y + r.h) * s).round() as i32;
        KitRect::new(x, y, right - x, bottom - y)
    }

    /// Builds with the kit and paints the result. `draw` gets an empty frame,
    /// the text measure and the theme to hand to the components.
    pub fn kit<R>(
        &mut self,
        theme: &KitTheme,
        draw: impl FnOnce(&mut Frame<()>, &KitMeasure<'_>, &KitTheme) -> R,
    ) -> R {
        let mut frame = std::mem::take(&mut self.kit_frame);
        frame.clear();
        let result = draw(&mut frame, &KitMeasure::new(&mut self.text), theme);
        self.paint_kit(&frame.list);
        self.kit_frame = frame;
        result
    }

    /// Paints a kit list, its floating layer last.
    pub fn paint_kit(&mut self, list: &DrawList) {
        for item in list.items() {
            match *item {
                Draw::Fill { area, color: c } => {
                    let area = self.logical(area);
                    self.rect(area, color(c));
                }
                Draw::Text { area, span, run } => self.kit_text(area, list.str(span), run),
                Draw::Icon {
                    area,
                    glyph,
                    size_px,
                    color: c,
                } => {
                    let (cx, cy) = self.logical(area).center();
                    self.icon(glyph, cx, cy, f32::from(size_px) / self.scale, color(c));
                }
                Draw::Disc { area, color: c } => {
                    let area = self.logical(area);
                    let (cx, cy) = area.center();
                    self.disc(cx, cy, area.w.min(area.h), color(c));
                }
                Draw::Shape { span, color: c } => {
                    self.kit_shape(list.shape_points(span), color(c));
                }
            }
        }
    }

    fn logical(&self, r: KitRect) -> Rect {
        let s = self.scale;
        Rect::new(
            r.x as f32 / s,
            r.y as f32 / s,
            r.w as f32 / s,
            r.h as f32 / s,
        )
    }

    fn kit_text(&mut self, area: KitRect, text: &str, run: TextRun) {
        let (lines, step) = match run.lines {
            Lines::One => (
                vec![measure::cut(&mut self.text, text, run.font, area.w)],
                0,
            ),
            Lines::Wrap {
                line_height_px,
                max,
            } => {
                let max = usize::from(max.max(1));
                let lines = measure::wrap(&mut self.text, text, run.font, area.w, max);
                (lines, i32::from(line_height_px))
            }
        };
        let metrics = self.text.face_metrics(
            f32::from(run.font.size_px),
            measure::weight_of(run.font.weight),
        );
        let (ascent, caps) = (
            metrics.ascent.round() as i32,
            metrics.cap_height.round() as i32,
        );
        let below_first = (lines.len() as i32 - 1).max(0) * step;
        let baseline = match run.valign {
            VAlign::Top => area.y + ascent,
            VAlign::Center => area.y + (area.h - below_first + caps) / 2,
        };
        for (i, line) in lines.iter().enumerate() {
            self.kit_line(area, line, run, baseline + step * i as i32);
        }
    }

    /// One line already cut to fit, with its baseline at `baseline`.
    fn kit_line(&mut self, area: KitRect, line: &str, run: TextRun, baseline: i32) {
        let size = f32::from(run.font.size_px);
        let face = Face::Text(measure::weight_of(run.font.weight));
        let shaped = self.text.shape(line, size, face, run.font.tabular);
        let tracking = measure::tracking_of(run.font);
        let width = shaped.width + tracking * line.chars().count() as f32;
        let x = match run.align {
            Align::Start => area.x as f32,
            Align::Center => area.x as f32 + (area.w as f32 - width) / 2.0,
            Align::End => (area.x + area.w) as f32 - width,
        };
        // cosmic-text puts the glyphs on the whole pixel below the line's baseline.
        let top = baseline as f32 - shaped.baseline.trunc();
        let s = self.scale;
        if tracking == 0.0 {
            self.draw_run(
                line,
                x / s,
                top / s,
                size / s,
                face,
                run.font.tabular,
                color(run.color),
            );
            return;
        }
        // With letter spacing each letter is placed on its own.
        let mut at = x;
        for letter in line.chars() {
            let mut buffer = [0_u8; 4];
            let one: &str = letter.encode_utf8(&mut buffer);
            let advance = self.draw_run(
                one,
                at / s,
                top / s,
                size / s,
                face,
                run.font.tabular,
                color(run.color),
            );
            at += advance * s + tracking;
        }
    }

    /// A polygon as one strip per pixel row, like the logo (the renderer only
    /// draws rectangles).
    fn kit_shape(&mut self, points: &[[f32; 2]], c: Color) {
        let top = points.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        let bottom = points.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        let mut crossings = Vec::new();
        let mut row = top.floor();
        while row < bottom {
            let y = row + 0.5;
            crossings.clear();
            for (i, a) in points.iter().enumerate() {
                let b = points[(i + 1) % points.len()];
                if (a[1] <= y) != (b[1] <= y) {
                    crossings.push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                }
            }
            crossings.sort_by(f32::total_cmp);
            for pair in crossings.as_chunks::<2>().0 {
                let s = self.scale;
                let strip = Rect::new(pair[0] / s, row / s, (pair[1] - pair[0]) / s, 1.0 / s);
                self.rect(strip, c);
            }
            row += 1.0;
        }
    }
}
