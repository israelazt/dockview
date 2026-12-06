//! The Creator's camera, on fakes (R13, D13).

use std::time::Duration;

use luminifex_domain::camera::{CameraState, CAMERA_MBPS};
use luminifex_domain::events::AppEvent;
use luminifex_domain::navigation::AppMode;
use luminifex_domain::recording::{RecordingInfo, RecordingState};
use luminifex_domain::scene::{Scene, SourceRef};
use luminifex_domain::settings::AppSettings;
use luminifex_domain::sources::CaptureStatus;
use luminifex_domain::take::minutes_left;
use luminifex_domain::view::Action;

use crate::testing::replay::idle_info;
use crate::testing::rig::Rig;

pub(super) const A_TICK: Duration = Duration::from_millis(100);
const MAIN: &str = "link:ugreen";
pub(super) const CAMERA: &str = "link:webcam";

/// The usual devices with these settings; the first card is the main source.
pub(super) fn rig_set(settings: AppSettings) -> Rig {
    Rig::builder()
        .video(&[("UGREEN 25173", MAIN), ("Integrated Camera", CAMERA)])
        .audio(&[
            ("Microphone (Integrated Camera)", "audio:webcam"),
            ("HDMI (UGREEN 25173)", "audio:ugreen"),
        ])
        .settings(settings)
        .build()
}

pub(super) fn with_camera(link: &str) -> AppSettings {
    AppSettings {
        camera_device: Some(link.into()),
        ..AppSettings::default()
    }
}

pub(super) fn rig() -> Rig {
    rig_set(with_camera(CAMERA))
}

/// A saved scene with the camera's card drawn over the main source.
fn rig_with_scene() -> Rig {
    let card = |link: &str| SourceRef::Capture {
        symbolic_link: link.into(),
    };
    let mut scene = Scene::with_base("Two", card(MAIN));
    scene.add_layer(card(CAMERA));
    rig_set(AppSettings {
        scenes: vec![scene],
        active_scene: Some(0),
        ..with_camera(CAMERA)
    })
}

pub(super) fn go(rig: &mut Rig, mode: AppMode) {
    rig.core.apply(Action::GoTo(mode));
    rig.advance(A_TICK);
}

/// How many captures of `link` are open now.
fn open(rig: &Rig, link: &str) -> usize {
    rig.sources
        .lock()
        .unwrap()
        .captures
        .iter()
        .map(|c| c.lock().unwrap())
        .filter(|c| c.alive && c.link == link)
        .count()
}

/// How many times `link` was opened.
fn times_opened(rig: &Rig, link: &str) -> usize {
    rig.sources
        .lock()
        .unwrap()
        .captures
        .iter()
        .filter(|c| c.lock().unwrap().link == link)
        .count()
}

fn state(rig: &Rig) -> CameraState {
    rig.core.model().camera.state
}

/// The fake recorder says a file is being written, or not.
fn says(rig: &mut Rig, state: RecordingState) {
    rig.replay.lock().unwrap().info = Some(RecordingInfo {
        state,
        ..idle_info()
    });
    rig.advance(A_TICK);
}

/// A rig in the Creator with a take being recorded.
pub(super) fn rig_in_a_take() -> Rig {
    let mut rig = rig();
    go(&mut rig, AppMode::Creator);
    rig.core.apply(Action::ToggleRecord);
    rig.advance(A_TICK);
    says(&mut rig, RecordingState::Recording);
    rig
}

#[test]
fn the_chosen_camera_opens_in_the_creator_and_closes_outside() {
    let mut rig = rig();
    assert_eq!(open(&rig, CAMERA), 0, "not in the viewer");
    go(&mut rig, AppMode::Creator);
    assert_eq!(open(&rig, CAMERA), 1);
    assert_eq!(state(&rig), CameraState::Live);
    assert_eq!(rig.core.model().camera.device, Some(1));
    let options = rig
        .sources
        .lock()
        .unwrap()
        .last_capture()
        .lock()
        .unwrap()
        .options;
    assert!(options.nv12);
    go(&mut rig, AppMode::Settings);
    assert_eq!(open(&rig, CAMERA), 1, "Settings keeps the Creator's rules");
    go(&mut rig, AppMode::Studio);
    assert_eq!(open(&rig, CAMERA), 0);
    go(&mut rig, AppMode::Viewer);
    assert_eq!(open(&rig, CAMERA), 0);
}

#[test]
fn without_a_chosen_camera_nothing_opens() {
    let mut rig = rig_set(AppSettings::default());
    go(&mut rig, AppMode::Creator);
    assert_eq!(open(&rig, CAMERA), 0);
    assert_eq!(state(&rig), CameraState::None);
    rig.core.apply(Action::SelectCamera(Some(1)));
    assert_eq!(open(&rig, CAMERA), 1);
    assert_eq!(
        rig.saved_soon().unwrap().camera_device.as_deref(),
        Some(CAMERA)
    );
    rig.core.apply(Action::SelectCamera(None));
    assert_eq!(open(&rig, CAMERA), 0);
    assert_eq!(state(&rig), CameraState::None);
}

