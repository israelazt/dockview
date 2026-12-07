//! The strip over the Creator's bar: how loud the game and the microphone are,
//! and how long a take still fits on the disk. It says what a take would be
//! missing before it is missed.

use super::*;

pub(super) const HEIGHT: f32 = 30.0;
/// Space between the strip and the bar.
pub(super) const ABOVE_BAR: f32 = 8.0;
const PAD: f32 = 14.0;
/// Space between a name and its meter, and between one group and the next.
const NAME_GAP: f32 = 8.0;
const GROUP_GAP: f32 = 18.0;
const METER: (f32, f32) = (72.0, 6.0);
/// The level from which a meter warns.
const LOUD: f32 = 0.9;
/// Below this much time left, it warns.
const LOW_MINUTES: u64 = 15;
/// The longest time written; the strip is as wide as it needs.
const MOST_MINUTES: u64 = 999 * 60 + 59;

/// One sound in the strip: its name with a meter, or what it lacks.
enum Sound {
    Meter(&'static str, f32),
    Missing(&'static str, Color),
}

fn game(m: &Model) -> Sound {
    if m.take.game_sound {
        Sound::Meter(tr(m.lang, Key::TakeGame), m.take.game_level)
    } else {
        Sound::Missing(tr(m.lang, Key::TakeNoGameSound), m.theme.warn)
    }
}

fn microphone(m: &Model) -> Sound {
    if m.mic.is_on() {
        return Sound::Meter(tr(m.lang, Key::TakeMic), m.mic.level);
    }
    let recording = m.rec.state != RecState::Idle;
    let color = if recording {
        m.theme.warn
    } else {
        m.theme.text_dim
    };
    Sound::Missing(tr(m.lang, Key::TakeMicOff), color)
}

/// "3 h 20 min left".
fn time_left(m: &Model, minutes: u64) -> String {
    let minutes = minutes.min(MOST_MINUTES);
    let time = match (minutes / 60, minutes % 60) {
        (0, min) => format!("{min} min"),
        (h, min) => format!("{h} h {min} min"),
    };
    tr(m.lang, Key::TakeTimeLeft).replace("{n}", &time)
}

fn sound_width(ui: &mut Ui, sound: &Sound) -> f32 {
    match sound {
        Sound::Meter(name, _) => ui.measure(name, BODY).0 + NAME_GAP + METER.0,
        Sound::Missing(text, _) => ui.measure(text, BODY).0,
    }
}

/// Draws a sound from `x` and returns where it ends.
fn draw_sound(ui: &mut Ui, t: &Theme, sound: &Sound, x: f32, cy: f32, text_y: f32) -> f32 {
    let width = sound_width(ui, sound);
    match sound {
        Sound::Meter(name, level) => {
            ui.text(name, x, text_y, BODY, t.text_dim);
            let level = level.clamp(0.0, 1.0);
            let track = Rect::new(x + width - METER.0, cy - METER.1 / 2.0, METER.0, METER.1);
            ui.rect(track, METER.1 / 2.0, t.track);
            if level > 0.0 {
                let fill = if level >= LOUD { t.warn } else { t.brand };
                let filled = Rect::new(track.x, track.y, METER.0 * level, METER.1);
                ui.rect(filled, METER.1 / 2.0, fill);
            }
        }
        Sound::Missing(text, color) => {
            ui.text(text, x, text_y, BODY, *color);
        }
    }
    x + width
}

impl Controls {
    /// Draws the strip over `pill`, in the Creator with the buffer on.
    pub(super) fn draw_take_strip(&mut self, ui: &mut Ui, m: &Model, pill: Rect) {
        if !records(m) || !m.replay.is_on() {
            return;
        }
        let t = &m.theme;
        let sounds = [game(m), microphone(m)];
        let sounds_w: f32 =
            sounds.iter().map(|s| sound_width(ui, s)).sum::<f32>() + GROUP_GAP + PAD * 2.0;
        // The widest time there can be, so the strip does not resize.
        let time_w = GROUP_GAP + ui.measure(&time_left(m, MOST_MINUTES), BODY.tabular()).0;
        let (screen_w, _) = ui.logical_size();
        let with_time = sounds_w + time_w <= screen_w - 16.0;
        let width = (sounds_w + if with_time { time_w } else { 0.0 }).round();
        let rect = Rect::new(
            ((screen_w - width) / 2.0).round().max(8.0),
            pill.y - ABOVE_BAR - HEIGHT,
            width,
            HEIGHT,
        );
        self.register(Hit::TakeStrip, rect);
        ui.shadow(rect, HEIGHT / 2.0, 14.0, t.shadow);
        ui.panel(rect, HEIGHT / 2.0, t.surface, t.border, 1.0);

        let cy = rect.y + HEIGHT / 2.0;
        let text_y = cy - ui.measure("Ag", BODY).1 / 2.0;
        let mut x = rect.x + PAD;
        for sound in &sounds {
            x = draw_sound(ui, t, sound, x, cy, text_y) + GROUP_GAP;
        }
        if let (true, Some(minutes)) = (with_time, m.take.minutes_left) {
            let color = if minutes < LOW_MINUTES {
                t.warn
            } else {
                t.text_dim
            };
            ui.text(&time_left(m, minutes), x, text_y, BODY.tabular(), color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::Rig;
    use super::*;
    use crate::test_model::model;
    use luminifex_domain::i18n::Lang;
    use luminifex_domain::take::TakeView;

    fn creator_model() -> Model {
        let mut m = model();
        m.mode = AppMode::Creator;
        m.replay.state = ReplayState::Recording;
        m.take = TakeView {
            game_level: 0.5,
            game_sound: true,
            minutes_left: Some(200),
            troubles: Default::default(),
        };
        m
    }

    fn rig(always_visible: bool) -> Rig {
        let mut rig = Rig::creator(always_visible);
        rig.model = creator_model();
        rig.frame(0.016);
        rig
    }

    fn drawn(controls: &Controls) -> Option<Rect> {
        controls
            .hits
            .iter()
            .find(|(h, _)| *h == Hit::TakeStrip)
            .map(|(_, r)| *r)
    }

    /// The strip as drawn in a window `width` wide.
    fn strip_in(m: &Model, width: u32) -> Rect {
        let mut ui = Ui::new();
        ui.begin((width, 540), 1.0);
        let mut controls = Controls::new(true);
        controls.frame(&mut ui, m, &Pointer::default(), 0.016);
        drawn(&controls).expect("the strip")
    }

    #[test]
    fn the_strip_shows_in_the_creator_and_not_in_the_viewer() {
        let mut rig = rig(true);
        let strip = drawn(&rig.controls).expect("in the Creator");
        let pill = rig.controls.rect_of(Hit::Pill);
        assert!((pill.y - strip.y - strip.h - ABOVE_BAR).abs() < 0.5);
        rig.model.replay.state = ReplayState::Off;
        rig.frame(0.016);
        assert!(drawn(&rig.controls).is_none(), "no buffer, nothing to say");
        rig.model = creator_model();
        rig.model.mode = AppMode::Viewer;
        rig.frame(0.016);
        assert!(drawn(&rig.controls).is_none());
    }

    #[test]
    fn the_strip_hides_with_the_bar() {
        let mut rig = rig(false);
        rig.move_to(10.0, 10.0);
        rig.frame(0.1);
        assert!(drawn(&rig.controls).is_some());
        for _ in 0..60 {
            rig.frame(0.1);
        }
        assert!(!rig.controls.is_visible());
        assert!(drawn(&rig.controls).is_none());
    }

    #[test]
    fn the_strip_fits_the_smallest_window_in_both_languages() {
        let width = luminifex_domain::design::MIN_WINDOW.0;
        for lang in [Lang::En, Lang::Es] {
            let mut m = creator_model();
            m.lang = lang;
            for game_sound in [true, false] {
                m.take.game_sound = game_sound;
                let strip = strip_in(&m, width as u32);
                assert!(strip.x >= 8.0 && strip.x + strip.w <= width - 8.0);
            }
            // With less room, the time left goes first.
            assert!(strip_in(&m, 260).w < strip_in(&m, width as u32).w);
        }
    }

    #[test]
    fn the_strip_does_not_change_its_width_with_the_numbers() {
        let mut m = creator_model();
        let first = strip_in(&m, 1280).w;
        for (level, minutes) in [(0.0, Some(1)), (1.0, Some(59_999)), (0.95, None)] {
            m.take.game_level = level;
            m.take.minutes_left = minutes;
            assert_eq!(strip_in(&m, 1280).w, first);
        }
        assert_eq!(time_left(&m, 200), "3 h 20 min left");
        assert_eq!(time_left(&m, 45), "45 min left");
    }

    /// Whether the strip of `m` writes anything in the colour of a warning.
    fn warns(m: &Model) -> bool {
        let mut ui = Ui::new();
        ui.begin((1280, 540), 1.0);
        Controls::new(true).frame(&mut ui, m, &Pointer::default(), 0.016);
        let warn = m.theme.warn;
        ui.vertices()
            .iter()
            .any(|v| v.color[..3] == [warn.r, warn.g, warn.b])
    }

    #[test]
    fn little_time_left_turns_amber() {
        let mut m = creator_model();
        m.take.minutes_left = Some(LOW_MINUTES);
        assert!(!warns(&m));
        m.take.minutes_left = Some(LOW_MINUTES - 1);
        assert!(warns(&m));
    }

    #[test]
    fn the_open_length_selector_takes_the_place_of_the_strip() {
        let mut rig = rig(true);
        rig.click_on(Hit::ReplayLength);
        assert!(rig.controls.length_open);
        assert!(drawn(&rig.controls).is_none());
        rig.click_on(Hit::ReplayLength);
        assert!(drawn(&rig.controls).is_some());
    }

    #[test]
    fn the_strip_is_not_a_button() {
        let mut rig = rig(true);
        rig.click_on(Hit::TakeStrip);
        assert!(rig.actions().is_empty());
        assert!(
            rig.controls.over_controls(),
            "the pointer does not go through"
        );
        assert!(!rig.controls.wants_pointer());
        for _ in 0..30 {
            rig.frame(0.1);
        }
        assert!(rig.controls.tip_hit.is_none());
    }
}
