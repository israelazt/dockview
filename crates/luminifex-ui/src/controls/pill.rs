//! The floating bar of the viewer and the Creator: volume, a picture of the
//! game, the readouts and full screen; the Creator's has also save a clip,
//! record and the microphone.

use super::buttons::{chip_width, record_label};
use super::*;
use crate::icons;

/// The widths the bar's parts need. They use the widest plausible value so the
/// bar does not resize while numbers change.
pub(super) struct BarMetrics {
    pub(super) save_w: f32,
    pub(super) record_w: f32,
    pub(super) capture_w: f32,
    /// The chip with the length of the clip.
    pub(super) length_w: f32,
    percent_w: f32,
    /// The whole bar.
    width: f32,
    /// Whether the hotkeys are written in the buttons. They go when the bar does
    /// not fit the room it has.
    pub(super) show_chips: bool,
    /// Whether there is a button for the camera's view: there is a camera and,
    /// the hotkeys gone, the bar still has room for it.
    show_camera: bool,
}

/// Where a group of controls sits vertically.
#[derive(Clone, Copy)]
pub(super) struct Row {
    /// Centre line of the bar.
    pub(super) cy: f32,
    /// Top of a line of text centred on it.
    pub(super) text_y: f32,
}

fn bar_metrics(ui: &mut Ui, m: &Model, room: f32) -> BarMetrics {
    let value = BODY.tabular();
    let hotkey_w = |ui: &mut Ui, text: &str| {
        if text.is_empty() {
            0.0
        } else {
            GAP + chip_width(ui, text)
        }
    };
    let save_label = ui.measure(tr(m.lang, Key::BarSave), BUTTON_TEXT).0;
    let record_text = ui
        .measure(&record_label(m), BUTTON_TEXT)
        .0
        .max(ui.measure(tr(m.lang, Key::BarRecord), BUTTON_TEXT).0)
        .max(ui.measure("0:00:00", BUTTON_TEXT.tabular()).0);
    let capture_label = ui.measure(tr(m.lang, Key::BarCapture), BUTTON_TEXT).0;
    let save_chip = hotkey_w(ui, &m.replay.hotkey);
    let record_chip = hotkey_w(ui, &m.replay.record_hotkey);
    let percent_w = ui.measure("100%", value).0;
    // The widest of the lengths on offer, so the bar does not resize.
    let length_w = luminifex_domain::settings::REPLAY_STEPS
        .iter()
        .map(|s| ui.measure(&length_label(*s), BODY.tabular()).0)
        .fold(0.0, f32::max)
        + 20.0;

    let wide = |content: f32| 14.0 + content + 14.0;
    let save = |chips: bool| {
        wide(ICON_SIZE - 2.0 + 8.0 + save_label + if chips { save_chip } else { 0.0 })
    };
    let record =
        |chips: bool| wide(12.0 + 8.0 + record_text + if chips { record_chip } else { 0.0 });
    // The screenshot button is not there when the tool is off.
    let capture_w = if m.snip {
        wide(ICON_SIZE - 2.0 + 8.0 + capture_label)
    } else {
        0.0
    };
    let capture_gap = if m.snip { GAP } else { 0.0 };
    let volume = ICON_SIZE + 8.0 + SLIDER_WIDTH + 8.0 + percent_w;
    let divider = DIVIDER_PAD * 2.0 + 1.0;
    let width_of = |chips: bool, camera: bool| {
        // What goes before the volume, with the divider after it.
        let before = if records(m) {
            save(chips)
                + LENGTH_GAP
                + length_w
                + GAP
                + record(chips)
                + capture_gap
                + capture_w
                + divider
        } else if m.snip {
            capture_w + divider
        } else {
            0.0
        };
        PAD_X * 2.0 + before + volume + divider + round_buttons(m, camera)
    };
    let camera = records(m) && m.camera.chosen();
    let show_chips = width_of(true, camera) <= room;
    let show_camera = camera && (show_chips || width_of(false, true) <= room);
    BarMetrics {
        save_w: save(show_chips),
        record_w: record(show_chips),
        capture_w,
        length_w,
        percent_w,
        width: width_of(show_chips, show_camera),
        show_chips,
        show_camera,
    }
}

/// The width of the round buttons: the Creator has one more, the microphone,
/// and with `camera` another.
fn round_buttons(m: &Model, camera: bool) -> f32 {
    let rounds = if records(m) { 4.0 } else { 3.0 } + if camera { 1.0 } else { 0.0 };
    ITEM_H * rounds + GAP * (rounds - 1.0)
}

/// Where the top of the bar is in a window `screen_h` high.
pub(super) fn bar_top(screen_h: f32) -> f32 {
    (screen_h - BOTTOM_MARGIN - PILL_HEIGHT).round()
}

/// Space between the save button and the length chip.
const LENGTH_GAP: f32 = 4.0;

/// The length of a clip in few characters: `30 s`, `2 min`, `1:30`.
pub(super) fn length_label(seconds: u32) -> String {
    match (seconds / 60, seconds % 60) {
        (0, s) => format!("{s} s"),
        (m, 0) => format!("{m} min"),
        (m, s) => format!("{m}:{s:02}"),
    }
}

/// The volume icon for a level: muted, low or high.
fn volume_icon(volume: f32) -> char {
    if volume <= 0.0 {
        icons::VOLUME_MUTE
    } else if volume < 0.5 {
        icons::VOLUME_LOW
    } else {
        icons::VOLUME_HIGH
    }
}

