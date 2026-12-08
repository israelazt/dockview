//! Immediate-mode drawing layer: shapes and text are queued as vertices in
//! logical pixels and drawn on the GPU (by the platform) on top of the video.

pub mod arena;
pub mod canvas_bar;
mod clip;
pub mod creator;
mod fit;
pub mod hud;
mod hud_cards;
pub mod icons;
pub mod input;
pub mod kit;
mod logo;
pub mod motion;
mod options;
pub mod rec;
pub mod scene_editor;
pub mod settings;
pub mod shell;
mod slant;
pub mod snip;
pub mod source_picker;
mod stats_data;
pub mod studio;
#[cfg(test)]
mod test_model;
pub mod text;
pub mod viewer;

use clip::{clip_quad, ClipRect};
use luminifex_domain::draw::{DrawList, Vertex, ATLAS_SIZE};
use luminifex_domain::theme::Color;
use text::{Face, TextSystem, Weight};

/// The four strips of `outer` that are around `hole`, to paint a background
/// that leaves a picture of the renderer showing.
pub fn around(outer: Rect, hole: Rect) -> impl Iterator<Item = Rect> {
    let right = |r: Rect| r.x + r.w;
    let bottom = |r: Rect| r.y + r.h;
    [
        Rect::new(outer.x, outer.y, outer.w, hole.y - outer.y),
        Rect::new(outer.x, bottom(hole), outer.w, bottom(outer) - bottom(hole)),
        Rect::new(outer.x, hole.y, hole.x - outer.x, hole.h),
        Rect::new(right(hole), hole.y, right(outer) - right(hole), hole.h),
    ]
    .into_iter()
    .filter(|r| r.w > 0.0 && r.h > 0.0)
}

/// A rectangle in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// The smallest rectangle holding both.
    pub fn union(&self, o: Rect) -> Rect {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        let (r, b) = (
            (self.x + self.w).max(o.x + o.w),
            (self.y + self.h).max(o.y + o.h),
        );
        Rect::new(x, y, r - x, b - y)
    }

    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// Typographic style for [`Ui::text`].
#[derive(Debug, Clone, Copy)]
pub struct TextStyle {
    /// Logical pixels.
    pub size: f32,
    pub weight: Weight,
    /// Fixed-width digits, for values that change (fps, ms, %).
    pub tabular: bool,
}

impl TextStyle {
    pub const fn new(size: f32, weight: Weight) -> Self {
        Self {
            size,
            weight,
            tabular: false,
        }
    }

    pub const fn tabular(self) -> Self {
        Self {
            tabular: true,
            ..self
        }
    }
}

/// Collects one frame of drawing commands.
pub struct Ui {
    pub text: TextSystem,
    /// The keyboard focus: who can take it in this frame, and who has it.
    pub focus: arena::focus::FocusRing,
    /// The buffers the kit's components draw into, kept between frames.
    kit_frame: fx_ui::draw::Frame<()>,
    vertices: Vec<Vertex>,
    scale: f32,
    viewport: (u32, u32),
    opacity: f32,
    /// Logical-pixel translation applied to everything drawn (for slides).
    offset: (f32, f32),
    /// Where drawing is cut off, in physical pixels (see [`Ui::set_clip`]).
    clip: Option<ClipRect>,
    /// The width [`Ui::logical_size`] reports, when less than the window's.
    width_limit: Option<f32>,
    /// The height [`Ui::logical_size`] reports, when less than the window's.
    height_limit: Option<f32>,
    /// Room kept free at the top (the title bar): everything drawn is pushed
    /// down by it and [`Ui::logical_size`] is that much shorter.
    inset_top: f32,
    /// Room kept free at the left (the icon rail), like `inset_top`.
    inset_left: f32,
}

impl Ui {
    pub fn new() -> Self {
        Self {
            text: TextSystem::new(),
            focus: arena::focus::FocusRing::default(),
            kit_frame: fx_ui::draw::Frame::default(),
            vertices: Vec::new(),
            scale: 1.0,
            viewport: (1, 1),
            opacity: 1.0,
            offset: (0.0, 0.0),
            clip: None,
            width_limit: None,
            height_limit: None,
            inset_top: 0.0,
            inset_left: 0.0,
        }
    }