#[test]
fn the_main_source_is_never_opened_again_as_the_camera() {
    let mut rig = rig_set(with_camera(MAIN));
    go(&mut rig, AppMode::Creator);
    assert_eq!(times_opened(&rig, MAIN), 1);
    assert_eq!(state(&rig), CameraState::Busy);
}

#[test]
fn choosing_the_cameras_card_as_the_main_source_takes_it_from_the_camera() {
    let mut rig = rig();
    go(&mut rig, AppMode::Creator);
    rig.core.apply(Action::SelectVideo(1));
    assert_eq!(open(&rig, CAMERA), 1, "once: as the main source");
    rig.advance(A_TICK);
    assert_eq!(open(&rig, CAMERA), 1);
    assert_eq!(state(&rig), CameraState::Busy);
}

#[test]
fn a_scene_that_runs_keeps_its_card_and_the_camera_says_it_is_busy() {
    let mut rig = rig_with_scene();
    go(&mut rig, AppMode::Studio);
    rig.core.apply(Action::ToggleRecord);
    rig.advance(A_TICK);
    says(&mut rig, RecordingState::Recording);
    go(&mut rig, AppMode::Creator);
    assert_eq!(open(&rig, CAMERA), 1, "the scene's");
    assert_eq!(times_opened(&rig, CAMERA), 1);
    assert_eq!(state(&rig), CameraState::Busy);
}

#[test]
fn leaving_the_creator_frees_the_card_before_the_scene_needs_it() {
    let mut rig = rig_with_scene();
    go(&mut rig, AppMode::Creator);
    assert_eq!(open(&rig, CAMERA), 1, "the camera's");
    assert!(rig.core.scenes.overlays.is_empty());
    go(&mut rig, AppMode::Studio);
    assert_eq!(rig.core.scenes.overlays.len(), 1, "the scene got the card");
    assert_eq!(open(&rig, CAMERA), 1);
}

#[test]
fn a_camera_that_drops_out_is_opened_again() {
    let mut rig = rig();
    go(&mut rig, AppMode::Creator);
    rig.sources
        .lock()
        .unwrap()
        .last_capture()
        .lock()
        .unwrap()
        .status = CaptureStatus::Disconnected {
        reason: "unplugged".into(),
    };
    rig.advance(A_TICK);
    assert_eq!(state(&rig), CameraState::NoSignal);
    rig.advance(Duration::from_secs(3));
    assert_eq!(times_opened(&rig, CAMERA), 2);
    assert_eq!(open(&rig, CAMERA), 1);
}

#[test]
fn a_camera_plugged_in_later_opens() {
    let mut rig = rig_set(with_camera("link:later"));
    go(&mut rig, AppMode::Creator);
    assert_eq!(state(&rig), CameraState::Absent);
    let later = luminifex_domain::device::VideoDevice {
        friendly_name: "pacoxi".into(),
        symbolic_link: "link:later".into(),
    };
    rig.sources.lock().unwrap().devices.video.push(later);
    rig.advance(A_TICK);
    assert_eq!(open(&rig, "link:later"), 1);
    assert_eq!(state(&rig), CameraState::Live);
}

#[test]
fn the_camera_stays_open_while_a_take_goes_on_in_the_studio() {
    let mut rig = rig_in_a_take();
    go(&mut rig, AppMode::Studio);
    assert_eq!(open(&rig, CAMERA), 1);
    go(&mut rig, AppMode::Viewer);
    assert_eq!(open(&rig, CAMERA), 1);
    says(&mut rig, RecordingState::Idle);
    assert_eq!(open(&rig, CAMERA), 0);
    assert_eq!(times_opened(&rig, CAMERA), 1);
}

#[test]
fn the_camera_cannot_be_changed_during_a_take() {
    let mut rig = rig_in_a_take();
    rig.core.take_events();
    rig.core.apply(Action::SelectCamera(None));
    assert_eq!(rig.core.take_events(), [AppEvent::StopRecordingFirst]);
    assert_eq!(open(&rig, CAMERA), 1);
}

#[test]
fn hiding_the_window_closes_the_camera_unless_a_take_goes_on() {
    let mut rig = rig();
    go(&mut rig, AppMode::Creator);
    rig.core.set_window_hidden(true);
    rig.advance(A_TICK);
    assert_eq!(open(&rig, CAMERA), 0);
    rig.core.set_window_hidden(false);
    rig.advance(A_TICK);
    assert_eq!(open(&rig, CAMERA), 1);

    let mut rig = rig_in_a_take();
    rig.core.set_window_hidden(true);
    rig.advance(A_TICK);
    assert_eq!(open(&rig, CAMERA), 1);
}

