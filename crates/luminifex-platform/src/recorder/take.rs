//! The take being recorded: its sounds, the videos it has had and the manifest
//! that says so, kept up to date on disk while it runs.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::take_camera::CameraLink;
use crate::encode::EncodeSettings;
use crate::take_audio::{TakeAudio, TakeAudioEnd};
use luminifex_domain::audio_sync::{CHANNELS, SAMPLE_RATE};
use luminifex_domain::pcm::PcmRing;
use luminifex_domain::recording::SavedClip;
use luminifex_domain::take::{
    TakeManifest, TakeTrack, TrackKind, FORMAT, GAME_AUDIO, GAME_VIDEO, MANIFEST, MIC_AUDIO,
    VERSION,
};

/// How often the files are brought up to date while the take runs.
const SYNC_EVERY: Duration = Duration::from_secs(5);
/// 100 ns units per second and per millisecond.
const SECOND: i64 = 10_000_000;
const MILLISECOND: i64 = SECOND / 1000;

pub(super) fn millis(ticks: i64) -> u64 {
    (ticks.max(0) / MILLISECOND) as u64
}

/// When a take ends: with its video, unless the picture has been gone for a
/// second or more; then with the sound, which went on.
fn take_end(now: i64, video_end: i64, audio_end: Option<i64>) -> i64 {
    if now - video_end < SECOND {
        video_end
    } else {
        audio_end.map_or(video_end, |audio| audio.max(video_end))
    }
}

pub(super) fn video_track(file: &Path, start_ms: u64, settings: &EncodeSettings) -> TakeTrack {
    TakeTrack {
        kind: TrackKind::GameVideo,
        file: file
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned()),
        start_ms,
        duration_ms: 0,
        offset_ms: 0,
        width: Some(settings.width),
        height: Some(settings.height),
        fps: Some(settings.fps),
        bitrate_mbps: Some(settings.bitrate_bps / 1_000_000),
        sample_rate: None,
        channels: None,
        made_with: None,
    }
}

pub(super) fn sound_track(kind: TrackKind, file: &str, duration_ms: u64) -> TakeTrack {
    TakeTrack {
        kind,
        file: file.into(),
        start_ms: 0,
        duration_ms,
        offset_ms: 0,
        width: None,
        height: None,
        fps: None,
        bitrate_mbps: None,
        sample_rate: Some(SAMPLE_RATE),
        channels: Some(CHANNELS as u16),
        made_with: None,
    }
}

/// The manifest with the videos of `videos` and the sounds there are.
pub(super) fn compose(
    videos: &TakeManifest,
    closed: bool,
    duration_ms: u64,
    sounds: TakeAudioEnd,
    (camera, delay_ms): (Vec<TakeTrack>, i32),
) -> TakeManifest {
    let mut manifest = videos.clone();
    manifest.closed = closed;
    manifest.duration_ms = duration_ms;
    // A camera that arrives late is brought forward by the editor.
    manifest
        .tracks
        .extend(camera.into_iter().map(|track| TakeTrack {
            offset_ms: -i64::from(delay_ms),
            ..track
        }));
    for (kind, file, ms) in [
        (TrackKind::GameAudio, GAME_AUDIO, sounds.game_ms),
        (TrackKind::MicAudio, MIC_AUDIO, sounds.mic_ms),
    ] {
        if let Some(ms) = ms {
            manifest.tracks.push(sound_track(kind, file, ms));
        }
    }
    manifest
}

/// Replaces the manifest in one step, so there is never half of one.
pub(crate) fn write_manifest(folder: &Path, manifest: &TakeManifest) -> Result<(), String> {
    let new = folder.join(format!("{MANIFEST}.tmp"));
    std::fs::write(&new, manifest.to_json()?)
        .and_then(|()| std::fs::rename(&new, folder.join(MANIFEST)))
        .map_err(|e| format!("could not write the take's manifest: {e}"))
}

/// A manifest with no files yet, of footage that began at `started`.
pub(super) fn empty_manifest(started: String) -> TakeManifest {
    TakeManifest {
        format: FORMAT.into(),
        version: VERSION,
        app_version: env!("CARGO_PKG_VERSION").into(),
        started,
        closed: false,
        duration_ms: 0,
        tracks: Vec::new(),
    }
}