    /// Starts a frame. `viewport` is in physical pixels; `scale` converts
    /// logical to physical pixels.
    pub fn begin(&mut self, viewport: (u32, u32), scale: f32) {
        self.focus.begin_frame();
        self.vertices.clear();
        self.viewport = viewport;
        self.scale = scale.max(0.5);
        self.opacity = 1.0;
        self.offset = (0.0, 0.0);
        self.clip = None;
        self.width_limit = None;
        self.height_limit = None;
        self.inset_top = 0.0;
        self.inset_left = 0.0;
    }

    /// Cuts off everything drawn from now on outside `area` (in the same
    /// coordinates shapes are drawn in, shifted by the current offset). `None`
    /// draws everywhere again. For lists that scroll.
    pub fn set_clip(&mut self, area: Option<Rect>) {
        let s = self.scale;
        self.clip = area.map(|r| {
            let (x, y) = (
                (r.x + self.offset.0 + self.inset_left) * s,
                (r.y + self.offset.1 + self.inset_top) * s,
            );
            [x, y, x + r.w * s, y + r.h * s]
        });
    }

    /// Makes [`Ui::logical_size`] report at most `width` logical pixels
    /// across, so whatever anchors itself to the window (the pill, the
    /// notices) anchors to the part of it left for the video. `None` goes back
    /// to the whole window. Drawing itself is not clipped.
    pub fn limit_width(&mut self, width: Option<f32>) {
        self.width_limit = width;
    }

    /// Like [`Ui::limit_width`] for the height: whatever anchors to the bottom
    /// (the pill) anchors to the bottom of the video, not of the window, so it
    /// does not draw over a bar under the video.
    pub fn limit_height(&mut self, height: Option<f32>) {
        self.height_limit = height;
    }

    /// Keeps `height` logical pixels free at the top (for the title bar): what
    /// is drawn from now on starts below it and anchors to the part of the
    /// window that is left. `0.0` goes back to the whole window.
    pub fn set_inset_top(&mut self, height: f32) {
        self.inset_top = height.max(0.0);
    }

    /// Keeps `width` logical pixels free at the left (for the icon rail), like
    /// [`Ui::set_inset_top`]. `0.0` goes back to the whole window.
    pub fn set_inset_left(&mut self, width: f32) {
        self.inset_left = width.max(0.0);
    }

    /// Translates everything drawn from now on, in logical pixels.
    pub fn set_offset(&mut self, dx: f32, dy: f32) {
        self.offset = (dx, dy);
    }

    /// Multiplies the alpha of everything drawn from now on (for fades).
    pub fn set_opacity(&mut self, opacity: f32) {
        self.opacity = opacity.clamp(0.0, 1.0);
    }

    fn tint(&self, color: Color) -> [f32; 4] {
        color.with_alpha(color.a * self.opacity).to_array()
    }

    /// Viewport size in logical pixels (narrowed by [`Ui::limit_width`]).
    pub fn logical_size(&self) -> (f32, f32) {
        let width = (self.viewport.0 as f32 / self.scale - self.inset_left).max(0.0);
        let height = (self.viewport.1 as f32 / self.scale - self.inset_top).max(0.0);
        (
            self.width_limit.map_or(width, |limit| limit.min(width)),
            self.height_limit.map_or(height, |limit| limit.min(height)),
        )
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    pub fn viewport(&self) -> (u32, u32) {
        self.viewport
    }

    /// The frame drawn so far, as a draw list: the new glyphs (taken, so they
    /// are uploaded once) and the triangles.
    pub fn draw_list(&mut self) -> DrawList<'_> {
        DrawList {
            uploads: self.text.take_uploads(),
            vertices: &self.vertices,
            target_size: self.viewport,
        }
    }

    pub fn vertices(&self) -> &[Vertex] {
        &self.vertices
    }

    /// A filled rectangle; the corners are square.
    pub fn rect(&mut self, r: Rect, color: Color) {
        self.sdf_quad(r, 0.0, 0.0, 1.0, color);
    }

    /// A rectangle with a border drawn *inside* its bounds.
    pub fn panel(&mut self, r: Rect, fill: Color, border: Color, border_width: f32) {
        self.rect(r, border);
        let inset = border_width;
        let inner = Rect::new(
            r.x + inset,
            r.y + inset,
            (r.w - 2.0 * inset).max(0.0),
            (r.h - 2.0 * inset).max(0.0),
        );
        self.rect(inner, fill);
    }

