//! Text shaping (cosmic-text) and the glyph atlas bookkeeping.
//!
//! Glyph bitmaps are packed into a single-channel atlas; this module decides
//! *where* each glyph goes and queues the pixel data for the GPU to upload.

use std::collections::HashMap;

use luminifex_domain::draw::{GlyphUpload, ATLAS_SIZE};

use cosmic_text::{
    fontdb, Attrs, Buffer, CacheKey, Family, FeatureTag, FontFeatures, FontSystem, Metrics,
    Shaping, SwashCache, SwashContent, Weight as FontWeight,
};

const SAIRA_MEDIUM: &[u8] = include_bytes!("../assets/fonts/SairaCondensed-Medium.ttf");
const SAIRA_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/SairaCondensed-SemiBold.ttf");
const SAIRA_BOLD: &[u8] = include_bytes!("../assets/fonts/SairaCondensed-Bold.ttf");
const SAIRA_EXTRABOLD: &[u8] = include_bytes!("../assets/fonts/SairaCondensed-ExtraBold.ttf");
/// Only for what Saira Condensed does not have: Greek and Cyrillic.
const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
const LUCIDE: &[u8] = include_bytes!("../assets/fonts/lucide.ttf");

const TEXT_FAMILY: &str = "Saira Condensed";
const ICON_FAMILY: &str = "lucide";

/// Line height as a multiple of the font size.
const LINE_HEIGHT: f32 = 1.3;
/// Entries kept in the shaping cache before it is flushed.
const SHAPE_CACHE_LIMIT: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weight {
    Medium,
    SemiBold,
    Bold,
    ExtraBold,
}

/// Which font a run of text is drawn with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Face {
    Text(Weight),
    Icons,
}

/// Where a glyph's bitmap lives in the atlas, plus its draw offsets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlyphSlot {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    /// Offset of the bitmap's left edge from the glyph origin.
    pub left: i32,
    /// Offset of the bitmap's top edge above the baseline.
    pub top: i32,
}

#[derive(Clone, Copy)]
pub struct ShapedGlyph {
    pub key: CacheKey,
    pub x: i32,
    pub y: i32,
}

/// A shaped line of text, in physical pixels.
#[derive(Clone)]
pub struct Shaped {
    pub glyphs: Vec<ShapedGlyph>,
    pub width: f32,
    pub height: f32,
    /// From the top of the line to its baseline.
    pub baseline: f32,
}

/// What a face of the text font measures at a size, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FaceMetrics {
    pub ascent: f32,
    pub descent: f32,
    pub cap_height: f32,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct ShapeKey {
    text: String,
    size_px: u32,
    face: Face,
    tabular: bool,
}

/// Simple shelf packer for the atlas.
struct Packer {
    cursor_x: u32,
    cursor_y: u32,
    row_height: u32,
}

impl Packer {
    fn new() -> Self {
        Self {
            cursor_x: 0,
            cursor_y: 0,
            row_height: 0,
        }
    }

    /// Reserves a `w`×`h` rectangle (plus 1 px padding) or returns `None`
    /// when the atlas is full.
    fn alloc(&mut self, w: u32, h: u32) -> Option<(u32, u32)> {
        let (pw, ph) = (w + 1, h + 1);
        if pw > ATLAS_SIZE || ph > ATLAS_SIZE {
            return None;
        }
        if self.cursor_x + pw > ATLAS_SIZE {
            self.cursor_x = 0;
            self.cursor_y += self.row_height;
            self.row_height = 0;
        }
        if self.cursor_y + ph > ATLAS_SIZE {
            return None;
        }
        let at = (self.cursor_x, self.cursor_y);
        self.cursor_x += pw;
        self.row_height = self.row_height.max(ph);
        Some(at)
    }
}

pub struct TextSystem {
    fonts: FontSystem,
    swash: SwashCache,
    shaped: HashMap<ShapeKey, Shaped>,
    slots: HashMap<CacheKey, Option<GlyphSlot>>,
    packer: Packer,
    uploads: Vec<GlyphUpload>,
}

impl TextSystem {
    /// Loads the bundled fonts only: no system font scan, so startup is fast
    /// and the look is identical on every machine.
    pub fn new() -> Self {
        let mut db = fontdb::Database::new();
        for data in [
            SAIRA_MEDIUM,
            SAIRA_SEMIBOLD,
            SAIRA_BOLD,
            SAIRA_EXTRABOLD,
            INTER_REGULAR,
            LUCIDE,
        ] {
            db.load_font_data(data.to_vec());
        }
        Self {
            fonts: FontSystem::new_with_locale_and_db("en-US".into(), db),
            swash: SwashCache::new(),
            shaped: HashMap::new(),
            slots: HashMap::new(),
            packer: Packer::new(),
            uploads: Vec::new(),
        }
    }

