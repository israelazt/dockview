//! The recording badge: a red dot and the elapsed time at the top-right of the
//! window, amber and saying what is missing while a take lacks something (D21).
//! It stays on screen while recording, even when the controls hide. It is drawn
//! on the window only, never into the recorded video.

use super::fit::fit_text;
use super::text::Weight;
use super::{Rect, TextStyle, Ui};
use luminifex_domain::i18n::{tr, Key};
use luminifex_domain::take_trouble::TakeTrouble;
use luminifex_domain::theme::Theme;
use luminifex_domain::view::Model;

const MARGIN: f32 = 18.0;
const HEIGHT: f32 = 34.0;
const PAD_X: f32 = 14.0;
const DOT: f32 = 10.0;
/// Space between the dot and the clock, and between the clock and what is
/// missing.
const DOT_GAP: f32 = 8.0;
const TROUBLE_GAP: f32 = 10.0;
const STYLE: TextStyle = TextStyle::new(13.0, Weight::SemiBold);

/// `MM:SS`, or `H:MM:SS` from one hour on.
pub fn clock_label(seconds: f32) -> String {
    let total = seconds.max(0.0) as u64;
    let (hours, minutes, secs) = (total / 3600, (total / 60) % 60, total % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{secs:02}")
    } else {
        format!("{minutes:02}:{secs:02}")
    }
}

/// Opacity of the dot: it breathes once per second of footage while recording,
/// and stays dim while the recording is still starting.
fn dot_opacity(seconds: f32, starting: bool, animations: bool) -> f32 {
    if starting {
        0.45
    } else if animations {
        0.65 + 0.35 * (0.5 + 0.5 * (seconds.fract() * std::f32::consts::TAU).cos())
    } else {
        1.0
    }
}

/// What the badge says a take is missing: the most important of it, and how
/// many more there are.
pub fn trouble_label(m: &Model) -> Option<String> {
    let troubles = m.take.troubles;
    let key = match troubles.first()? {
        TakeTrouble::Game => Key::TroubleGame,
        TakeTrouble::Mic => Key::TroubleMic,
        TakeTrouble::Camera => Key::TroubleCamera,
        TakeTrouble::GameSound => Key::TakeNoGameSound,
        TakeTrouble::Disk => Key::TroubleDisk,
    };
    let first = tr(m.lang, key);
    Some(match troubles.count() - 1 {
        0 => first.to_owned(),
        more => format!("{first} +{more}"),
    })
}

/// Where the badge goes and what it says besides the time.
struct Badge {
    rect: Rect,
    /// How wide the clock is.
    clock_w: f32,
    /// What is missing, cut to what fits.
    trouble: Option<String>,
}

fn layout(ui: &mut Ui, clock: &str, trouble: Option<&str>) -> Badge {
    // Reserve room for the widest time of its length, so it does not jitter.
    let widest = clock.replace(|c: char| c.is_ascii_digit(), "0");
    let clock_w = ui.measure(&widest, STYLE.tabular()).0;
    let plain = PAD_X * 2.0 + DOT + DOT_GAP + clock_w;
    let (screen_w, _) = ui.logical_size();
    let rect = Rect::new(
        (screen_w - MARGIN - plain).round(),
        MARGIN,
        plain.round(),
        HEIGHT,
    );
    let Some(trouble) = trouble else {
        return Badge {
            rect,
            clock_w,
            trouble: None,
        };
    };
    let room = screen_w - MARGIN * 2.0 - plain - TROUBLE_GAP;
    let trouble = fit_text(ui, trouble, STYLE, room.floor());
    let width = (plain + TROUBLE_GAP + ui.measure(&trouble, STYLE).0).round();
    // It grows to the left: its right edge stays where it was.
    let rect = Rect::new(rect.x + rect.w - width, rect.y, width, rect.h);
    Badge {
        rect,
        clock_w,
        trouble: Some(trouble),
    }
}

