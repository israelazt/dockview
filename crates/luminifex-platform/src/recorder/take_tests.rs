//! Takes recorded for real, with the GPU's encoder and files on disk.

use std::sync::atomic::AtomicBool;

use super::tests::{feed_sine, recorder_with_slot, video_samples, wait_for_outcome};
use super::*;
use crate::scratch::Scratch;
use crate::testsrc::TestSource;
use luminifex_domain::take::{
    TakeManifest, TakeTrack, TrackKind, GAME_AUDIO, GAME_VIDEO, MANIFEST, MIC_AUDIO,
};

/// Sound on both queues for as long as it is alive.
pub(super) struct Sounds {
    stop: Arc<AtomicBool>,
    threads: Vec<thread::JoinHandle<()>>,
}

impl Sounds {
    pub(super) fn start(recorder: &ReplayRecorder) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let threads = vec![
            feed_sine(recorder.audio_tap(), 0.5, 440.0, Arc::clone(&stop)),
            feed_sine(recorder.mic_tap(), 0.25, 880.0, Arc::clone(&stop)),
        ];
        thread::sleep(Duration::from_secs(1));
        Self { stop, threads }
    }
}

impl Drop for Sounds {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

pub(super) fn manifest(folder: &Path) -> TakeManifest {
    let text = std::fs::read_to_string(folder.join(MANIFEST)).expect("a manifest");
    TakeManifest::from_json(&text).expect("it reads")
}

pub(super) fn tracks(manifest: &TakeManifest, kind: TrackKind) -> Vec<&TakeTrack> {
    manifest.tracks.iter().filter(|t| t.kind == kind).collect()
}

/// How long a WAV of the take lasts, from its size.
pub(super) fn wav_ms(folder: &Path, file: &str) -> u64 {
    (std::fs::metadata(folder.join(file)).expect(file).len() - 44) / 192
}

#[test]
fn a_take_has_its_video_both_sounds_and_its_manifest() {
    let Some((recorder, _slot, _source)) = recorder_with_slot() else {
        return;
    };
    let dir = Scratch::new("take-whole");
    let folder = dir.path().join("take");
    let _sounds = Sounds::start(&recorder);
    recorder.start_take(folder.clone()).expect("starts");
    thread::sleep(Duration::from_secs(5));
    recorder.stop_recording();
    let saved = wait_for_outcome(&recorder).result.expect("saved");

    assert_eq!(saved.path, folder.join(GAME_VIDEO));
    let manifest = manifest(&folder);
    assert!(manifest.closed);
    assert_eq!(manifest.tracks.len(), 3);
    let video = tracks(&manifest, TrackKind::GameVideo)[0].duration_ms;
    assert!(video > 2_000, "{video}");
    for (kind, file) in [
        (TrackKind::GameAudio, GAME_AUDIO),
        (TrackKind::MicAudio, MIC_AUDIO),
    ] {
        let sound = tracks(&manifest, kind)[0].duration_ms;
        assert!(sound.abs_diff(video) <= 34, "{file}: {sound} vs {video}");
        assert!(wav_ms(&folder, file).abs_diff(video) <= 34, "{file}");
    }
    let (samples, end) = video_samples(&saved.path).expect("the video reads");
    assert!(samples > 60, "{samples}");
    assert!((end * 1000.0 - video as f64).abs() < 100.0, "{end}");
}

#[test]
fn a_take_whose_signal_drops_keeps_the_sound_and_the_time() {
    let Some((recorder, _slot, source)) = recorder_with_slot() else {
        return;
    };
    let dir = Scratch::new("take-drop");
    let folder = dir.path().join("take");
    let _sounds = Sounds::start(&recorder);
    recorder.start_take(folder.clone()).expect("starts");
    thread::sleep(Duration::from_secs(3));
    drop(source);
    thread::sleep(Duration::from_secs(3));
    assert_eq!(recorder.recording().state, RecordingState::Recording);
    recorder.stop_recording();
    wait_for_outcome(&recorder).result.expect("saved");

    let manifest = manifest(&folder);
    let video = tracks(&manifest, TrackKind::GameVideo)[0].duration_ms;
    assert!(
        manifest.duration_ms > video + 2_000,
        "{} vs {video}",
        manifest.duration_ms
    );
    let sound = tracks(&manifest, TrackKind::GameAudio)[0].duration_ms;
    assert_eq!(sound, manifest.duration_ms);
}

#[test]
fn a_take_that_changes_resolution_has_two_videos_and_one_sound() {
    let Some((recorder, slot, source)) = recorder_with_slot() else {
        return;
    };
    let dir = Scratch::new("take-resize");
    let folder = dir.path().join("take");
    let _sounds = Sounds::start(&recorder);
    recorder.start_take(folder.clone()).expect("starts");
    thread::sleep(Duration::from_secs(4));
    drop(source);
    let _bigger = TestSource::start(slot, 800, 448, 30);
    thread::sleep(Duration::from_secs(4));
    recorder.stop_recording();
    let first = wait_for_outcome(&recorder);
    let second = wait_for_outcome(&recorder);

    assert_eq!(first.reason, EndReason::ResolutionChanged);
    assert!(first.continues && !second.continues);
    assert_eq!(second.result.expect("saved").path, folder.join(GAME_VIDEO));
    let manifest = manifest(&folder);
    let videos = tracks(&manifest, TrackKind::GameVideo);
    assert_eq!(videos.len(), 2);
    assert_eq!(videos[1].file, "juego (part 2).mp4");
    assert!(videos[1].start_ms > 2_000, "{}", videos[1].start_ms);
    assert_eq!((videos[0].width, videos[1].width), (Some(640), Some(800)));
    assert_eq!(tracks(&manifest, TrackKind::GameAudio).len(), 1);
}

#[test]
fn a_take_is_closed_when_the_recorder_is_dropped() {
    let Some((recorder, _slot, _source)) = recorder_with_slot() else {
        return;
    };
    let dir = Scratch::new("take-closed");
    let folder = dir.path().join("take");
    let _sounds = Sounds::start(&recorder);
    recorder.start_take(folder.clone()).expect("starts");
    thread::sleep(Duration::from_secs(3));
    drop(recorder);
    assert!(manifest(&folder).closed);
}
