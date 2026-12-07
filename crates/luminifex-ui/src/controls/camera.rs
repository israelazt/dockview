//! The small view of the camera over the Creator's bar: its picture with the
//! 9:16 guide, or why there is none, and how late it arrives. The view stays
//! while it is on; only the delay's row goes with the bar. The picture itself
//! is not drawn here: the graphics put it under the interface.

use luminifex_domain::camera::{vertical_guide, CameraState};

use super::take_strip;
use super::*;
use crate::hud::ellipsize;
use crate::icons;

const MIN_W: f32 = 176.0;
const MAX_W: f32 = 320.0;
/// The share of the video's width the view takes, within those limits.
const SHARE: f32 = 0.22;
/// The row with the delay, under the picture.
const ROW_H: f32 = 28.0;
const RIGHT: f32 = 16.0;
/// Space between the view and the strip of meters, and above the view.
const AIR: f32 = 8.0;
/// Opacity of the guide's lines.
const GUIDE: f32 = 0.8;

/// Where the view goes over a bar whose top is `bar_top`, picture and row;
/// `None` if it does not fit. Its place is the same with the strip of meters
/// and without it, and with the bar on screen or away.
fn view_rect(screen_w: f32, bar_top: f32) -> Option<Rect> {
    let w = (screen_w * SHARE).clamp(MIN_W, MAX_W).round();
    let h = (w * 9.0 / 16.0).round() + ROW_H;
    let bottom = bar_top - take_strip::ABOVE_BAR - take_strip::HEIGHT - AIR;
    let rect = Rect::new((screen_w - RIGHT - w).round(), bottom - h, w, h);
    (rect.y >= AIR && rect.x >= 0.0).then_some(rect)
}

/// What is said in place of the picture; `None` when there is one.
fn instead_of_picture(state: CameraState) -> Option<Key> {
    match state {
        CameraState::Live => None,
        CameraState::None | CameraState::Absent => Some(Key::CameraAbsent),
        CameraState::Busy => Some(Key::CameraBusy),
        CameraState::Starting => Some(Key::CameraOpening),
        CameraState::NoSignal => Some(Key::CameraNoSignal),
    }
}

/// The two lines of the 9:16 box over the picture.
fn draw_guide(ui: &mut Ui, t: &Theme, picture: Rect) {
    let (left, width) = vertical_guide(picture.w, picture.h);
    let color = t.brand.with_alpha(GUIDE);
    for x in [left, left + width - 1.0] {
        ui.rect(
            Rect::new(picture.x + x, picture.y, 1.0, picture.h),
            0.0,
            color,
        );
    }
}

/// A line of one pixel around `r`, leaving its inside alone.
fn outline(ui: &mut Ui, r: Rect, color: Color) {
    for side in [
        Rect::new(r.x, r.y, r.w, 1.0),
        Rect::new(r.x, r.y + r.h - 1.0, r.w, 1.0),
        Rect::new(r.x, r.y + 1.0, 1.0, r.h - 2.0),
        Rect::new(r.x + r.w - 1.0, r.y + 1.0, 1.0, r.h - 2.0),
    ] {
        ui.rect(side, 0.0, color);
    }
}

fn draw_message(ui: &mut Ui, t: &Theme, text: &str, area: Rect) {
    ui.rect(area, 0.0, t.surface_solid);
    let text = ellipsize(ui, text, BODY, area.w - 2.0 * AIR);
    let (w, h) = ui.measure(&text, BODY);
    let (cx, cy) = area.center();
    ui.text(&text, cx - w / 2.0, cy - h / 2.0, BODY, t.text_dim);
}

impl Controls {
    /// Where the camera's picture goes, while there is one to put there.
    pub fn camera_picture(&self) -> Option<Rect> {
        self.picture
    }

    /// Draws the view, in the Creator with a camera and the view on. The
    /// picture does not fade; the delay's row is there only with the bar.
    pub(super) fn draw_camera(&mut self, ui: &mut Ui, m: &Model) {
        if !records(m) || !m.camera.show || !m.camera.chosen() {
            return;
        }
        let (screen_w, screen_h) = ui.logical_size();
        let Some(view) = view_rect(screen_w, pill::bar_top(screen_h)) else {
            return;
        };
        let t = &m.theme;
        ui.set_opacity(1.0);
        let picture = Rect::new(view.x, view.y, view.w, view.h - ROW_H);
        match instead_of_picture(m.camera.state) {
            Some(key) => draw_message(ui, t, tr(m.lang, key), picture),
            None => {
                self.picture = Some(picture);
                draw_guide(ui, t, picture);
            }
        }
        outline(ui, picture, t.border);
        if self.visibility <= 0.0 {
            return;
        }
        ui.set_opacity(self.visibility);
        self.register(Hit::CameraPanel, view);
        let row = Rect::new(view.x, picture.y + picture.h, view.w, ROW_H);
        ui.rect(row, 0.0, t.surface_solid);
        self.delay_row(ui, m, row);
        outline(ui, view, t.border);
    }

