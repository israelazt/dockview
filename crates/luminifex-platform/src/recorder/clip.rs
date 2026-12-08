//! Writing a clip: the saved frames and audio tracks go into an MP4.

use super::*;

/// The audio tracks of a clip, in file order.
///
/// With a microphone the clip carries three: the mix of both (what every player
/// plays by default), then the game on its own and the microphone on its own so
/// an editor can rebalance them. Without one, just the game.
pub(super) fn audio_tracks(game: Option<Vec<i16>>, mic: Option<Vec<i16>>) -> Vec<Vec<i16>> {
    match (game, mic) {
        (Some(game), Some(mic)) => vec![luminifex_domain::pcm::mix_tracks(&game, &mic), game, mic],
        (Some(only), None) | (None, Some(only)) => vec![only],
        (None, None) => Vec::new(),
    }
}

/// Runs a save on a thread of its own; the handle gives its result. `asked`
/// is when the save was asked for: the time from then to this call is what the
/// caller waited, and what follows is the writing.
pub(super) fn in_background(
    asked: Instant,
    save: impl FnOnce() -> Result<SavedClip, String> + Send + 'static,
) -> SaveHandle {
    let snapshot_us = asked.elapsed().as_micros() as u64;
    let result = Arc::new(Mutex::new(None));
    let handle = SaveHandle::new(Arc::clone(&result));
    let spawned = thread::Builder::new().name("replay-save".into()).spawn({
        let result = Arc::clone(&result);
        move || {
            let writing = Instant::now();
            let outcome = save().map(|clip| SavedClip {
                snapshot_us,
                write_ms: writing.elapsed().as_millis() as u64,
                ..clip
            });
            *result.lock().unwrap_or_else(|e| e.into_inner()) = Some(outcome);
        }
    });
    if spawned.is_err() {
        *result.lock().unwrap_or_else(|e| e.into_inner()) =
            Some(Err("could not start the save".into()));
    }
    handle
}

/// Writes `frames` to an MP4 at `path`, on a thread of its own so Media
/// Foundation gets the multithreaded apartment it needs.
pub(super) fn write_clip(
    frames: &[Arc<EncodedFrame>],
    tracks: &[Vec<i16>],
    header: Option<&[u8]>,
    stream: Option<EncodeSettings>,
    path: &Path,
) -> Result<SavedClip, String> {
    let (Some(first), Some(last)) = (frames.first(), frames.last()) else {
        return Err("nothing has been recorded yet".into());
    };
    let Some(settings) = stream else {
        return Err("the recorder has not started a stream".into());
    };
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| format!("could not create the folder: {e}"))?;
    }
    let session = MfSession::start().map_err(|e| e.message())?;
    let mut remux = Mp4Remuxer::create(&session, path, &settings, header, tracks.len(), false)
        .map_err(|e| e.message())?;

    // Interleave audio and video by time so the MP4 is written in order.
    const AUDIO_BLOCK_FRAMES: usize = 1024;
    let channels = luminifex_domain::audio_sync::CHANNELS;
    let mut audio_at = vec![0usize; tracks.len()];
    let write_audio_until = |remux: &mut Mp4Remuxer, audio_at: &mut [usize], until: i64| {
        for (track, samples) in tracks.iter().enumerate() {
            let total = samples.len() / channels;
            while audio_at[track] < total && frames_to_ticks(audio_at[track] as i64) <= until {
                let start = audio_at[track];
                let end = (start + AUDIO_BLOCK_FRAMES).min(total);
                remux
                    .write_audio(
                        track,
                        frames_to_ticks(start as i64),
                        &samples[start * channels..end * channels],
                    )
                    .map_err(|e| e.message())?;
                audio_at[track] = end;
            }
        }
        Ok::<(), String>(())
    };
    for frame in frames {
        write_audio_until(&mut remux, &mut audio_at, frame.timestamp - first.timestamp)?;
        remux.write(frame).map_err(|e| e.message())?;
    }
    write_audio_until(&mut remux, &mut audio_at, i64::MAX)?;
    remux.finish().map_err(|e| e.message())?;
    Ok(SavedClip {
        path: path.to_owned(),
        frames: frames.len(),
        seconds: (last.timestamp + last.duration - first.timestamp) as f64 / 1e7,
        bytes: std::fs::metadata(path).map_or(0, |m| m.len()),
        ..SavedClip::default()
    })
}

impl ReplayRecorder {
    /// Saves (at least) the last `seconds` to `path` on a background thread.
    pub fn save(&self, seconds: f64, path: PathBuf) -> SaveHandle {
        let asked = Instant::now();
        // Only pointers are taken, so the recorder keeps running while the
        // file is written.
        let frames = self.with_ring(|r| r.clip(seconds)).unwrap_or_default();
        let (game, mic) = match (frames.first(), frames.last()) {
            (Some(first), Some(last)) => {
                let (from, to) = (first.timestamp, last.timestamp + last.duration);
                let game = {
                    let pcm = self.shared.pcm.lock().unwrap_or_else(|e| e.into_inner());
                    (!pcm.is_empty()).then(|| pcm.extract(from, to))
                };
                // The microphone only counts if it was heard during this clip.
                let mic = {
                    let pcm = self
                        .shared
                        .mic_pcm
                        .lock()
                        .unwrap_or_else(|e| e.into_inner());
                    pcm.end_ts()
                        .is_some_and(|end| end > from)
                        .then(|| pcm.extract(from, to))
                };
                (game, mic)
            }
            _ => (None, None),
        };
        let with_mic = mic.is_some();
        let tracks = audio_tracks(game, mic);
        let header = self
            .shared
            .header
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let stream = *self.shared.stream.lock().unwrap_or_else(|e| e.into_inner());

        in_background(asked, move || {
            let saved = write_clip(&frames, &tracks, header.as_deref(), stream, &path)?;
            Ok(SavedClip {
                mic: with_mic,
                ..saved
            })
        })
    }
}