    /// Shapes `text` at `size_px` physical pixels.
    pub fn shape(&mut self, text: &str, size_px: f32, face: Face, tabular: bool) -> Shaped {
        let key = ShapeKey {
            text: text.to_owned(),
            size_px: size_px.to_bits(),
            face,
            tabular,
        };
        if let Some(hit) = self.shaped.get(&key) {
            return hit.clone();
        }
        if self.shaped.len() >= SHAPE_CACHE_LIMIT {
            self.shaped.clear();
        }

        let (family, weight) = match face {
            Face::Text(Weight::Medium) => (TEXT_FAMILY, FontWeight::MEDIUM),
            Face::Text(Weight::SemiBold) => (TEXT_FAMILY, FontWeight::SEMIBOLD),
            Face::Text(Weight::Bold) => (TEXT_FAMILY, FontWeight::BOLD),
            Face::Text(Weight::ExtraBold) => (TEXT_FAMILY, FontWeight::EXTRA_BOLD),
            Face::Icons => (ICON_FAMILY, FontWeight::NORMAL),
        };
        // Saira Condensed has no `tnum`: with `tabular` every digit gets a cell
        // as wide as the widest one (see below).
        let cell = if tabular {
            self.digit_cell(size_px, face)
        } else {
            0.0
        };
        let mut features = FontFeatures::new();
        if tabular {
            features.enable(FeatureTag::new(b"tnum"));
        }
        let attrs = Attrs::new()
            .family(Family::Name(family))
            .weight(weight)
            .font_features(features);

        let mut buffer = Buffer::new(
            &mut self.fonts,
            Metrics::new(size_px, size_px * LINE_HEIGHT),
        );
        buffer.set_size(None, None);
        buffer.set_text(text, &attrs, Shaping::Advanced, None);
        buffer.shape_until_scroll(&mut self.fonts, false);

        let mut shaped = Shaped {
            glyphs: Vec::new(),
            width: 0.0,
            height: size_px * LINE_HEIGHT,
            baseline: 0.0,
        };
        for run in buffer.layout_runs() {
            let mut shift = 0.0f32;
            for glyph in run.glyphs {
                let digit = cell > 0.0
                    && glyph.end == glyph.start + 1
                    && text
                        .as_bytes()
                        .get(glyph.start)
                        .is_some_and(u8::is_ascii_digit);
                let at = if digit {
                    shift + (cell - glyph.w) / 2.0
                } else {
                    shift
                };
                if digit {
                    shift += cell - glyph.w;
                }
                let physical = glyph.physical((at, run.line_y), 1.0);
                shaped.glyphs.push(ShapedGlyph {
                    key: physical.cache_key,
                    x: physical.x,
                    y: physical.y,
                });
            }
            shaped.width = shaped.width.max(run.line_w + shift);
            shaped.baseline = run.line_y;
        }
        self.shaped.insert(key, shaped.clone());
        shaped
    }

    /// Ascent, descent and height of the capitals of a weight, from the font.
    pub fn face_metrics(&mut self, size_px: f32, weight: Weight) -> FaceMetrics {
        let weight = match weight {
            Weight::Medium => FontWeight::MEDIUM,
            Weight::SemiBold => FontWeight::SEMIBOLD,
            Weight::Bold => FontWeight::BOLD,
            Weight::ExtraBold => FontWeight::EXTRA_BOLD,
        };
        let query = fontdb::Query {
            families: &[fontdb::Family::Name(TEXT_FAMILY)],
            weight,
            ..fontdb::Query::default()
        };
        let font = self
            .fonts
            .db()
            .query(&query)
            .and_then(|id| self.fonts.get_font(id, weight));
        let Some(font) = font else {
            // The bundled font is always there; round numbers if it were not.
            return FaceMetrics {
                ascent: size_px * 0.8,
                descent: size_px * 0.2,
                cap_height: size_px * 0.7,
            };
        };
        let m = font.metrics();
        let scale = size_px / f32::from(m.units_per_em);
        FaceMetrics {
            ascent: m.ascent * scale,
            descent: m.descent.abs() * scale,
            cap_height: m.cap_height.unwrap_or(m.ascent * 0.7) * scale,
        }
    }

    /// The width of the widest digit at `size_px`: the cell of a tabular one.
    fn digit_cell(&mut self, size_px: f32, face: Face) -> f32 {
        ('0'..='9')
            .map(|d| self.shape(&d.to_string(), size_px, face, false).width)
            .fold(0.0, f32::max)
    }

