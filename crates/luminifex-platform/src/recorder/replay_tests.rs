//! The buffer across a signal that goes away: kept when the picture comes back
//! the same, started over when it is another.

use super::take_tests::{manifest, tracks, wav_ms, Sounds};
use super::tests::video_samples;
use super::*;
use crate::scratch::Scratch;
use crate::test_support::hardware_or_skip;
use crate::testsrc::TestSource;
use luminifex_domain::camera::CameraFeed;
use luminifex_domain::take::{
    TakeManifest, TrackKind, CAMERA_VIDEO, GAME_AUDIO, GAME_VIDEO, MIC_AUDIO,
};

/// A buffer of 20 s over a slot that a test source can come and go from.
fn buffer() -> Option<(ReplayRecorder, Arc<FrameSlot>, TestSource)> {
    if !hardware_or_skip("a hardware H.264 encoder") {
        return None;
    }
    let slot = Arc::new(FrameSlot::new());
    let source = TestSource::start(Arc::clone(&slot), 640, 360, 30);
    let recorder = ReplayRecorder::start(
        Arc::clone(&slot),
        ReplaySettings {
            keep_seconds: 20.0,
            bitrate_mbps: 4,
            fps: 30,
        },
    );
    thread::sleep(Duration::from_secs(3));
    if let RecorderStatus::Unsupported(why) = recorder.status() {
        luminifex_domain::log_warn!("skipped: {why}");
        return None;
    }
    Some((recorder, slot, source))
}

#[test]
fn a_signal_that_comes_back_the_same_keeps_the_buffer() {
    let Some((recorder, slot, source)) = buffer() else {
        return;
    };
    drop(source);
    thread::sleep(Duration::from_secs(3));
    let _back = TestSource::start(slot, 640, 360, 30);
    thread::sleep(Duration::from_secs(2));
    assert!(!recorder.take_restarted());
    let held = recorder.buffered_seconds();
    assert!(held > 7.0, "{held}");
}

#[test]
fn a_new_format_empties_the_buffer_and_says_so() {
    let Some((recorder, slot, source)) = buffer() else {
        return;
    };
    assert!(!recorder.take_restarted(), "starting is not starting over");
    drop(source);
    let _other = TestSource::start(slot, 320, 240, 30);
    thread::sleep(Duration::from_secs(2));
    assert!(recorder.take_restarted());
    assert!(!recorder.take_restarted(), "said once");
    let held = recorder.buffered_seconds();
    assert!(held < 3.0, "{held}");
}

#[test]
fn a_clip_across_a_gap_lasts_what_the_clock_says() {
    let Some((recorder, slot, source)) = buffer() else {
        return;
    };
    drop(source);
    thread::sleep(Duration::from_secs(3));
    let _back = TestSource::start(slot, 640, 360, 30);
    thread::sleep(Duration::from_secs(2));
    let dir = Scratch::new("clip-gap");
    let path = dir.path().join("gap.mp4");
    let saved = recorder
        .save(7.0, path.clone())
        .wait(Duration::from_secs(20))
        .expect("finished")
        .expect("saved");
    assert!(saved.seconds >= 7.0, "{saved:?}");
    let (_, played) = video_samples(&path).expect("the video opens");
    assert!(
        (played - saved.seconds).abs() <= 0.1,
        "{played} {}",
        saved.seconds
    );
}

/// A take of a clean source asked for after `held` seconds of it, stopped two
/// seconds later: its folder, its manifest and the time it was asked.
fn take_after(held: u64, from_replay: bool, name: &str) -> Option<(Scratch, TakeManifest, String)> {
    let (recorder, slot, _source) = buffer()?;
    recorder.set_feed(FrameFeed::Clean(slot));
    let camera = Arc::new(FrameSlot::new());
    let _pictures = TestSource::start(Arc::clone(&camera), 320, 240, 30);
    recorder.set_camera(Some(CameraFeed {
        slot: camera,
        fps: 30,
        bitrate_mbps: 2,
    }));
    let _sounds = Sounds::start(&recorder);
    thread::sleep(Duration::from_secs(held));
    let dir = Scratch::new(name);
    let folder = dir.path().join("take");
    recorder.set_take_from_replay(from_replay);
    let asked = clips::now_stamp();
    recorder.start_take(folder.clone()).expect("started");
    thread::sleep(Duration::from_secs(2));
    recorder.stop_recording();
    let deadline = Instant::now() + Duration::from_secs(20);
    while recorder.take_recording_result().is_none() {
        assert!(Instant::now() < deadline, "the take did not end");
        thread::sleep(Duration::from_millis(20));
    }
    let manifest = manifest(&folder);
    Some((dir, manifest, asked))
}

#[test]
fn a_take_from_the_replay_starts_with_what_it_had() {
    let Some((dir, manifest, _)) = take_after(5, true, "take-from-replay") else {
        return;
    };
    assert!(manifest.duration_ms > 6_500, "{}", manifest.duration_ms);
    let folder = dir.path().join("take");
    let (_, played) = video_samples(&folder.join(GAME_VIDEO)).expect("the video opens");
    let video = tracks(&manifest, TrackKind::GameVideo)[0].duration_ms;
    assert!((played * 1000.0 - video as f64).abs() <= 100.0, "{played}");
    let (_, camera) = video_samples(&folder.join(CAMERA_VIDEO)).expect("the camera opens");
    assert!(camera > 5.0, "the camera too: {camera}");
}

#[test]
fn its_sounds_start_at_the_same_instant() {
    let Some((dir, manifest, _)) = take_after(5, true, "take-replay-sounds") else {
        return;
    };
    let folder = dir.path().join("take");
    for file in [GAME_AUDIO, MIC_AUDIO] {
        let sound = wav_ms(&folder, file);
        assert!(
            sound.abs_diff(manifest.duration_ms) <= 100,
            "{file}: {sound} of {}",
            manifest.duration_ms
        );
    }
    assert!(manifest
        .tracks
        .iter()
        .all(|t| t.kind != TrackKind::GameAudio || t.start_ms == 0));
}

#[test]
fn with_the_option_off_a_take_starts_now() {
    let Some((_dir, manifest, _)) = take_after(5, false, "take-from-now") else {
        return;
    };
    assert!(manifest.duration_ms < 4_000, "{}", manifest.duration_ms);
}

#[test]
fn the_folder_and_started_say_the_real_start() {
    let Some((_dir, manifest, asked)) = take_after(5, true, "take-replay-started") else {
        return;
    };
    assert!(manifest.started < asked, "{} {asked}", manifest.started);
}
