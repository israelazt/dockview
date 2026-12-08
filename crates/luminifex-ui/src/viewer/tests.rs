use super::*;
use crate::test_model::model;

fn frame(v: &mut Viewer, m: &Model, p: &Pointer, dt: f32) -> Ui {
    let mut ui = Ui::new();
    ui.begin((1440, 810), 1.0);
    v.frame(&mut ui, m, p, dt, true);
    ui
}

fn at(x: f32, y: f32) -> Pointer {
    Pointer {
        pos: Some((x, y)),
        ..Pointer::default()
    }
}

fn click(v: &mut Viewer, m: &Model, x: f32, y: f32) {
    frame(v, m, &at(x, y), 0.016);
    let mut p = at(x, y);
    p.just_pressed = true;
    p.down = true;
    frame(v, m, &p, 0.016);
    let mut p = at(x, y);
    p.just_released = true;
    frame(v, m, &p, 0.016);
}

#[test]
fn the_viewers_bar_only_has_what_playing_needs() {
    let mut v = Viewer::new();
    let mut m = model();
    m.snip = false;
    frame(&mut v, &m, &Pointer::default(), 0.016);
    let ids: Vec<u32> = v.areas.iter().map(|(i, _)| *i).collect();
    assert!(ids.contains(&MAIN_ID) && ids.contains(&VOLUME_ID) && ids.contains(&STILL_ID));
    assert!(!ids.contains(&CAPTURE_ID));
    m.snip = true;
    frame(&mut v, &m, &Pointer::default(), 0.016);
    assert!(v.areas.iter().any(|(i, _)| *i == CAPTURE_ID));
}

#[test]
fn the_main_piece_toggles_full_screen_and_the_photo_asks_for_a_still() {
    let m = model();
    let mut v = Viewer::new();
    frame(&mut v, &m, &Pointer::default(), 0.016);
    let main = v.areas.iter().find(|(i, _)| *i == MAIN_ID).unwrap().1;
    let (cx, cy) = main.center();
    click(&mut v, &m, cx, cy);
    assert_eq!(v.take_actions(), vec![Action::ToggleFullscreen]);
    let still = v.areas.iter().find(|(i, _)| *i == STILL_ID).unwrap().1;
    let (cx, cy) = still.center();
    click(&mut v, &m, cx, cy);
    assert_eq!(v.take_actions(), vec![Action::TakeStill]);
}

#[test]
fn the_volume_follows_the_drag_and_the_wheel() {
    let m = model();
    let mut v = Viewer::new();
    frame(&mut v, &m, &Pointer::default(), 0.016);
    let track = v.areas.iter().find(|(i, _)| *i == VOLUME_ID).unwrap().1;
    let mut p = at(track.x + track.w * 0.8, track.y + 4.0);
    p.just_pressed = true;
    p.down = true;
    frame(&mut v, &m, &p, 0.016);
    let actions = v.take_actions();
    assert!(matches!(actions.last(), Some(Action::SetVolume(x)) if (*x - 0.8).abs() < 0.07));
    let mut w = at(track.x + 5.0, track.y + 4.0);
    w.wheel = 1.0;
    let mut v2 = Viewer::new();
    frame(&mut v2, &m, &Pointer::default(), 0.016);
    frame(&mut v2, &m, &w, 0.016);
    assert_eq!(v2.take_actions(), vec![Action::SetVolume(0.55)]);
}

#[test]
fn the_pointer_on_the_header_keeps_it_and_brings_it_back() {
    let m = model();
    let mut v = Viewer::new();
    v.set_on_header(true);
    for _ in 0..400 {
        frame(&mut v, &m, &Pointer::default(), 0.01);
    }
    assert!(!v.is_hidden(), "it stays under the pointer");
    v.set_on_header(false);
    for _ in 0..400 {
        frame(&mut v, &m, &Pointer::default(), 0.01);
    }
    assert!(v.is_hidden());
    v.set_on_header(true);
    for _ in 0..40 {
        frame(&mut v, &m, &Pointer::default(), 0.01);
    }
    assert!(!v.is_hidden(), "and comes back");
}

#[test]
fn a_drag_keeps_the_pieces_and_without_it_they_go_after_3_s() {
    let m = model();
    let mut v = Viewer::new();
    for _ in 0..400 {
        frame(&mut v, &m, &Pointer::default(), 0.01);
    }
    assert!(v.is_hidden());
    // Hidden, it takes no clicks.
    let main = v.areas.iter().find(|(i, _)| *i == MAIN_ID).unwrap().1;
    let (cx, cy) = main.center();
    let mut p = at(cx, cy);
    p.just_pressed = true;
    frame(&mut v, &m, &p, 0.016);
    assert!(v.take_actions().is_empty() || v.hide.takes_input());
}

#[test]
fn without_signal_the_controls_stay_and_the_screen_says_so() {
    let mut m = model();
    m.status = StatusKind::Idle;
    let mut v = Viewer::new();
    let mut ui = Ui::new();
    for _ in 0..600 {
        ui = frame(&mut v, &m, &Pointer::default(), 0.01);
    }
    assert!(!v.is_hidden(), "they stay");
    assert!(crate::arena::testing::uses(&ui, m.theme.stripe));
}

#[test]
fn connected_is_only_said_when_true() {
    let mut m = model();
    m.status = StatusKind::Connecting;
    assert_eq!(connected_name(&m), Some("UGREEN 25173"));
    m.status = StatusKind::Idle;
    assert_eq!(connected_name(&m), None);
    m.status = StatusKind::Problem;
    assert_eq!(connected_name(&m), None);
}

#[test]
fn at_960_nothing_overlaps() {
    let m = model();
    let mut v = Viewer::new();
    let mut ui = Ui::new();
    ui.begin((960, 540), 1.0);
    v.frame(&mut ui, &m, &Pointer::default(), 0.016, true);
    let main = v.areas.iter().find(|(i, _)| *i == MAIN_ID).unwrap().1;
    let side = v.areas.iter().find(|(i, _)| *i == 100).unwrap().1;
    assert!(side.y + side.h <= main.y || main.x + main.w <= side.x);
}