    /// Only a frame, `width` thick and drawn inside `r`, with the inside left as
    /// it is. (A [`Ui::panel`] paints its border as a whole rectangle under the
    /// fill, so with a clear or translucent fill the border colour shows
    /// through everywhere: use this for a frame over something that must stay
    /// visible.) The corners are square.
    pub fn outline(&mut self, r: Rect, width: f32, color: Color) {
        let w = width.min(r.w / 2.0).min(r.h / 2.0).max(0.0);
        if w <= 0.0 {
            return;
        }
        self.rect(Rect::new(r.x, r.y, r.w, w), color);
        self.rect(Rect::new(r.x, r.y + r.h - w, r.w, w), color);
        self.rect(Rect::new(r.x, r.y + w, w, r.h - 2.0 * w), color);
        self.rect(Rect::new(r.x + r.w - w, r.y + w, w, r.h - 2.0 * w), color);
    }

    /// A filled circle centred on `(cx, cy)`. The only round thing of the
    /// design is the icon of recording, and only `arena/record_icon.rs` may
    /// call this.
    pub fn disc(&mut self, cx: f32, cy: f32, diameter: f32, color: Color) {
        let r = Rect::new(cx - diameter / 2.0, cy - diameter / 2.0, diameter, diameter);
        self.sdf_quad(r, diameter / 2.0, 0.0, 1.0, color);
    }

    fn sdf_quad(&mut self, r: Rect, radius: f32, blur: f32, margin: f32, color: Color) {
        let s = self.scale;
        let (w, h) = (r.w * s, r.h * s);
        let (x, y) = (
            (r.x + self.offset.0 + self.inset_left) * s,
            (r.y + self.offset.1 + self.inset_top) * s,
        );
        let pad = margin * s.max(1.0) + 1.0;
        let (half_w, half_h) = (w / 2.0, h / 2.0);
        let shape = [
            half_w,
            half_h,
            (radius * s).min(half_w.min(half_h)),
            blur * s,
        ];
        let rgba = self.tint(color);
        let (cx, cy) = (x + half_w, y + half_h);
        let corners = [
            [x - pad, y - pad],
            [x + w + pad, y - pad],
            [x + w + pad, y + h + pad],
            [x - pad, y + h + pad],
        ];
        let quad: Vec<Vertex> = corners
            .iter()
            .map(|&[px, py]| Vertex {
                pos: [px, py],
                uv: [px - cx, py - cy],
                color: rgba,
                shape,
            })
            .collect();
        self.push_quad(&quad);
    }

    fn push_quad(&mut self, q: &[Vertex]) {
        let quad = match self.clip {
            None => [q[0], q[1], q[2], q[3]],
            Some(clip) => match clip_quad(&[q[0], q[1], q[2], q[3]], clip) {
                Some(cut) => cut,
                None => return,
            },
        };
        self.vertices
            .extend_from_slice(&[quad[0], quad[1], quad[2], quad[0], quad[2], quad[3]]);
    }

    fn face(style: TextStyle) -> Face {
        Face::Text(style.weight)
    }

    /// Size of `s` in logical pixels.
    pub fn measure(&mut self, s: &str, style: TextStyle) -> (f32, f32) {
        let shaped = self
            .text
            .shape(s, style.size * self.scale, Self::face(style), style.tabular);
        (shaped.width / self.scale, shaped.height / self.scale)
    }

    /// Draws `s` with its top-left at `(x, y)`; returns its logical width.
    pub fn text(&mut self, s: &str, x: f32, y: f32, style: TextStyle, color: Color) -> f32 {
        self.draw_run(s, x, y, style.size, Self::face(style), style.tabular, color)
    }

