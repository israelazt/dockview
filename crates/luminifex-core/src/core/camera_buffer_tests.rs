//! The camera the buffer keeps for clips, on fakes (D17): when it is told of
//! it and what it costs.

use luminifex_domain::camera::CAMERA_MBPS;
use luminifex_domain::navigation::AppMode;
use luminifex_domain::settings::{replay_memory_bytes, AppSettings};
use luminifex_domain::sources::CaptureStatus;
use luminifex_domain::view::Action;

use super::camera_tests::{cameras, go, rig, rig_in_a_take, rig_set, with_camera, A_TICK, CAMERA};
use crate::testing::rig::Rig;
use crate::testing::sources::running_capture;

#[test]
fn the_buffer_has_the_camera_in_the_creator_and_not_outside() {
    let mut rig = rig();
    go(&mut rig, AppMode::Creator);
    assert!(matches!(cameras(&rig).last(), Some(Some(_))));
    go(&mut rig, AppMode::Settings);
    assert!(matches!(cameras(&rig).last(), Some(Some(_))));
    go(&mut rig, AppMode::Studio);
    assert_eq!(cameras(&rig).last(), Some(&None));
}

#[test]
fn the_buffer_is_told_of_the_camera_once_until_it_changes() {
    let mut rig = rig();
    go(&mut rig, AppMode::Creator);
    rig.advance(A_TICK);
    rig.advance(A_TICK);
    assert_eq!(cameras(&rig).len(), 1);
    rig.core.apply(Action::SelectCamera(None));
    rig.advance(A_TICK);
    rig.advance(A_TICK);
    assert_eq!(cameras(&rig).len(), 2);
    assert_eq!(cameras(&rig)[1], None);
}

#[test]
fn a_buffer_turned_on_again_gets_the_camera() {
    let mut rig = rig();
    go(&mut rig, AppMode::Creator);
    let told = cameras(&rig).len();
    rig.core.apply(Action::ToggleReplay);
    rig.advance(A_TICK);
    rig.core.apply(Action::ToggleReplay);
    rig.advance(A_TICK);
    assert_eq!(cameras(&rig).len(), told + 1);
    assert!(matches!(cameras(&rig).last(), Some(Some(_))));
}

#[test]
fn the_camera_is_not_taken_from_a_take_by_changing_mode() {
    let mut rig = rig_in_a_take();
    let told = cameras(&rig).len();
    go(&mut rig, AppMode::Studio);
    go(&mut rig, AppMode::Viewer);
    assert_eq!(cameras(&rig).len(), told);
}

/// Makes the camera open now report picture at `fps`.
fn at_rate(rig: &mut Rig, fps: u32) {
    let mut status = running_capture();
    if let CaptureStatus::Running { native, .. } = &mut status {
        native.fps = fps;
    }
    reports(rig, status);
}

/// Makes the capture opened last report `status`.
fn reports(rig: &mut Rig, status: CaptureStatus) {
    let capture = rig.sources.lock().unwrap().last_capture();
    capture.lock().unwrap().status = status;
    rig.advance(A_TICK);
}

/// A rig in the Creator whose camera gives 50 fps, and what the buffer has
/// been told by then.
fn at_50() -> (Rig, Vec<Option<u32>>) {
    let mut rig = rig();
    go(&mut rig, AppMode::Creator);
    at_rate(&mut rig, 50);
    let told = cameras(&rig);
    assert_eq!(told.last(), Some(&Some(50)));
    (rig, told)
}

#[test]
fn a_camera_that_drops_keeps_its_rate_and_the_buffer_keeps_its_footage() {
    let (mut rig, told) = at_50();
    reports(
        &mut rig,
        CaptureStatus::Disconnected {
            reason: "unplugged".into(),
        },
    );
    rig.advance(A_TICK);
    assert_eq!(cameras(&rig), told, "told nothing, so nothing is forgotten");
}

#[test]
fn hiding_the_window_does_not_make_the_buffer_forget_the_camera() {
    let (mut rig, told) = at_50();
    rig.core.set_window_hidden(true);
    rig.advance(A_TICK);
    rig.advance(A_TICK);
    assert_eq!(cameras(&rig), told);
}

#[test]
fn another_camera_does_not_inherit_the_rate() {
    let mut rig = Rig::builder()
        .video(&[
            ("UGREEN 25173", "link:ugreen"),
            ("Integrated Camera", CAMERA),
            ("Another Camera", "link:other"),
        ])
        .settings(with_camera(CAMERA))
        .build();
    go(&mut rig, AppMode::Creator);
    at_rate(&mut rig, 50);
    // With the window hidden the new one is not opened yet.
    rig.core.set_window_hidden(true);
    rig.advance(A_TICK);
    rig.core.apply(Action::SelectCamera(Some(2)));
    rig.advance(A_TICK);
    assert_eq!(cameras(&rig).last(), Some(&Some(30)));
}

#[test]
fn the_real_rate_of_the_camera_reaches_the_buffer() {
    let mut rig = rig();
    go(&mut rig, AppMode::Creator);
    let capture = rig.sources.lock().unwrap().last_capture();
    let mut status = running_capture();
    if let CaptureStatus::Running { native, .. } = &mut status {
        native.fps = 50;
    }
    capture.lock().unwrap().status = status;
    rig.advance(A_TICK);
    assert_eq!(cameras(&rig).last(), Some(&Some(50)));
}

#[test]
fn the_memory_counts_the_chosen_camera() {
    for (settings, camera) in [
        (AppSettings::default(), 0),
        (with_camera(CAMERA), CAMERA_MBPS),
    ] {
        let wanted = replay_memory_bytes(
            settings.replay_seconds,
            settings.replay_bitrate_mbps + camera,
        );
        let rig = rig_set(settings);
        assert_eq!(rig.core.model().replay.memory_bytes, wanted);
    }
}

#[test]
fn choosing_a_camera_shortens_a_replay_that_no_longer_fits() {
    // 600 s fit in a fifth of 16 GB at 40 Mbps, not with the camera too.
    let mut rig = rig_set(AppSettings {
        replay_seconds: 600,
        ..AppSettings::default()
    });
    go(&mut rig, AppMode::Creator);
    assert_eq!(rig.core.model().replay.keep_seconds, 600);
    rig.core.apply(Action::SelectCamera(Some(1)));
    rig.advance(A_TICK);
    assert_eq!(rig.core.model().replay.keep_seconds, 420);
    assert_eq!(rig.replay.lock().unwrap().keep.last(), Some(&422.0));
}
