//! A clip saved by parts: the newest footage of the game, of the camera and of
//! each sound, each in a file of its own inside a folder with a manifest, like
//! a take.
//! It has nothing from before the buffer began to read the clean source (R14).

use luminifex_domain::audio_sync::{CHANNELS, SAMPLE_RATE};
use luminifex_domain::take::{
    TakeManifest, TakeTrack, CAMERA_VIDEO, GAME_AUDIO, GAME_VIDEO, MANIFEST, MIC_AUDIO,
};

use super::camera_feed::CameraParts;
use super::clip::in_background;
use super::ready_clip::{add_ready, write_ready};
use super::take::{compose, empty_manifest, millis, video_track, write_manifest};
use super::take_camera::camera_track;
use super::*;
use crate::take_audio::TakeAudioEnd;
use crate::wav::WavWriter;

/// What a clip by parts is made of: its pictures, shared with the buffer, and
/// a copy of its sounds.
pub(super) struct ClipParts {
    pub(super) frames: Vec<Arc<EncodedFrame>>,
    /// Each sound over the same span as the video, if it was heard in it.
    pub(super) game: Option<Vec<i16>>,
    pub(super) mic: Option<Vec<i16>>,
    /// The camera over the same span, if it had pictures in it.
    pub(super) camera: Option<CameraParts>,
    pub(super) header: Option<Vec<u8>>,
    pub(super) stream: Option<EncodeSettings>,
    /// Local time at which the footage begins.
    pub(super) started: String,
}

/// From the first picture to the end of the last, on the shared timeline.
fn span(frames: &[Arc<EncodedFrame>]) -> Option<(i64, i64)> {
    let (first, last) = (frames.first()?, frames.last()?);
    Some((first.timestamp, last.timestamp + last.duration))
}

/// Writes a video of a clip: its pictures, without sound.
fn write_video(
    frames: &[Arc<EncodedFrame>],
    header: Option<&[u8]>,
    stream: EncodeSettings,
    path: &Path,
) -> Result<(), String> {
    write_clip(frames, &[], header, Some(stream), path).map(drop)
}

/// Writes a sound of a clip, if there is one, and says how long it lasts.
fn write_sound(path: &Path, samples: Option<&[i16]>) -> Result<Option<u64>, String> {
    let Some(samples) = samples else {
        return Ok(None);
    };
    let mut wav = WavWriter::create(path)?;
    wav.write(samples)?;
    let frames = (samples.len() / CHANNELS) as u64;
    wav.finish(frames)?;
    Ok(Some(frames * 1000 / u64::from(SAMPLE_RATE)))
}

/// What writes a video of a clip.
pub(super) trait VideoWriter:
    Fn(&[Arc<EncodedFrame>], Option<&[u8]>, EncodeSettings, &Path) -> Result<(), String>
{
}

impl<W> VideoWriter for W where
    W: Fn(&[Arc<EncodedFrame>], Option<&[u8]>, EncodeSettings, &Path) -> Result<(), String>
{
}

/// Writes the camera's video and returns its track, with its delay. The clip
/// goes on without a camera that cannot be written.
fn write_camera(
    camera: Option<&CameraParts>,
    folder: &Path,
    from: i64,
    video: &impl VideoWriter,
) -> (Vec<TakeTrack>, i32) {
    let Some(camera) = camera else {
        return Default::default();
    };
    let Some((start, end)) = span(&camera.frames) else {
        return Default::default();
    };
    let path = folder.join(CAMERA_VIDEO);
    let header = camera.header.as_deref();
    if let Err(e) = video(&camera.frames, header, camera.settings, &path) {
        camera.controls.fail(&e);
        let _ = std::fs::remove_file(&path);
        return Default::default();
    }
    let mut track = camera_track(&path, millis(start - from), &camera.settings);
    track.duration_ms = millis(end - start);
    (vec![track], camera.delay_ms)
}