    /// Earlier, how late the camera arrives, later.
    fn delay_row(&mut self, ui: &mut Ui, m: &Model, row: Rect) {
        let t = &m.theme;
        let cy = row.y + row.h / 2.0;
        let buttons = [
            (Hit::CameraLess, icons::MINUS, row.x),
            (Hit::CameraMore, icons::PLUS, row.x + row.w - ROW_H),
        ];
        for (hit, icon, x) in buttons {
            let button = Rect::new(x, row.y, ROW_H, ROW_H);
            self.register(hit, button);
            self.wash(ui, m, hit, button, ROW_H / 2.0, 1.0);
            ui.icon(icon, x + ROW_H / 2.0, cy, 14.0, t.text);
        }
        let label =
            tr(m.lang, Key::CameraDelayValue).replace("{n}", &m.camera.delay_ms.to_string());
        let style = BODY.tabular();
        let label = ellipsize(ui, &label, style, row.w - 2.0 * ROW_H);
        let (w, h) = ui.measure(&label, style);
        ui.text(
            &label,
            row.x + (row.w - w) / 2.0,
            cy - h / 2.0,
            style,
            t.text,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::Rig;
    use super::*;
    use crate::test_model::model;
    use luminifex_domain::camera::CameraView;
    use luminifex_domain::i18n::Lang;

    fn camera(state: CameraState) -> CameraView {
        CameraView {
            state,
            device: Some(1),
            show: true,
            delay_ms: 120,
        }
    }

    fn with_camera(mut m: Model, state: CameraState) -> Model {
        m.mode = AppMode::Creator;
        m.replay.state = ReplayState::Recording;
        m.camera = camera(state);
        m
    }

    fn rig(always_visible: bool) -> Rig {
        let mut rig = Rig::creator(always_visible);
        rig.model = with_camera(model(), CameraState::Live);
        rig.frame(0.016);
        rig
    }

    fn drawn(controls: &Controls, hit: Hit) -> Option<Rect> {
        controls
            .hits
            .iter()
            .find(|(h, _)| *h == hit)
            .map(|(_, r)| *r)
    }

    /// The controls as drawn in a window of `size`, with room for `width`.
    fn drawn_in(m: &Model, size: (u32, u32), width: Option<f32>) -> Controls {
        let mut ui = Ui::new();
        ui.begin(size, 1.0);
        ui.limit_width(width);
        let mut controls = Controls::new(true);
        controls.frame(&mut ui, m, &Pointer::default(), 0.016);
        controls
    }

    fn touch(a: Rect, b: Rect) -> bool {
        a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
    }

    #[test]
    fn the_camera_stays_in_the_creator_when_the_bar_hides() {
        let mut rig = rig(false);
        rig.move_to(10.0, 10.0);
        rig.frame(0.1);
        rig.frame(0.1);
        assert!(drawn(&rig.controls, Hit::CameraPanel).is_some());
        let with_bar = rig.controls.camera_picture().expect("a picture");
        for _ in 0..60 {
            rig.frame(0.1);
        }
        assert!(!rig.controls.is_visible());
        assert!(drawn(&rig.controls, Hit::CameraPanel).is_none());
        assert_eq!(
            rig.controls.camera_picture(),
            Some(with_bar),
            "in its place"
        );
        rig.model.camera.show = false;
        rig.frame(0.1);
        assert!(rig.controls.camera_picture().is_none(), "turned off");

        let mut m = with_camera(model(), CameraState::Live);
        m.mode = AppMode::Viewer;
        let viewer = drawn_in(&m, (1280, 720), None);
        assert!(drawn(&viewer, Hit::CameraPanel).is_none() && viewer.camera_picture().is_none());
        let mut m = with_camera(model(), CameraState::Live);
        m.camera.show = false;
        let off = drawn_in(&m, (1280, 720), None);
        assert!(drawn(&off, Hit::CameraPanel).is_none() && off.camera_picture().is_none());
    }

    #[test]
    fn the_camera_button_is_there_only_with_a_camera() {
        let mut m = with_camera(model(), CameraState::Absent);
        let with = drawn_in(&m, (1280, 720), None);
        let button = drawn(&with, Hit::CameraView).expect("even unplugged");
        assert!(button.x > with.rect_of(Hit::Mic).x && button.x < with.rect_of(Hit::Hud).x);
        m.camera = CameraView::default();
        let without = drawn_in(&m, (1280, 720), None);
        assert!(drawn(&without, Hit::CameraView).is_none());
        assert!(without.rect_of(Hit::Pill).w < with.rect_of(Hit::Pill).w);

        let mut rig = rig(true);
        rig.click_on(Hit::CameraView);
        assert_eq!(rig.actions(), vec![Action::ToggleCameraView]);
    }

    #[test]
    fn a_bar_with_no_room_drops_the_camera_button_after_the_hotkeys() {
        let mut m = with_camera(model(), CameraState::Live);
        m.replay.hotkey = "Ctrl+Alt+S".into();
        m.replay.record_hotkey = "Ctrl+Alt+R".into();
        let at = |room: Option<f32>| {
            let controls = drawn_in(&m, (1280, 720), room);
            (
                controls.rect_of(Hit::Pill).w,
                controls.rect_of(Hit::ReplaySave).w,
                drawn(&controls, Hit::CameraView).is_some(),
            )
        };
        let (full, save_full, there) = at(None);
        assert!(there);
        let (short, save_short, there) = at(Some(full - 4.0 + 16.0));
        assert!(save_short < save_full && there, "the hotkeys went first");
        let (shortest, _, there) = at(Some(short - 4.0 + 16.0));
        assert!(!there && shortest < short);
    }

    #[test]
    fn the_view_does_not_touch_the_bar_or_the_strip() {
        let (w, h) = luminifex_domain::design::MIN_WINDOW;
        for size in [(w as u32, h as u32), (1920, 1080)] {
            for lang in [Lang::En, Lang::Es] {
                let mut m = with_camera(model(), CameraState::Live);
                m.lang = lang;
                let controls = drawn_in(&m, size, None);
                let view = controls.rect_of(Hit::CameraPanel);
                for other in [Hit::Pill, Hit::TakeStrip] {
                    assert!(!touch(view, controls.rect_of(other)), "{size:?} {other:?}");
                }
                assert!(view.y >= AIR && view.x + view.w <= size.0 as f32 - RIGHT + 0.5);
                let picture = controls.camera_picture().expect("a picture");
                assert!(
                    (picture.w / picture.h - 16.0 / 9.0).abs() < 0.02,
                    "{picture:?}"
                );
                m.replay.state = ReplayState::Off;
                let without = drawn_in(&m, size, None);
                assert_eq!(without.rect_of(Hit::CameraPanel), view, "with no strip too");
            }
        }
        // With no height for it, there is no view.
        let m = with_camera(model(), CameraState::Live);
        let low = drawn_in(&m, (960, 200), None);
        assert!(drawn(&low, Hit::CameraPanel).is_none());
    }

    #[test]
    fn only_a_live_camera_leaves_room_for_the_picture() {
        for state in [
            CameraState::Absent,
            CameraState::Busy,
            CameraState::Starting,
            CameraState::NoSignal,
        ] {
            let controls = drawn_in(&with_camera(model(), state), (1280, 720), None);
            assert!(drawn(&controls, Hit::CameraPanel).is_some(), "{state:?}");
            assert!(controls.camera_picture().is_none(), "{state:?}");
            assert!(instead_of_picture(state).is_some(), "{state:?}");
        }
        let live = drawn_in(&with_camera(model(), CameraState::Live), (1280, 720), None);
        assert!(live.camera_picture().is_some());
    }

    #[test]
    fn the_delay_buttons_ask_for_a_step() {
        let mut rig = rig(true);
        rig.click_on(Hit::CameraLess);
        rig.click_on(Hit::CameraMore);
        assert_eq!(
            rig.actions(),
            vec![Action::CameraDelay(-1), Action::CameraDelay(1)]
        );
        rig.click_on(Hit::CameraPanel);
        assert!(rig.actions().is_empty(), "the background is not a button");
        assert!(rig.controls.over_controls() && !rig.controls.wants_pointer());
        for lang in [Lang::En, Lang::Es] {
            let mut m = model();
            m.lang = lang;
            for hit in [Hit::CameraView, Hit::CameraLess, Hit::CameraMore] {
                assert!(super::super::tooltip::tooltip_for(hit, &m).is_some_and(|t| !t.is_empty()));
            }
        }
    }
}
