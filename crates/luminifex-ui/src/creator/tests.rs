use super::*;
use crate::arena::type_scale::DATA;
use crate::test_model::model;
use luminifex_domain::design::{rem, MIN_WINDOW};
use luminifex_domain::i18n::Lang;
use luminifex_domain::view::{RecState, ReplayState};

fn creator_model() -> Model {
    let mut m = model();
    m.mode = luminifex_domain::navigation::AppMode::Creator;
    m.replay.hotkey = "Ctrl+Alt+S".into();
    m.replay.record_hotkey = "Ctrl+Alt+R".into();
    m
}

fn frame(c: &mut Creator, m: &Model, p: &Pointer) {
    let mut ui = Ui::new();
    ui.begin((1440, 810), 1.0);
    ui.set_inset_top(64.0);
    c.frame(&mut ui, m, p, 0.016);
}

fn click(c: &mut Creator, m: &Model, at: (f32, f32)) {
    let mut p = Pointer {
        pos: Some(at),
        ..Pointer::default()
    };
    frame(c, m, &p);
    p.just_pressed = true;
    frame(c, m, &p);
    p.just_pressed = false;
    p.just_released = true;
    frame(c, m, &p);
}

fn footer(w: f32) -> [Rect; 4] {
    layout::layout(w, 746.0).footer
}

#[test]
fn play_and_record_starts_and_goes_full_screen_in_one_step() {
    let m = creator_model();
    let mut c = Creator::new();
    let play = footer(1440.0)[3];
    click(&mut c, &m, play.center());
    assert_eq!(
        c.take_actions(),
        vec![Action::ToggleRecord, Action::ToggleFullscreen]
    );
}

#[test]
fn back_to_the_game_does_not_restart_anything() {
    let mut m = creator_model();
    m.rec.state = RecState::Recording;
    let mut c = Creator::new();
    click(&mut c, &m, footer(1440.0)[3].center());
    assert_eq!(c.take_actions(), vec![Action::ToggleFullscreen]);
}

#[test]
fn just_record_and_save_clip_ask_for_their_own_action() {
    let m = creator_model();
    let mut c = Creator::new();
    click(&mut c, &m, footer(1440.0)[2].center());
    assert_eq!(c.take_actions(), vec![Action::ToggleRecord]);
    click(&mut c, &m, footer(1440.0)[1].center());
    assert_eq!(c.take_actions(), vec![Action::SaveReplay]);
}

#[test]
fn the_summary_counts_the_real_files() {
    let mut m = creator_model();
    m.take.game_sound = true;
    assert_eq!(files_text_of(&m), "2 separate files");
    m.take.game_sound = false;
    assert_eq!(files_text_of(&m), "1 file");
    m.mic.state = MicState::Live;
    m.camera.state = luminifex_domain::camera::CameraState::Live;
    m.camera.device = Some(1);
    assert_eq!(files_text_of(&m), "3 separate files");
}

fn files_text_of(m: &Model) -> String {
    super::footer::files_text(m)
}

use luminifex_domain::view::MicState;

#[test]
fn sources_cannot_change_while_recording() {
    let mut m = creator_model();
    m.rec.state = RecState::Recording;
    let mut c = Creator::new();
    let l = layout::layout(1440.0, 746.0);
    // The microphone button, at the right end of its info bar.
    let btn = (l.mic.info.x + l.mic.info.w - 20.0, l.mic.info.y + 48.0);
    click(&mut c, &m, btn);
    assert!(c.take_actions().is_empty());
    assert_eq!(c.take_notices(), vec![Key::ToastStopToChange]);
}

#[test]
fn the_microphone_button_toggles_it_when_idle() {
    let m = creator_model();
    let mut c = Creator::new();
    let l = layout::layout(1440.0, 746.0);
    let btn = (l.mic.info.x + l.mic.info.w - 20.0, l.mic.info.y + 48.0);
    click(&mut c, &m, btn);
    assert_eq!(c.take_actions(), vec![Action::ToggleMic]);
}

#[test]
fn each_tile_lists_its_own_devices() {
    let mut m = creator_model();
    m.camera.device = None;
    let mut c = Creator::new();
    let l = layout::layout(1440.0, 746.0);
    // Pressing the origin of the camera opens only the cameras.
    let at = (l.camera.info.x + 40.0, l.camera.info.y + 60.0);
    click(&mut c, &m, at);
    assert_eq!(c.picking(), Some(Which::Camera));
}

#[test]
fn the_bars_follow_the_level_and_rest_when_off() {
    let mut m = creator_model();
    m.mic.state = MicState::Live;
    m.mic.level = 0.9;
    let mut c = Creator::new();
    for _ in 0..5 {
        frame(&mut c, &m, &Pointer::default());
    }
    assert_eq!(c.levels.len(), 5);
    assert!(c.levels.iter().all(|l| (*l - 0.9).abs() < 1e-6));
}

#[test]
fn the_views_are_given_to_the_renderer() {
    let m = creator_model();
    let mut c = Creator::new();
    frame(&mut c, &m, &Pointer::default());
    assert!(c.views().console.is_some());
}

fn fullscreen_model() -> Model {
    let mut m = creator_model();
    m.fullscreen = true;
    m
}

fn frame_full(c: &mut Creator, m: &Model, p: &Pointer, dt: f32) {
    let mut ui = Ui::new();
    ui.begin((1440, 810), 1.0);
    c.frame(&mut ui, m, p, dt);
}