pub(super) struct ActiveTake {
    folder: PathBuf,
    /// The first instant of the take, on the shared timeline.
    origin: i64,
    audio: TakeAudio,
    /// The camera's thread, when the take has one.
    camera: Option<Arc<CameraLink>>,
    /// The manifest with the videos so far; the sounds are added on writing.
    manifest: TakeManifest,
    /// End of the newest video frame written.
    video_end: i64,
    frames: usize,
    last_sync: Instant,
}

impl ActiveTake {
    /// Opens the take in `folder`; `started` is the local time it begins.
    pub(super) fn begin(folder: &Path, origin: i64, started: String) -> Result<Self, String> {
        std::fs::create_dir_all(folder).map_err(|e| format!("could not create the folder: {e}"))?;
        let take = Self {
            folder: folder.to_owned(),
            origin,
            audio: TakeAudio::begin(folder, origin)?,
            camera: None,
            manifest: empty_manifest(started),
            video_end: origin,
            frames: 0,
            last_sync: Instant::now(),
        };
        take.write_open()?;
        Ok(take)
    }

    /// Gives the take a camera, telling it when the take began.
    pub(super) fn attach_camera(&mut self, camera: Arc<CameraLink>) {
        camera.publish_origin(self.origin);
        self.camera = Some(camera);
    }

    /// The camera's videos so far and how late it arrives.
    fn camera_tracks(&self) -> (Vec<TakeTrack>, i32) {
        self.camera
            .as_ref()
            .map_or_else(Default::default, |c| (c.tracks(), c.delay_ms()))
    }

    /// Adds a video file that begins at `start`.
    pub(super) fn add_video(
        &mut self,
        file: &Path,
        start: i64,
        settings: &EncodeSettings,
    ) -> Result<(), String> {
        let start_ms = millis(start - self.origin);
        self.manifest
            .tracks
            .push(video_track(file, start_ms, settings));
        self.write_open()
    }

    /// A frame went into the newest video, which now ends at `end`.
    pub(super) fn video_wrote(&mut self, end: i64) {
        self.video_end = end;
        self.frames += 1;
        let ms = millis(end - self.origin);
        if let Some(video) = self.manifest.tracks.last_mut() {
            video.duration_ms = ms.saturating_sub(video.start_ms);
        }
    }

    /// Footage from the start of the take to its newest video frame.
    pub(super) fn video_seconds(&self) -> f64 {
        (self.video_end - self.origin) as f64 / SECOND as f64
    }

    pub(super) fn folder(&self) -> &Path {
        &self.folder
    }

    /// The file that stands for the take when it is shown.
    pub(super) fn video_file(&self) -> PathBuf {
        self.folder.join(GAME_VIDEO)
    }

    /// Whether a sound file cannot take more.
    pub(super) fn is_full(&self) -> bool {
        self.audio.is_full()
    }

    /// Writes the sound that has arrived and, now and then, makes what is on
    /// disk readable.
    pub(super) fn pump(&mut self, game: &PcmRing, mic: &PcmRing) -> Result<(), String> {
        self.audio.pump(game, mic)?;
        if self.last_sync.elapsed() >= SYNC_EVERY {
            self.last_sync = Instant::now();
            self.audio.sync()?;
            self.write_open()?;
        }
        Ok(())
    }

    fn write_open(&self) -> Result<(), String> {
        let sounds = self.audio.written();
        let duration = [sounds.game_ms, sounds.mic_ms]
            .into_iter()
            .flatten()
            .fold(millis(self.video_end - self.origin), u64::max);
        let camera = self.camera_tracks();
        let manifest = compose(&self.manifest, false, duration, sounds, camera);
        write_manifest(&self.folder, &manifest)
    }