/// Draws the badge. `seconds` is the footage written so far and `trouble` what
/// the take is missing, if it is.
pub fn draw(
    ui: &mut Ui,
    theme: &Theme,
    seconds: f32,
    starting: bool,
    animations: bool,
    trouble: Option<&str>,
) {
    let label = clock_label(seconds);
    let badge = layout(ui, &label, trouble);
    let rect = badge.rect;
    let cy = rect.y + HEIGHT / 2.0;
    let (dot, border) = match badge.trouble {
        Some(_) => (theme.warn, theme.warn),
        None => (theme.error, theme.border),
    };

    ui.shadow(rect, HEIGHT / 2.0, 16.0, theme.shadow);
    ui.panel(rect, HEIGHT / 2.0, theme.surface, border, 1.0);
    let alpha = dot_opacity(seconds, starting, animations);
    ui.rect(
        Rect::new(rect.x + PAD_X, cy - DOT / 2.0, DOT, DOT),
        DOT / 2.0,
        dot.with_alpha(alpha),
    );
    let line_h = ui.measure("Ag", STYLE).1;
    let clock_x = rect.x + PAD_X + DOT + DOT_GAP;
    let text_y = cy - line_h / 2.0;
    ui.text(&label, clock_x, text_y, STYLE.tabular(), theme.text);
    if let Some(trouble) = &badge.trouble {
        let x = clock_x + badge.clock_w + TROUBLE_GAP;
        ui.text(trouble, x, text_y, STYLE, theme.warn);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_model::model;
    use luminifex_domain::design::MIN_WINDOW;
    use luminifex_domain::i18n::Lang;
    use luminifex_domain::take_trouble::TakeTroubles;
    use luminifex_domain::theme::Color;

    fn screen(width: u32) -> Ui {
        let mut ui = Ui::new();
        ui.begin((width, 720), 1.0);
        ui
    }

    /// Whether anything was drawn in `color`, however see-through.
    fn uses(ui: &Ui, color: Color) -> bool {
        ui.vertices()
            .iter()
            .any(|v| v.color[..3] == [color.r, color.g, color.b])
    }

    fn drawn(trouble: Option<&str>) -> Ui {
        let mut ui = screen(1280);
        draw(&mut ui, &Theme::dark(), 125.0, false, false, trouble);
        ui
    }

    /// A take missing everything.
    fn all_missing(lang: Lang) -> Model {
        let mut m = model();
        m.lang = lang;
        m.take.troubles = TakeTroubles {
            game: true,
            mic: true,
            camera: true,
            game_sound: true,
            disk: true,
        };
        m
    }

    #[test]
    fn without_trouble_the_badge_is_the_same() {
        let theme = Theme::dark();
        let mut ui = screen(1280);
        let rect = layout(&mut ui, "02:05", None).rect;
        let clock = ui.measure("00:00", STYLE.tabular()).0;
        let width = PAD_X * 2.0 + DOT + 8.0 + clock;
        assert_eq!(rect.x, (1280.0 - MARGIN - width).round());
        assert_eq!(rect.w, width.round());
        let ui = drawn(None);
        assert!(uses(&ui, theme.error) && !uses(&ui, theme.warn));
    }

    #[test]
    fn a_trouble_widens_the_badge_to_the_left_and_turns_it_amber() {
        let theme = Theme::dark();
        let mut ui = screen(1280);
        let plain = layout(&mut ui, "02:05", None).rect;
        let wide = layout(&mut ui, "02:05", Some("No camera")).rect;
        assert!(wide.w > plain.w);
        assert_eq!(wide.x + wide.w, plain.x + plain.w);
        let ui = drawn(Some("No camera"));
        assert!(uses(&ui, theme.warn) && !uses(&ui, theme.error));
    }

    #[test]
    fn the_badge_fits_the_smallest_window_in_both_languages() {
        let width = MIN_WINDOW.0;
        for lang in [Lang::En, Lang::Es] {
            let label = trouble_label(&all_missing(lang)).expect("troubles");
            let mut ui = screen(width as u32);
            let badge = layout(&mut ui, "1:00:00", Some(&label));
            assert!(badge.rect.x >= MARGIN - 1.0, "{lang:?}");
            assert_eq!(badge.trouble.as_deref(), Some(label.as_str()));
        }
        // Where it cannot fit, the text is cut.
        let mut ui = screen(220);
        let badge = layout(&mut ui, "02:05", Some("Sin imagen del juego +4"));
        assert!(badge.rect.x >= MARGIN - 1.0);
        assert!(badge.trouble.expect("something").ends_with('…'));
    }

    #[test]
    fn several_troubles_show_the_first_and_how_many_more() {
        let mut m = all_missing(Lang::En);
        assert_eq!(trouble_label(&m).as_deref(), Some("No game picture +4"));
        m.take.troubles = TakeTroubles {
            camera: true,
            ..TakeTroubles::default()
        };
        assert_eq!(trouble_label(&m).as_deref(), Some("No camera"));
        m.take.troubles = TakeTroubles::default();
        assert_eq!(trouble_label(&m), None);
    }

    #[test]
    fn the_clock_reads_minutes_then_hours() {
        assert_eq!(clock_label(0.0), "00:00");
        assert_eq!(clock_label(9.9), "00:09");
        assert_eq!(clock_label(65.0), "01:05");
        assert_eq!(clock_label(3599.0), "59:59");
        assert_eq!(clock_label(3600.0), "1:00:00");
        assert_eq!(clock_label(7384.0), "2:03:04");
        assert_eq!(clock_label(-5.0), "00:00");
    }

    #[test]
    fn the_dot_breathes_while_recording_and_is_dim_while_starting() {
        assert!(dot_opacity(0.0, true, true) < 0.5);
        let (a, b) = (dot_opacity(0.0, false, true), dot_opacity(0.5, false, true));
        assert!(a > b, "brightest at the start of each second");
        assert!((0.0..=1.0).contains(&a) && (0.0..=1.0).contains(&b));
        assert_eq!(
            dot_opacity(0.3, false, false),
            1.0,
            "steady without animations"
        );
    }

    #[test]
    fn the_badge_draws_inside_the_window() {
        let mut ui = Ui::new();
        ui.begin((1280, 720), 1.0);
        draw(&mut ui, &Theme::dark(), 125.0, false, true, None);
        assert!(!ui.vertices().is_empty());
    }
}