    /// Returns the atlas slot for a glyph, rasterising and queueing its
    /// bitmap for upload on first use. `None` for empty or non-mask glyphs.
    pub fn slot(&mut self, key: CacheKey) -> Option<GlyphSlot> {
        if let Some(cached) = self.slots.get(&key) {
            return *cached;
        }
        let slot = self.rasterise(key);
        self.slots.insert(key, slot);
        slot
    }

    fn rasterise(&mut self, key: CacheKey) -> Option<GlyphSlot> {
        let image = self.swash.get_image(&mut self.fonts, key).as_ref()?;
        if image.content != SwashContent::Mask {
            return None;
        }
        let (w, h) = (image.placement.width, image.placement.height);
        if w == 0 || h == 0 {
            return None;
        }
        let (left, top) = (image.placement.left, image.placement.top);
        let data = image.data.clone();
        let (x, y) = self.packer.alloc(w, h)?;
        self.uploads.push(GlyphUpload { x, y, w, h, data });
        Some(GlyphSlot {
            x,
            y,
            w,
            h,
            left,
            top,
        })
    }

    /// Takes the bitmaps queued since the last call.
    pub fn take_uploads(&mut self) -> Vec<GlyphUpload> {
        std::mem::take(&mut self.uploads)
    }

    /// Forgets where every glyph is in the atlas, so each one is drawn and
    /// uploaded again the next time it is used. Needed when the GPU texture
    /// that held them is gone (the graphics device was lost and rebuilt).
    pub fn reset_atlas(&mut self) {
        self.slots.clear();
        self.packer = Packer::new();
        self.uploads.clear();
    }
}