fn divider_at(ui: &mut Ui, theme: &Theme, x: f32, cy: f32) -> f32 {
    ui.rect(
        Rect::new(x + DIVIDER_PAD, cy - 10.0, 1.0, 20.0),
        0.5,
        theme.track,
    );
    x + DIVIDER_PAD * 2.0 + 1.0
}

impl Controls {
    pub(super) fn draw_pill(&mut self, ui: &mut Ui, m: &Model) -> Rect {
        let t = &m.theme;
        let (screen_w, screen_h) = ui.logical_size();
        let metrics = bar_metrics(ui, m, screen_w - 16.0);

        let pill = Rect::new(
            ((screen_w - metrics.width) / 2.0).round().max(8.0),
            bar_top(screen_h),
            metrics.width.round(),
            PILL_HEIGHT,
        );
        self.register(Hit::Pill, pill);
        let cy = pill.y + PILL_HEIGHT / 2.0;

        ui.shadow(pill, PILL_HEIGHT / 2.0, 22.0, t.shadow);
        ui.panel(pill, PILL_HEIGHT / 2.0, t.surface, t.border, 1.0);

        let line_h = ui.measure("Ag", BODY).1;
        let row = Row {
            cy,
            text_y: cy - line_h / 2.0,
        };
        let mut x = pill.x + PAD_X;
        if records(m) {
            x = self.save_button(ui, m, &metrics, row, x);
            x = self.length_chip_button(ui, m, &metrics, row, x + LENGTH_GAP) + GAP;
            x = self.record_button(ui, m, &metrics, row, x);
            if m.snip {
                x = self.capture_button(ui, m, &metrics, row, x + GAP);
            }
            x = divider_at(ui, t, x, cy);
        } else if m.snip {
            x = self.capture_button(ui, m, &metrics, row, x);
            x = divider_at(ui, t, x, cy);
        }
        x = self.pill_volume(ui, m, &metrics, row, x);
        x = divider_at(ui, t, x, cy);
        self.pill_toggles(ui, m, &metrics, row, x);
        // The selector opens where the strip is.
        if self.length_open {
            self.draw_length_selector(ui, m, pill);
        } else {
            self.draw_take_strip(ui, m, pill);
        }
        pill
    }

    fn pill_volume(
        &mut self,
        ui: &mut Ui,
        m: &Model,
        met: &BarMetrics,
        row: Row,
        mut x: f32,
    ) -> f32 {
        let t = &m.theme;
        ui.icon(
            volume_icon(m.volume),
            x + ICON_SIZE / 2.0,
            row.cy,
            ICON_SIZE,
            t.text,
        );
        x += ICON_SIZE + 8.0;
        self.draw_slider(ui, m, Rect::new(x, row.cy - 6.0, SLIDER_WIDTH, 12.0));
        x += SLIDER_WIDTH + 8.0;
        let percent = format!("{:.0}%", m.volume * 100.0);
        ui.text(&percent, x, row.text_y, BODY.tabular(), t.text_dim);
        x + met.percent_w
    }

    /// The round buttons at the right: picture of the game, microphone and
    /// camera (in the Creator), readouts, full screen.
    fn pill_toggles(&mut self, ui: &mut Ui, m: &Model, met: &BarMetrics, row: Row, mut x: f32) {
        let t = &m.theme;
        let round = |this: &mut Self, ui: &mut Ui, hit: Hit, x: f32, fill: Option<Color>| {
            let rect = Rect::new(x, row.cy - ITEM_H / 2.0, ITEM_H, ITEM_H);
            this.register(hit, rect);
            if let Some(fill) = fill {
                ui.rect(rect, ITEM_H / 2.0, fill);
            }
            this.wash(ui, m, hit, rect, ITEM_H / 2.0, 1.0);
            rect.center()
        };
        let (cx, cy) = round(self, ui, Hit::Still, x, None);
        ui.icon(icons::CAMERA, cx, cy, ICON_SIZE, t.text);
        x += ITEM_H + GAP;

        if records(m) {
            // The microphone is red while it is open.
            let live = m.mic.state == MicState::Live;
            let fill = live.then(|| t.error.with_alpha(0.18));
            let (cx, cy) = round(self, ui, Hit::Mic, x, fill);
            let (icon, color) = if live {
                (icons::MIC, t.error)
            } else {
                (icons::MIC_OFF, t.text_dim)
            };
            ui.icon(icon, cx, cy, ICON_SIZE, color);
            x += ITEM_H + GAP;
        }
        if met.show_camera {
            let (cx, cy) = round(self, ui, Hit::CameraView, x, None);
            let color = if m.camera.show { t.text } else { t.text_dim };
            ui.icon(icons::VIDEO, cx, cy, ICON_SIZE, color);
            x += ITEM_H + GAP;
        }

        let (cx, cy) = round(self, ui, Hit::Hud, x, None);
        let (icon, color) = if m.hud {
            (icons::EYE, t.text)
        } else {
            (icons::EYE_OFF, t.text_dim)
        };
        ui.icon(icon, cx, cy, ICON_SIZE, color);
        x += ITEM_H + GAP;

        let (cx, cy) = round(self, ui, Hit::Fullscreen, x, Some(t.segment_active));
        let icon = if m.fullscreen {
            icons::MINIMIZE
        } else {
            icons::MAXIMIZE
        };
        ui.icon(icon, cx, cy, ICON_SIZE, t.text);
    }

    /// A quick on-off pulse for something that is starting.
    pub(super) fn blink(&self) -> f32 {
        0.5 + 0.5 * (self.time * TAU / PULSE_SECS).sin().abs()
    }
}
