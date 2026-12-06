//! The camera in a take recorded for real, with the GPU's encoder.

use super::take_tests::{manifest, tracks};
use super::tests::{recorder_with_slot, video_samples, wait_for_outcome};
use super::*;
use crate::scratch::Scratch;
use crate::testsrc::TestSource;
use luminifex_domain::camera::CameraFeed;
use luminifex_domain::take::{TrackKind, CAMERA_VIDEO, GAME_VIDEO};

/// A recorder with the game running, told to take a camera from a second slot.
struct Setup {
    recorder: ReplayRecorder,
    camera: Arc<FrameSlot>,
    folder: PathBuf,
    _game: TestSource,
    dir: Scratch,
}

fn setup(name: &str) -> Option<Setup> {
    let (recorder, _, game) = recorder_with_slot()?;
    let camera = Arc::new(FrameSlot::new());
    recorder.set_camera(Some(CameraFeed {
        slot: Arc::clone(&camera),
        fps: 30,
        bitrate_mbps: 4,
    }));
    let dir = Scratch::new(name);
    Some(Setup {
        recorder,
        camera,
        folder: dir.path().join("take"),
        _game: game,
        dir,
    })
}

impl Setup {
    fn camera_source(&self) -> TestSource {
        TestSource::start(Arc::clone(&self.camera), 640, 360, 30)
    }

    fn start(&self) {
        self.recorder
            .start_take(self.folder.clone())
            .expect("starts");
    }

    fn stop(&self) {
        self.recorder.stop_recording();
        wait_for_outcome(&self.recorder).result.expect("saved");
    }

    /// Where the camera's video begins in the take, and how long the game's
    /// and the camera's files last, in milliseconds.
    fn timing(&self) -> (u64, f64, f64) {
        let manifest = manifest(&self.folder);
        let start = tracks(&manifest, TrackKind::CameraVideo)[0].start_ms;
        let lasts = |file: &str| video_samples(&self.folder.join(file)).expect(file).1 * 1000.0;
        (start, lasts(GAME_VIDEO), lasts(CAMERA_VIDEO))
    }
}

#[test]
fn the_camera_starts_with_the_game_and_lasts_the_same() {
    let Some(take) = setup("camera-together") else {
        return;
    };
    let _camera = take.camera_source();
    thread::sleep(Duration::from_millis(500));
    take.start();
    thread::sleep(Duration::from_secs(5));
    take.stop();
    let (start, game, camera) = take.timing();
    assert_eq!(start, 0);
    assert!(
        (game - camera).abs() <= 40.0,
        "game {game}, camera {camera}"
    );
}

#[test]
fn a_camera_that_appears_later_says_when() {
    let Some(take) = setup("camera-late") else {
        return;
    };
    take.start();
    // The take begins at a keyframe of the game, up to two seconds later.
    thread::sleep(Duration::from_secs(4));
    let _camera = take.camera_source();
    thread::sleep(Duration::from_secs(3));
    take.stop();
    let (start, game, camera) = take.timing();
    assert!(start >= 1_500, "{start}");
    let camera_ends = start as f64 + camera;
    assert!(
        (game - camera_ends).abs() <= 100.0,
        "game {game}, camera {camera_ends}"
    );
}

#[test]
fn a_camera_that_drops_and_returns_keeps_the_time() {
    let Some(take) = setup("camera-drop") else {
        return;
    };
    let source = take.camera_source();
    thread::sleep(Duration::from_millis(500));
    take.start();
    thread::sleep(Duration::from_secs(3));
    drop(source);
    thread::sleep(Duration::from_secs(2));
    let _back = take.camera_source();
    thread::sleep(Duration::from_secs(3));
    take.stop();
    let (_, game, camera) = take.timing();
    assert!(
        (game - camera).abs() <= 100.0,
        "game {game}, camera {camera}"
    );
}

#[test]
fn a_take_cancelled_before_it_starts_leaves_no_camera() {
    let Some(take) = setup("camera-cancel") else {
        return;
    };
    let _camera = take.camera_source();
    take.start();
    take.recorder.stop_recording();
    wait_for_outcome(&take.recorder);
    assert!(!take.folder.join(CAMERA_VIDEO).exists());
}

#[test]
fn closing_the_recorder_closes_the_camera_too() {
    let Some(take) = setup("camera-closed") else {
        return;
    };
    let _camera = take.camera_source();
    take.start();
    thread::sleep(Duration::from_secs(3));
    let Setup {
        recorder,
        folder,
        dir: _dir,
        ..
    } = take;
    drop(recorder);
    let manifest = manifest(&folder);
    assert!(manifest.closed);
    assert_eq!(tracks(&manifest, TrackKind::CameraVideo).len(), 1);
    assert!(video_samples(&folder.join(CAMERA_VIDEO)).is_some_and(|(n, _)| n > 30));
}

/// How long the camera's footage held is, in seconds.
fn kept(recorder: &ReplayRecorder) -> f64 {
    recorder.shared.camera.footage().ring.duration_seconds()
}

#[test]
fn the_camera_is_kept_without_a_take() {
    let Some(take) = setup("camera-kept") else {
        return;
    };
    let game_only = take.recorder.buffered_bytes();
    let _camera = take.camera_source();
    thread::sleep(Duration::from_secs(3));
    assert!(kept(&take.recorder) > 2.0, "{}", kept(&take.recorder));
    assert!(take.recorder.buffered_bytes() > game_only);
    assert!(!take.recorder.camera_failed());
}

#[test]
fn two_takes_in_a_row_have_their_camera() {
    let Some(mut take) = setup("camera-twice") else {
        return;
    };
    let _camera = take.camera_source();
    thread::sleep(Duration::from_millis(500));
    for name in ["first", "second"] {
        take.folder = take.dir.path().join(name);
        take.start();
        thread::sleep(Duration::from_secs(3));
        take.stop();
        let (start, game, camera) = take.timing();
        assert_eq!(start, 0, "{name}");
        assert!(
            (game - camera).abs() <= 40.0,
            "{name}: game {game}, camera {camera}"
        );
        // The result arrives just before the recorder is free again.
        thread::sleep(Duration::from_millis(200));
    }
}

#[test]
fn changing_the_camera_forgets_the_last_one() {
    let Some(take) = setup("camera-changed") else {
        return;
    };
    let _camera = take.camera_source();
    thread::sleep(Duration::from_secs(2));
    assert!(kept(&take.recorder) > 1.0);
    take.recorder.set_camera(Some(CameraFeed {
        slot: Arc::new(FrameSlot::new()),
        fps: 30,
        bitrate_mbps: 4,
    }));
    assert_eq!(kept(&take.recorder), 0.0);
    take.recorder.set_camera(None);
    assert_eq!(kept(&take.recorder), 0.0);
}

#[test]
fn the_camera_cannot_be_changed_while_recording() {
    let Some(take) = setup("camera-held") else {
        return;
    };
    let _camera = take.camera_source();
    thread::sleep(Duration::from_millis(500));
    take.start();
    thread::sleep(Duration::from_secs(1));
    take.recorder.set_camera(None);
    thread::sleep(Duration::from_secs(3));
    take.stop();
    let (_, game, camera) = take.timing();
    assert!(
        (game - camera).abs() <= 40.0,
        "game {game}, camera {camera}"
    );
}