/// Writes the clip into `folder`, its videos with `video`. If it fails, the
/// folder is removed, unless it was there before.
pub(super) fn write_parts(
    parts: &ClipParts,
    folder: &Path,
    video: impl VideoWriter,
) -> Result<SavedClip, String> {
    let Some((from, to)) = span(&parts.frames) else {
        return Err("nothing has been recorded yet".into());
    };
    let Some(stream) = parts.stream else {
        return Err("the recorder has not started a stream".into());
    };
    let ours = !folder.exists();
    let (mut camera_in, mut mic_in) = (false, false);
    let written = std::fs::create_dir_all(folder)
        .map_err(|e| format!("could not create the folder: {e}"))
        .and_then(|()| {
            let path = folder.join(GAME_VIDEO);
            video(&parts.frames, parts.header.as_deref(), stream, &path)?;
            let mut manifest = empty_manifest(parts.started.clone());
            let duration = millis(to - from);
            let mut track = video_track(&path, 0, &stream);
            track.duration_ms = duration;
            manifest.tracks.push(track);
            let sounds = TakeAudioEnd {
                game_ms: write_sound(&folder.join(GAME_AUDIO), parts.game.as_deref())?,
                mic_ms: write_sound(&folder.join(MIC_AUDIO), parts.mic.as_deref())?,
            };
            let camera = write_camera(parts.camera.as_ref(), folder, from, &video);
            (camera_in, mic_in) = (!camera.0.is_empty(), sounds.mic_ms.is_some());
            close(folder, &manifest, duration, sounds, camera)
        })
        .map(|bytes| SavedClip {
            path: folder.join(GAME_VIDEO),
            frames: parts.frames.len(),
            seconds: (to - from) as f64 / 1e7,
            bytes,
            camera: camera_in,
            mic: mic_in,
            ..SavedClip::default()
        });
    if written.is_err() && ours {
        let _ = std::fs::remove_dir_all(folder);
    }
    written
}

/// Writes the manifest, the last file of the clip, and says how much all of
/// them take.
fn close(
    folder: &Path,
    videos: &TakeManifest,
    duration_ms: u64,
    sounds: TakeAudioEnd,
    camera: (Vec<TakeTrack>, i32),
) -> Result<u64, String> {
    let manifest = compose(videos, true, duration_ms, sounds, camera);
    write_manifest(folder, &manifest)?;
    Ok(manifest
        .tracks
        .iter()
        .map(|t| t.file.as_str())
        .chain([MANIFEST])
        .filter_map(|file| std::fs::metadata(folder.join(file)).ok())
        .map(|m| m.len())
        .sum())
}

impl ReplayRecorder {
    /// Saves (at least) the last `seconds` by parts into `folder`, on a
    /// background thread. The caller only waits for the pointers to the
    /// pictures: the sounds are copied by that thread.
    pub fn save_take(&self, seconds: f64, folder: PathBuf) -> SaveHandle {
        let asked = Instant::now();
        let pictures = self.clip_pictures(seconds);
        let shared = Arc::clone(&self.shared);
        let ready = shared.ready_clip.load(Ordering::Relaxed);
        in_background(asked, move || {
            let parts = with_sounds(pictures, &shared);
            let saved = write_parts(&parts, &folder, write_video)?;
            Ok(if ready {
                add_ready(parts, &folder, saved, write_ready)
            } else {
                saved
            })
        })
    }

    /// The pictures of a clip as it is asked for, still without its sounds.
    fn clip_pictures(&self, seconds: f64) -> ClipParts {
        let clean_from = self.shared.clean_from.load(Ordering::Relaxed);
        let frames = self
            .with_ring(|r| r.clip_since(seconds, clean_from))
            .unwrap_or_default();
        let span = span(&frames);
        ClipParts {
            camera: span.and_then(|(from, to)| self.shared.camera.clip(from, to)),
            game: None,
            mic: None,
            header: self
                .shared
                .header
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone(),
            stream: *self.shared.stream.lock().unwrap_or_else(|e| e.into_inner()),
            started: span.map_or_else(String::new, |(from, to)| {
                clips::stamp_ago(Duration::from_nanos((to - from).max(0) as u64 * 100))
            }),
            frames,
        }
    }
}

/// Adds the sounds heard over the span of the pictures.
fn with_sounds(parts: ClipParts, shared: &Shared) -> ClipParts {
    let span = span(&parts.frames);
    let heard = |ring: &Mutex<PcmRing>| {
        let (from, to) = span?;
        let ring = ring.lock().unwrap_or_else(|e| e.into_inner());
        ring.end_ts()
            .is_some_and(|end| end > from)
            .then(|| ring.extract(from, to))
    };
    ClipParts {
        game: heard(&shared.pcm),
        mic: heard(&shared.mic_pcm),
        ..parts
    }
}