    /// Closes the sounds and the manifest; `now` is on the shared timeline.
    pub(super) fn finish(
        self,
        now: i64,
        game: &PcmRing,
        mic: &PcmRing,
    ) -> Result<SavedClip, String> {
        let audio_end = [game.end_ts(), mic.end_ts()].into_iter().flatten().max();
        let end = take_end(now, self.video_end, audio_end);
        let camera = self.camera_tracks();
        let sounds = self.audio.finish(end, game, mic)?;
        let duration = millis(end - self.origin);
        let manifest = compose(&self.manifest, true, duration, sounds, camera);
        write_manifest(&self.folder, &manifest)?;
        let bytes = manifest
            .tracks
            .iter()
            .filter_map(|t| std::fs::metadata(self.folder.join(&t.file)).ok())
            .map(|m| m.len())
            .sum();
        Ok(SavedClip {
            path: self.folder.join(GAME_VIDEO),
            frames: self.frames,
            seconds: duration as f64 / 1000.0,
            bytes,
            mic: manifest
                .tracks
                .iter()
                .any(|t| t.kind == TrackKind::MicAudio),
            ..SavedClip::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;
    use luminifex_domain::take::CAMERA_VIDEO;

    fn read(folder: &Path) -> TakeManifest {
        let text = std::fs::read_to_string(folder.join(MANIFEST)).unwrap();
        TakeManifest::from_json(&text).unwrap()
    }

    #[test]
    fn the_camera_goes_after_the_games_videos_with_its_delay_turned_around() {
        let settings = EncodeSettings {
            width: 640,
            height: 360,
            fps: 30,
            bitrate_bps: 4_000_000,
        };
        let videos = TakeManifest {
            format: FORMAT.into(),
            version: VERSION,
            app_version: "0.1.0".into(),
            started: "2026-12-05T14:30:12".into(),
            closed: false,
            duration_ms: 0,
            tracks: vec![video_track(Path::new(GAME_VIDEO), 0, &settings)],
        };
        let camera = TakeTrack {
            kind: TrackKind::CameraVideo,
            ..video_track(Path::new(CAMERA_VIDEO), 40, &settings)
        };
        let sounds = TakeAudioEnd {
            game_ms: Some(2000),
            mic_ms: None,
        };
        let manifest = compose(&videos, true, 2000, sounds, (vec![camera], 120));
        let tracks: Vec<(TrackKind, u64, i64)> = manifest
            .tracks
            .iter()
            .map(|t| (t.kind, t.start_ms, t.offset_ms))
            .collect();
        assert_eq!(
            tracks,
            [
                (TrackKind::GameVideo, 0, 0),
                (TrackKind::CameraVideo, 40, -120),
                (TrackKind::GameAudio, 0, 0)
            ]
        );
    }

    #[test]
    fn the_manifest_says_it_is_open_until_the_take_ends() {
        let dir = Scratch::new("take-manifest");
        let folder = dir.path().join("a take");
        let settings = EncodeSettings {
            width: 640,
            height: 360,
            fps: 30,
            bitrate_bps: 4_000_000,
        };
        let mut take = ActiveTake::begin(&folder, SECOND, "2026-12-05T14:30:12".into()).unwrap();
        let video = take.video_file();
        take.add_video(&video, SECOND, &settings).unwrap();
        let open = read(&folder);
        assert!(!open.closed);
        assert_eq!(open.tracks.len(), 1, "no sound has been heard yet");
        take.video_wrote(3 * SECOND);

        let mut game = PcmRing::new(60.0);
        game.push(SECOND, &vec![0.5; 96_000 * CHANNELS]);
        let silence = PcmRing::new(60.0);
        take.pump(&game, &silence).unwrap();
        let saved = take.finish(3 * SECOND, &game, &silence).unwrap();
        let closed = read(&folder);
        assert!(closed.closed);
        assert_eq!(closed.duration_ms, 2000);
        let tracks: Vec<(TrackKind, u64)> = closed
            .tracks
            .iter()
            .map(|t| (t.kind, t.duration_ms))
            .collect();
        assert_eq!(
            tracks,
            [(TrackKind::GameVideo, 2000), (TrackKind::GameAudio, 2000)]
        );
        assert_eq!(saved.path, folder.join(GAME_VIDEO));
        assert!(!folder.join(format!("{MANIFEST}.tmp")).exists());
        assert!(!folder.join(MIC_AUDIO).exists());
    }

    #[test]
    fn a_take_ends_with_its_video_unless_the_picture_has_been_gone_a_second() {
        let video = 10 * SECOND;
        let sound = Some(14 * SECOND);
        assert_eq!(take_end(video + SECOND - 1, video, sound), video);
        assert_eq!(take_end(video + SECOND, video, sound), 14 * SECOND);
        // Sound that stopped before the picture did does not cut the video.
        assert_eq!(take_end(video + 5 * SECOND, video, Some(SECOND)), video);
        assert_eq!(take_end(video + 5 * SECOND, video, None), video);
    }
}
