//! Clips saved by parts: the files and the folder without the GPU, and whole
//! clips recorded for real.

use super::clip_take::{write_parts, ClipParts};
use super::take_tests::{manifest, tracks, wav_ms, Sounds};
use super::tests::{recorder_with_slot, video_samples};
use super::*;
use crate::scratch::Scratch;
use dockview_domain::audio_sync::CHANNELS;
use dockview_domain::take::{TrackKind, GAME_AUDIO, GAME_VIDEO, MANIFEST, MIC_AUDIO};

/// One second of footage with the game's sound and no microphone.
fn parts() -> ClipParts {
    ClipParts {
        frames: vec![EncodedFrame {
            data: vec![0u8; 100],
            timestamp: 0,
            duration: 10_000_000,
            keyframe: true,
        }],
        game: Some(vec![7i16; 48_000 * CHANNELS]),
        mic: None,
        header: None,
        stream: Some(EncodeSettings {
            width: 640,
            height: 360,
            fps: 30,
            bitrate_bps: 4_000_000,
        }),
        started: "2026-12-05T14:30:12".into(),
    }
}

/// A video file that only says it was written.
fn fake_video(
    _: &[EncodedFrame],
    _: Option<&[u8]>,
    _: EncodeSettings,
    path: &Path,
) -> Result<(), String> {
    std::fs::write(path, b"video").map_err(|e| e.to_string())
}

fn no_video(
    _: &[EncodedFrame],
    _: Option<&[u8]>,
    _: EncodeSettings,
    _: &Path,
) -> Result<(), String> {
    Err("no video".into())
}

#[test]
fn a_sound_that_was_not_heard_has_no_file() {
    let dir = Scratch::new("clip-parts-sound");
    let folder = dir.path().join("clip");
    let saved = write_parts(&parts(), &folder, fake_video).expect("saved");
    assert!(folder.join(GAME_AUDIO).exists());
    assert!(!folder.join(MIC_AUDIO).exists());
    let manifest = manifest(&folder);
    assert!(manifest.closed);
    assert_eq!(manifest.duration_ms, 1000);
    assert_eq!(manifest.tracks.len(), 2);
    assert!(tracks(&manifest, TrackKind::MicAudio).is_empty());
    assert_eq!(wav_ms(&folder, GAME_AUDIO), 1000);
    assert_eq!(saved.path, folder.join(GAME_VIDEO));
    let on_disk: u64 = [GAME_VIDEO, GAME_AUDIO, MANIFEST]
        .iter()
        .map(|file| std::fs::metadata(folder.join(file)).unwrap().len())
        .sum();
    assert_eq!(saved.bytes, on_disk);
}

#[test]
fn a_clip_that_fails_leaves_no_folder_of_its_own() {
    let dir = Scratch::new("clip-parts-fail");
    let folder = dir.path().join("clip");
    let error = write_parts(&parts(), &folder, no_video).unwrap_err();
    assert_eq!(error, "no video");
    assert!(!folder.exists());
    let empty = ClipParts {
        frames: Vec::new(),
        ..parts()
    };
    let error = write_parts(&empty, &folder, fake_video).unwrap_err();
    assert_eq!(error, "nothing has been recorded yet");
    assert!(!folder.exists());
}

#[test]
fn a_folder_that_was_there_is_never_removed() {
    let dir = Scratch::new("clip-parts-there");
    let other = dir.path().join("something");
    std::fs::write(&other, b"x").unwrap();
    assert!(write_parts(&parts(), dir.path(), no_video).is_err());
    assert!(other.exists());
}

/// A recorder reading the clean source of a test source.
fn clean_recorder() -> Option<(
    ReplayRecorder,
    Arc<dockview_domain::frame::FrameSlot>,
    crate::testsrc::TestSource,
)> {
    let (recorder, slot, source) = recorder_with_slot()?;
    recorder.set_feed(FrameFeed::Clean(Arc::clone(&slot)));
    Some((recorder, slot, source))
}

fn saved_by_parts(recorder: &ReplayRecorder, seconds: f64, folder: &Path) -> SavedClip {
    recorder
        .save_take(seconds, folder.to_owned())
        .wait(Duration::from_secs(10))
        .expect("finished")
        .expect("saved")
}

#[test]
fn a_clip_by_parts_has_its_video_its_sounds_and_its_manifest() {
    let Some((recorder, _slot, _source)) = clean_recorder() else {
        return;
    };
    let dir = Scratch::new("clip-parts-whole");
    let folder = dir.path().join("clip");
    let _sounds = Sounds::start(&recorder);
    thread::sleep(Duration::from_secs(4));
    saved_by_parts(&recorder, 3.0, &folder);

    let manifest = manifest(&folder);
    assert!(manifest.closed);
    assert_eq!(manifest.tracks.len(), 3);
    assert!(manifest.tracks.iter().all(|t| t.start_ms == 0));
    let video = tracks(&manifest, TrackKind::GameVideo)[0].duration_ms;
    let (_, played) = video_samples(&folder.join(GAME_VIDEO)).expect("the video opens");
    assert!(
        (played * 1000.0 - video as f64).abs() <= 40.0,
        "{played} s vs {video} ms"
    );
    for (kind, file) in [
        (TrackKind::GameAudio, GAME_AUDIO),
        (TrackKind::MicAudio, MIC_AUDIO),
    ] {
        let sound = tracks(&manifest, kind)[0].duration_ms;
        assert!(
            wav_ms(&folder, file).abs_diff(sound) <= 40,
            "{file}: {sound}"
        );
    }
}

#[test]
fn a_clip_by_parts_has_nothing_from_before_the_clean_source() {
    let Some((recorder, slot, _source)) = recorder_with_slot() else {
        return;
    };
    let dir = Scratch::new("clip-parts-clean");
    thread::sleep(Duration::from_secs(4));
    recorder.set_feed(FrameFeed::Clean(slot));
    thread::sleep(Duration::from_secs(3));
    let saved = saved_by_parts(&recorder, 10.0, &dir.path().join("clip"));
    assert!(saved.seconds > 1.0, "{}", saved.seconds);
    assert!(saved.seconds <= 3.04, "{}", saved.seconds);
}

#[test]
fn a_clip_by_parts_can_be_saved_during_a_take() {
    let Some((recorder, _slot, _source)) = clean_recorder() else {
        return;
    };
    let dir = Scratch::new("clip-parts-during");
    let (take, clip) = (dir.path().join("take"), dir.path().join("clip"));
    let _sounds = Sounds::start(&recorder);
    recorder.start_take(take.clone()).expect("starts");
    thread::sleep(Duration::from_secs(4));
    saved_by_parts(&recorder, 2.0, &clip);
    recorder.stop_recording();
    super::tests::wait_for_outcome(&recorder)
        .result
        .expect("the take was saved");
    assert!(manifest(&take).closed);
    assert!(manifest(&clip).closed);
}