/// Asks for a take, forgetting what was said before.
fn ask_for_a_take(rig: &mut Rig) {
    rig.core.take_events();
    rig.core.apply(Action::ToggleRecord);
    rig.advance(A_TICK);
}

/// The camera the buffer had as each recording was asked for.
fn at_start(rig: &Rig) -> Vec<Option<u32>> {
    rig.replay.lock().unwrap().camera_at_start.clone()
}

/// The cameras the recorder was told of.
pub(super) fn cameras(rig: &Rig) -> Vec<Option<u32>> {
    rig.replay.lock().unwrap().cameras.clone()
}

#[test]
fn a_take_carries_the_chosen_camera() {
    let mut rig = rig();
    go(&mut rig, AppMode::Creator);
    let fps = rig.core.camera.fps(CAMERA);
    ask_for_a_take(&mut rig);
    assert_eq!(at_start(&rig), [Some(fps)]);
    assert!(!rig
        .core
        .take_events()
        .contains(&AppEvent::TakeWithoutCamera));
}

#[test]
fn a_take_without_a_camera_asks_for_none() {
    let mut rig = rig_set(AppSettings::default());
    go(&mut rig, AppMode::Creator);
    ask_for_a_take(&mut rig);
    assert_eq!(at_start(&rig), [None]);
    assert!(!rig
        .core
        .take_events()
        .contains(&AppEvent::TakeWithoutCamera));
}

#[test]
fn a_camera_without_picture_is_said_and_the_take_starts() {
    let mut rig = rig();
    go(&mut rig, AppMode::Creator);
    rig.sources
        .lock()
        .unwrap()
        .last_capture()
        .lock()
        .unwrap()
        .status = CaptureStatus::Starting;
    ask_for_a_take(&mut rig);
    assert!(rig
        .core
        .take_events()
        .contains(&AppEvent::TakeWithoutCamera));
    assert!(
        matches!(at_start(&rig)[..], [Some(_)]),
        "if it comes, it is recorded"
    );
    assert_eq!(rig.replay.lock().unwrap().targets.len(), 1);
}

#[test]
fn a_camera_that_fails_is_said_once_and_the_take_goes_on() {
    let mut rig = rig_in_a_take();
    rig.core.take_events();
    rig.replay.lock().unwrap().camera_failed = true;
    rig.advance(A_TICK);
    rig.advance(A_TICK);
    let told = rig
        .core
        .take_events()
        .into_iter()
        .filter(|e| *e == AppEvent::TakeCameraFailed)
        .count();
    assert_eq!(told, 1);
    assert_eq!(rig.replay.lock().unwrap().stops, 0);
}

#[test]
fn the_time_left_counts_the_camera() {
    let free = 100 << 30;
    for (settings, camera) in [
        (AppSettings::default(), 0),
        (with_camera(CAMERA), CAMERA_MBPS),
    ] {
        let mbps = settings.replay_bitrate_mbps + camera;
        let mut rig = rig_set(settings);
        go(&mut rig, AppMode::Creator);
        rig.advance(A_TICK);
        assert_eq!(
            rig.core.model().take.minutes_left,
            Some(minutes_left(free, mbps))
        );
    }
}

#[test]
fn hiding_the_view_keeps_the_camera_in_the_take() {
    let mut rig = rig_in_a_take();
    rig.core.apply(Action::ToggleCameraView);
    rig.advance(A_TICK);
    assert!(!rig.core.model().camera.show);
    assert_eq!(open(&rig, CAMERA), 1);
    assert_eq!(times_opened(&rig, CAMERA), 1);
    assert!(matches!(at_start(&rig)[..], [Some(_)]));
    assert_eq!(rig.replay.lock().unwrap().stops, 0);
}

#[test]
fn the_delay_chosen_reaches_the_take() {
    let mut rig = rig_set(AppSettings {
        camera_delay_ms: 40,
        ..with_camera(CAMERA)
    });
    go(&mut rig, AppMode::Creator);
    ask_for_a_take(&mut rig);
    assert_eq!(
        rig.replay.lock().unwrap().camera_delay,
        40,
        "from the start"
    );
    rig.core.apply(Action::CameraDelay(1));
    assert_eq!(
        rig.replay.lock().unwrap().camera_delay,
        50,
        "and while it runs"
    );
}

#[test]
fn the_sound_of_the_camera_is_never_opened() {
    let mut rig = rig_in_a_take();
    rig.advance(Duration::from_secs(3));
    let sources = rig.sources.lock().unwrap();
    assert!(sources
        .playbacks
        .iter()
        .all(|p| p.lock().unwrap().device_id == "audio:ugreen"));
    assert!(sources.loopbacks.is_empty());
}