#[test]
fn exiting_full_screen_does_not_stop_the_take() {
    let mut m = fullscreen_model();
    m.rec.state = RecState::Recording;
    let mut c = Creator::with_always(true);
    frame_full(&mut c, &m, &Pointer::default(), 0.016);
    let exit = c.areas[0];
    let mut p = Pointer {
        pos: Some(exit.center()),
        ..Pointer::default()
    };
    frame_full(&mut c, &m, &p, 0.016);
    p.just_pressed = true;
    frame_full(&mut c, &m, &p, 0.016);
    p.just_pressed = false;
    p.just_released = true;
    frame_full(&mut c, &m, &p, 0.016);
    assert_eq!(c.take_actions(), vec![Action::ToggleFullscreen]);
}

#[test]
fn record_all_appears_when_not_recording() {
    let m = fullscreen_model();
    let mut c = Creator::with_always(true);
    frame_full(&mut c, &m, &Pointer::default(), 0.016);
    // The right-most piece is the record one.
    let main = c
        .areas
        .iter()
        .max_by(|a, b| a.x.total_cmp(&b.x))
        .copied()
        .unwrap();
    let mut p = Pointer {
        pos: Some(main.center()),
        ..Pointer::default()
    };
    frame_full(&mut c, &m, &p, 0.016);
    p.just_pressed = true;
    frame_full(&mut c, &m, &p, 0.016);
    p.just_pressed = false;
    p.just_released = true;
    frame_full(&mut c, &m, &p, 0.016);
    assert_eq!(c.take_actions(), vec![Action::ToggleRecord]);
}

#[test]
fn the_monitor_is_never_in_the_video_rect() {
    let mut m = fullscreen_model();
    m.camera.state = luminifex_domain::camera::CameraState::Live;
    m.camera.device = Some(1);
    m.camera.show = true;
    let mut c = Creator::with_always(true);
    frame_full(&mut c, &m, &Pointer::default(), 0.016);
    let view = c.views().camera.expect("the monitor");
    assert_eq!(view.w, 304.0);
    assert!((view.w / view.h - 16.0 / 9.0).abs() < 0.01);
    assert_eq!(c.views().console, None, "the game fills the window");
}

#[test]
fn the_layer_slides_away_and_takes_no_clicks() {
    let m = fullscreen_model();
    let mut c = Creator::new();
    for _ in 0..400 {
        frame_full(&mut c, &m, &Pointer::default(), 0.01);
    }
    assert!(!c.is_visible());
    assert!(c.areas.is_empty(), "nothing to click while hidden");
}

#[test]
fn the_strip_counts_the_replay_until_it_is_full() {
    let mut m = creator_model();
    m.replay.state = ReplayState::Recording;
    m.replay.keep_seconds = 180;
    m.replay.buffered_seconds = 72.9;
    m.lang = Lang::En;
    assert_eq!(save_help(&m), "Replay 1:12 of 3:00");
    m.lang = Lang::Es;
    assert_eq!(save_help(&m), "Repetición 1:12 de 3:00");
    // Off, or during a take, it says what the button saves.
    m.rec.state = RecState::Recording;
    assert_eq!(save_help(&m), "Últimos 3 min, Ctrl+Alt+S");
    m.rec.state = RecState::Idle;
    m.replay.state = ReplayState::Off;
    assert_eq!(save_help(&m), "Últimos 3 min, Ctrl+Alt+S");
}

#[test]
fn a_full_replay_says_it_is_ready() {
    let mut m = creator_model();
    m.replay.state = ReplayState::Recording;
    m.replay.keep_seconds = 180;
    m.replay.buffered_seconds = 179.2;
    m.lang = Lang::En;
    assert_eq!(save_help(&m), "3:00 ready, Ctrl+Alt+S");
    m.lang = Lang::Es;
    assert_eq!(save_help(&m), "3:00 listos, Ctrl+Alt+S");
    m.replay.hotkey.clear();
    assert_eq!(save_help(&m), "3:00 listos");
}

#[test]
fn the_replay_line_fits_the_smallest_window_in_both_languages() {
    let (w, h) = MIN_WINDOW;
    let [save, ..] = layout::save_parts(layout::layout(w, h - 64.0).footer[1]);
    let room = save.w - 2.0 * rem(2.0);
    let mut ui = Ui::new();
    ui.begin((w as u32, h as u32), 1.0);
    let mut m = creator_model();
    m.replay.state = ReplayState::Recording;
    m.replay.keep_seconds = 900;
    for lang in [Lang::En, Lang::Es] {
        m.lang = lang;
        for held in [899.0 - 2.0, 900.0] {
            m.replay.buffered_seconds = held;
            let text = save_help(&m);
            let width = DATA.measure(&mut ui, &text).0;
            assert!(width <= room, "{text}: {width} in {room}");
        }
    }
}

#[test]
fn the_clip_length_changes_without_leaving_the_creator() {
    let mut m = creator_model();
    m.replay.keep_seconds = 120;
    let mut c = Creator::new();
    let [_, shorter, _, longer] = layout::save_parts(footer(1440.0)[1]);
    click(&mut c, &m, shorter.center());
    assert_eq!(c.take_actions(), vec![Action::ReplayLength(-1)]);
    click(&mut c, &m, longer.center());
    assert_eq!(c.take_actions(), vec![Action::ReplayLength(1)]);
}

#[test]
fn the_clip_length_stops_at_both_ends() {
    let mut m = creator_model();
    let [_, shorter, _, longer] = layout::save_parts(footer(1440.0)[1]);
    let mut c = Creator::new();
    m.replay.keep_seconds = 5;
    click(&mut c, &m, shorter.center());
    assert!(c.take_actions().is_empty());
    m.replay.keep_seconds = 900;
    m.replay.at_limit = true;
    click(&mut c, &m, longer.center());
    assert!(c.take_actions().is_empty());
}