    /// Draws a Lucide icon centred on `(cx, cy)`.
    pub fn icon(&mut self, glyph: char, cx: f32, cy: f32, size: f32, color: Color) {
        let s = glyph.to_string();
        let shaped = self.text.shape(&s, size * self.scale, Face::Icons, false);
        let (w, h) = (shaped.width / self.scale, shaped.height / self.scale);
        self.draw_run(
            &s,
            cx - w / 2.0,
            cy - h / 2.0,
            size,
            Face::Icons,
            false,
            color,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_run(
        &mut self,
        s: &str,
        x: f32,
        y: f32,
        size: f32,
        face: Face,
        tabular: bool,
        color: Color,
    ) -> f32 {
        let scale = self.scale;
        let shaped = self.text.shape(s, size * scale, face, tabular);
        // Snap the origin to whole pixels so glyph edges stay crisp.
        let (ox, oy) = (
            ((x + self.offset.0 + self.inset_left) * scale).round(),
            ((y + self.offset.1 + self.inset_top) * scale).round(),
        );
        let atlas = ATLAS_SIZE as f32;
        let rgba = self.tint(color);

        for glyph in &shaped.glyphs {
            let Some(slot) = self.text.slot(glyph.key) else {
                continue;
            };
            let gx = ox + (glyph.x + slot.left) as f32;
            let gy = oy + (glyph.y - slot.top) as f32;
            let (gw, gh) = (slot.w as f32, slot.h as f32);
            let (u0, v0) = (slot.x as f32 / atlas, slot.y as f32 / atlas);
            let (u1, v1) = (
                (slot.x + slot.w) as f32 / atlas,
                (slot.y + slot.h) as f32 / atlas,
            );
            let vertex = |px: f32, py: f32, u: f32, v: f32| Vertex {
                pos: [px, py],
                uv: [u, v],
                color: rgba,
                shape: [0.0, 0.0, -1.0, 0.0],
            };
            self.push_quad(&[
                vertex(gx, gy, u0, v0),
                vertex(gx + gw, gy, u1, v0),
                vertex(gx + gw, gy + gh, u1, v1),
                vertex(gx, gy + gh, u0, v1),
            ]);
        }
        shaped.width / scale
    }
}

impl Default for Ui {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use luminifex_domain::theme::Theme;

    fn ui() -> Ui {
        let mut ui = Ui::new();
        ui.begin((1280, 720), 1.0);
        ui
    }

    #[test]
    fn drawing_outside_the_clip_is_dropped_and_across_it_is_cut() {
        let mut ui = ui();
        ui.set_clip(Some(Rect::new(0.0, 0.0, 100.0, 100.0)));
        ui.rect(Rect::new(300.0, 300.0, 50.0, 50.0), Theme::dark().ink);
        assert!(ui.vertices().is_empty(), "outside: nothing is drawn");

        ui.rect(Rect::new(80.0, 10.0, 60.0, 20.0), Theme::dark().ink);
        assert_eq!(ui.vertices().len(), 6);
        assert!(ui.vertices().iter().all(|v| v.pos[0] <= 100.0));

        ui.set_clip(None);
        ui.rect(Rect::new(300.0, 300.0, 50.0, 50.0), Theme::dark().ink);
        assert_eq!(ui.vertices().len(), 12, "without a clip it draws again");
    }

    #[test]
    fn the_clip_follows_scale_and_offset_and_resets_each_frame() {
        let mut ui = Ui::new();
        ui.begin((2560, 1440), 2.0);
        ui.set_offset(10.0, 0.0);
        ui.set_clip(Some(Rect::new(0.0, 0.0, 50.0, 50.0)));
        // Logical 70..80 + offset 10 = 80..90: outside the clip (10..60).
        ui.rect(Rect::new(70.0, 0.0, 10.0, 10.0), Theme::dark().ink);
        assert!(ui.vertices().is_empty());
        ui.begin((2560, 1440), 2.0);
        ui.rect(Rect::new(500.0, 500.0, 10.0, 10.0), Theme::dark().ink);
        assert_eq!(ui.vertices().len(), 6, "a new frame has no clip");
    }

    #[test]
    fn limiting_the_width_narrows_the_logical_size_only() {
        let mut ui = ui();
        assert_eq!(ui.logical_size(), (1280.0, 720.0));
        ui.limit_width(Some(960.0));
        assert_eq!(ui.logical_size(), (960.0, 720.0));
        ui.limit_width(Some(5000.0));
        assert_eq!(
            ui.logical_size(),
            (1280.0, 720.0),
            "never wider than the window"
        );
        assert_eq!(ui.viewport(), (1280, 720), "the target keeps its size");
        ui.limit_width(Some(100.0));
        ui.begin((1280, 720), 1.0);
        assert_eq!(ui.logical_size(), (1280.0, 720.0), "reset by a new frame");
        ui.limit_height(Some(500.0));
        assert_eq!(ui.logical_size(), (1280.0, 500.0));
        ui.limit_height(Some(5000.0));
        assert_eq!(ui.logical_size().1, 720.0, "never taller than the window");
        ui.limit_height(Some(100.0));
        ui.begin((1280, 720), 1.0);
        assert_eq!(ui.logical_size().1, 720.0, "reset by a new frame");
    }

    #[test]
    fn a_rect_is_two_triangles() {
        let mut ui = ui();
        ui.rect(Rect::new(10.0, 10.0, 100.0, 40.0), Theme::dark().ink);
        assert_eq!(ui.vertices().len(), 6);
    }

    #[test]
    fn rect_quad_covers_its_bounds_with_an_antialiasing_margin() {
        let mut ui = ui();
        ui.rect(Rect::new(10.0, 20.0, 100.0, 40.0), Theme::dark().ink);
        let xs: Vec<f32> = ui.vertices().iter().map(|v| v.pos[0]).collect();
        let (min, max) = (
            xs.iter().cloned().fold(f32::MAX, f32::min),
            xs.iter().cloned().fold(f32::MIN, f32::max),
        );
        assert!(min < 10.0 && max > 110.0);
        // The local coordinate at the quad centre is (0, 0).
        let v = ui.vertices()[0];
        assert!((v.uv[0] - (v.pos[0] - 60.0)).abs() < 1e-3);
    }

    #[test]
    fn scale_converts_logical_to_physical_pixels() {
        let mut ui = Ui::new();
        ui.begin((2560, 1440), 2.0);
        ui.rect(Rect::new(10.0, 10.0, 100.0, 40.0), Theme::dark().ink);
        assert_eq!(ui.vertices()[0].shape[0], 100.0); // half of 200 px
        assert_eq!(ui.logical_size(), (1280.0, 720.0));
    }

    #[test]
    fn a_rectangle_has_square_corners_and_only_the_disc_is_round() {
        let mut ui = ui();
        ui.rect(Rect::new(0.0, 0.0, 100.0, 20.0), Theme::dark().ink);
        assert_eq!(ui.vertices()[0].shape[2], 0.0);
        ui.disc(50.0, 50.0, 20.0, Theme::dark().ink);
        assert_eq!(ui.vertices().last().unwrap().shape[2], 10.0);
    }

    #[test]
    fn text_emits_one_quad_per_visible_glyph_and_returns_its_width() {
        let mut ui = ui();
        let style = TextStyle::new(13.0, Weight::Medium);
        let width = ui.text("Live", 0.0, 0.0, style, Theme::dark().ink);
        assert_eq!(ui.vertices().len(), 4 * 6);
        assert!(width > 10.0);
        assert!(ui.vertices().iter().all(|v| v.shape[2] < 0.0));
    }

    #[test]
    fn spaces_draw_nothing() {
        let mut ui = ui();
        let style = TextStyle::new(13.0, Weight::Medium);
        ui.text("a b", 0.0, 0.0, style, Theme::dark().ink);
        assert_eq!(ui.vertices().len(), 2 * 6);
    }

    fn ui_with_nothing() -> Ui {
        ui()
    }

    #[test]
    fn an_outline_covers_only_the_frame_and_leaves_the_inside_alone() {
        let mut ui = ui();
        let t = Theme::dark();
        ui.outline(Rect::new(10.0, 20.0, 100.0, 60.0), 2.0, t.accent);
        // Four strips, none of them over the middle of the rectangle.
        assert_eq!(ui.vertices().len(), 4 * 6);
        let (cx, cy) = (60.0_f32, 50.0_f32);
        for quad in ui.vertices().chunks(6) {
            let xs: Vec<f32> = quad.iter().map(|v| v.pos[0]).collect();
            let ys: Vec<f32> = quad.iter().map(|v| v.pos[1]).collect();
            let (x0, x1) = (
                xs.iter().cloned().fold(f32::MAX, f32::min),
                xs.iter().cloned().fold(f32::MIN, f32::max),
            );
            let (y0, y1) = (
                ys.iter().cloned().fold(f32::MAX, f32::min),
                ys.iter().cloned().fold(f32::MIN, f32::max),
            );
            assert!(
                !(x0 < cx && cx < x1 && y0 < cy && cy < y1),
                "a strip covers the middle"
            );
        }
        // Too thin or too small draws nothing odd.
        let mut ui2 = ui_with_nothing();
        ui2.outline(Rect::new(0.0, 0.0, 10.0, 10.0), 0.0, t.accent);
        assert!(ui2.vertices().is_empty());
    }

    #[test]
    fn panel_draws_border_then_fill() {
        let mut ui = ui();
        let t = Theme::dark();
        ui.panel(
            Rect::new(0.0, 0.0, 50.0, 50.0),
            t.panel,
            t.field_border,
            1.0,
        );
        assert_eq!(ui.vertices().len(), 12);
        assert_eq!(ui.vertices()[0].color, t.field_border.to_array());
        assert_eq!(ui.vertices()[6].color, t.panel.to_array());
    }

    #[test]
    fn offset_translates_shapes_and_text_and_resets_each_frame() {
        let mut ui = ui();
        ui.rect(Rect::new(10.0, 10.0, 20.0, 20.0), Theme::dark().ink);
        let plain = ui.vertices()[0].pos;
        ui.begin((1280, 720), 1.0);
        ui.set_offset(5.0, 7.0);
        ui.rect(Rect::new(10.0, 10.0, 20.0, 20.0), Theme::dark().ink);
        let moved = ui.vertices()[0].pos;
        assert_eq!((moved[0] - plain[0], moved[1] - plain[1]), (5.0, 7.0));
        ui.begin((1280, 720), 1.0);
        ui.rect(Rect::new(10.0, 10.0, 20.0, 20.0), Theme::dark().ink);
        assert_eq!(ui.vertices()[0].pos, plain);
    }

    #[test]
    fn the_top_inset_pushes_drawing_down_and_shortens_the_window() {
        let mut ui = ui();
        ui.rect(Rect::new(10.0, 10.0, 20.0, 20.0), Theme::dark().ink);
        let plain = ui.vertices()[0].pos;
        ui.begin((1280, 720), 1.0);
        let height = ui.logical_size().1;
        ui.set_inset_top(34.0);
        assert_eq!(ui.logical_size().1, height - 34.0);
        ui.rect(Rect::new(10.0, 10.0, 20.0, 20.0), Theme::dark().ink);
        let moved = ui.vertices()[0].pos;
        assert_eq!((moved[0] - plain[0], moved[1] - plain[1]), (0.0, 34.0));
        // A new frame starts without it.
        ui.begin((1280, 720), 1.0);
        assert_eq!(ui.logical_size().1, height);
    }

    #[test]
    fn the_top_inset_scales_and_moves_the_clip_too() {
        let mut ui = ui();
        ui.begin((2560, 1440), 2.0);
        ui.set_inset_top(34.0);
        assert_eq!(ui.logical_size().1, 720.0 - 34.0);
        ui.set_clip(Some(Rect::new(0.0, 0.0, 10.0, 10.0)));
        assert_eq!(ui.clip, Some([0.0, 68.0, 20.0, 88.0]));
    }

    #[test]
    fn the_left_inset_pushes_drawing_right_and_narrows_the_window() {
        let mut ui = ui();
        ui.rect(Rect::new(10.0, 10.0, 20.0, 20.0), Theme::dark().ink);
        let plain = ui.vertices()[0].pos;
        ui.begin((1280, 720), 1.0);
        let width = ui.logical_size().0;
        ui.set_inset_left(52.0);
        assert_eq!(ui.logical_size().0, width - 52.0);
        ui.rect(Rect::new(10.0, 10.0, 20.0, 20.0), Theme::dark().ink);
        let moved = ui.vertices()[0].pos;
        assert_eq!((moved[0] - plain[0], moved[1] - plain[1]), (52.0, 0.0));
        ui.begin((1280, 720), 1.0);
        assert_eq!(ui.logical_size().0, width);
    }

    #[test]
    fn rect_contains_is_half_open() {
        let r = Rect::new(0.0, 0.0, 10.0, 10.0);
        assert!(r.contains(0.0, 0.0) && r.contains(9.9, 9.9));
        assert!(!r.contains(10.0, 5.0));
    }
}