impl Default for TextSystem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Glyph id 0 is the "missing glyph" box: a text or icon whose shaping
    /// yields it is not in the bundled (cut) fonts. See `tools/subset_fonts.py`.
    fn has_missing_glyph(text: &mut TextSystem, s: &str, face: Face) -> bool {
        text.shape(s, 13.0, face, false)
            .glyphs
            .iter()
            .any(|g| g.key.glyph_id == 0)
    }

    #[test]
    fn every_interface_text_has_its_glyphs_in_both_languages() {
        let mut text = TextSystem::new();
        for lang in [
            luminifex_domain::i18n::Lang::En,
            luminifex_domain::i18n::Lang::Es,
        ] {
            for key in luminifex_domain::i18n::ALL_KEYS {
                let s = luminifex_domain::i18n::tr(lang, key);
                for weight in [
                    Weight::Medium,
                    Weight::SemiBold,
                    Weight::Bold,
                    Weight::ExtraBold,
                ] {
                    assert!(
                        !has_missing_glyph(&mut text, s, Face::Text(weight)),
                        "{lang:?} {key:?}: {s:?} needs a glyph the cut font lacks; \
                         run tools/subset_fonts.py"
                    );
                }
            }
        }
    }

    /// The private-use icons written as `\u{eXXX}` in the sources of this crate.
    fn icons_in_the_sources() -> Vec<char> {
        fn walk(dir: &std::path::Path, out: &mut Vec<char>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, out);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    let mut rest = text.as_str();
                    while let Some(at) = rest.find("\\u{e") {
                        rest = &rest[at + 3..];
                        let digits: String = rest.chars().take_while(|c| *c != '}').collect();
                        if let Some(c) = u32::from_str_radix(&digits, 16)
                            .ok()
                            .and_then(char::from_u32)
                        {
                            out.push(c);
                        }
                    }
                }
            }
        }
        let mut icons = Vec::new();
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        walk(&src, &mut icons);
        icons.sort_unstable();
        icons.dedup();
        icons
    }

    #[test]
    fn every_icon_the_interface_uses_is_in_the_icon_font() {
        let icons = icons_in_the_sources();
        assert!(icons.len() >= 20, "found only {} icons", icons.len());
        let mut text = TextSystem::new();
        for icon in icons {
            assert!(
                !has_missing_glyph(&mut text, &icon.to_string(), Face::Icons),
                "icon U+{:04X} is not in lucide.ttf; run tools/subset_fonts.py",
                icon as u32
            );
        }
    }

    #[test]
    fn the_four_weights_of_the_text_font_are_four_different_faces() {
        // The cut fonts must keep the names that group them under one family,
        // or every weight silently falls back to one of them.
        let mut text = TextSystem::new();
        let mut width = |weight| {
            text.shape("Estadísticas del vídeo", 13.0, Face::Text(weight), false)
                .width
        };
        let medium = width(Weight::Medium);
        let semibold = width(Weight::SemiBold);
        let bold = width(Weight::Bold);
        let extra = width(Weight::ExtraBold);
        assert!(
            medium < semibold && semibold < bold && bold < extra,
            "{medium} {semibold} {bold} {extra}"
        );
    }

    #[test]
    fn after_a_reset_every_glyph_is_uploaded_again() {
        let mut text = TextSystem::new();
        let shaped = text.shape("Live", 13.0, Face::Text(Weight::Medium), false);
        for glyph in &shaped.glyphs {
            text.slot(glyph.key);
        }
        let first = text.take_uploads().len();
        assert!(first > 0);
        assert!(text.take_uploads().is_empty(), "uploaded once, not again");

        text.reset_atlas();
        for glyph in &shaped.glyphs {
            assert!(text.slot(glyph.key).is_some());
        }
        assert_eq!(text.take_uploads().len(), first);
    }

    #[test]
    fn bundled_fonts_provide_the_expected_families() {
        let mut text = TextSystem::new();
        let inter = text.shape("Live", 13.0, Face::Text(Weight::Medium), false);
        assert_eq!(inter.glyphs.len(), 4);
        assert!(inter.width > 10.0);
        // Lucide's volume icon lives in the private-use area.
        let icon = text.shape("\u{e1ab}", 18.0, Face::Icons, false);
        assert_eq!(icon.glyphs.len(), 1);
        assert!(
            text.slot(icon.glyphs[0].key).is_some(),
            "icon has no bitmap"
        );
    }

    #[test]
    fn spanish_accents_and_enye_render() {
        let mut text = TextSystem::new();
        let shaped = text.shape(
            "Sincronía · Español · Calidad",
            13.0,
            Face::Text(Weight::Medium),
            false,
        );
        let with_bitmap = shaped
            .glyphs
            .iter()
            .filter(|g| text.slot(g.key).is_some())
            .count();
        let visible = "Sincronía · Español · Calidad"
            .chars()
            .filter(|c| !c.is_whitespace())
            .count();
        assert_eq!(with_bitmap, visible);
        assert!(shaped.width > 100.0);
    }

    #[test]
    fn tabular_digits_take_the_same_width() {
        let mut text = TextSystem::new();
        let face = Face::Text(Weight::Medium);
        let one = text.shape("1111", 13.0, face, true).width;
        let eight = text.shape("8888", 13.0, face, true).width;
        assert!((one - eight).abs() < 0.01, "{one} vs {eight}");
        // Proportional figures differ: that is why tabular matters.
        let p_one = text.shape("1111", 13.0, face, false).width;
        let p_eight = text.shape("8888", 13.0, face, false).width;
        assert!((p_one - p_eight).abs() > 0.5, "{p_one} vs {p_eight}");
        // A clock keeps its width as the digits change.
        let a = text.shape("11:11", 13.0, face, true).width;
        let b = text.shape("08:80", 13.0, face, true).width;
        assert!((a - b).abs() < 0.01, "{a} vs {b}");
    }

    #[test]
    fn greek_and_cyrillic_fall_back_to_the_second_font() {
        let mut text = TextSystem::new();
        for weight in [Weight::Medium, Weight::ExtraBold] {
            assert!(!has_missing_glyph(
                &mut text,
                "Привет Ελληνικά",
                Face::Text(weight)
            ));
        }
    }

    #[test]
    fn heavier_weights_are_wider() {
        let mut text = TextSystem::new();
        let medium = text
            .shape("Settings", 13.0, Face::Text(Weight::Medium), false)
            .width;
        let extra = text
            .shape("Settings", 13.0, Face::Text(Weight::ExtraBold), false)
            .width;
        assert!(extra > medium);
    }

    #[test]
    fn same_glyph_reuses_its_atlas_slot() {
        let mut text = TextSystem::new();
        // The same glyph at the same pen position has the same cache key.
        // (Within "aa" the second glyph sits at a different sub-pixel offset,
        // so cosmic-text rightly rasterises it separately.)
        let face = Face::Text(Weight::Medium);
        let first = text.shape("a", 13.0, face, false);
        let again = text.shape("a", 13.0, face, true);
        let slot_a = text.slot(first.glyphs[0].key);
        let slot_b = text.slot(again.glyphs[0].key);
        assert!(slot_a.is_some());
        assert_eq!(slot_a, slot_b);
        assert_eq!(text.take_uploads().len(), 1);
    }

    #[test]
    fn packer_wraps_rows_and_reports_full() {
        let mut packer = Packer::new();
        assert_eq!(packer.alloc(100, 20), Some((0, 0)));
        assert_eq!(packer.alloc(100, 10), Some((101, 0)));
        // A glyph that does not fit on the row starts a new one.
        assert_eq!(packer.alloc(ATLAS_SIZE - 100, 10), Some((0, 21)));
        assert_eq!(packer.alloc(ATLAS_SIZE + 1, 1), None);
        assert_eq!(packer.alloc(10, ATLAS_SIZE), None);
    }
}
