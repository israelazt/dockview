//! The recorder thread: takes frames and audio from the taps, encodes them and
//! keeps the replay ring and the recording session going.

use super::session::*;
use super::*;
use luminifex_domain::render_plan::video_frame_due;

/// A picture this late after the one before means the signal went away.
const SIGNAL_GAP: Duration = Duration::from_secs(1);

/// Recorder thread body.
pub(super) fn run(
    tap: &FrameTap,
    audio: &AudioTap,
    mic: &AudioTap,
    shared: &Shared,
    stop: &AtomicBool,
    settings: ReplaySettings,
) {
    let Ok(session) = MfSession::start() else {
        shared.set_status(RecorderStatus::Failed(
            "Media Foundation is unavailable".into(),
        ));
        return;
    };
    let mut encoder: Option<(H264Encoder, EncodeSettings)> = None;
    let mut scratch: Vec<u8> = Vec::new();
    let mut rec = RecCtx::default();
    // When the last picture given to the encoder arrived.
    let mut last: Option<Instant> = None;

    while !stop.load(Ordering::Relaxed) {
        drain_audio(audio, mic, shared);
        rec_commands(&mut rec, shared);
        rec_pump(&mut rec, shared);
        let Some(frame) = tap.take(POLL) else {
            continue;
        };
        if frame.format != PixelFormat::Nv12 {
            shared.set_status(RecorderStatus::Unsupported(
                "only NV12 video can be recorded".into(),
            ));
            tap.recycle(frame);
            continue;
        }

        // A source faster than the recorder is thinned out; a new size is
        // never left waiting.
        let resized = encoder
            .as_ref()
            .is_some_and(|(_, c)| (c.width, c.height) != (frame.width, frame.height));
        if !resized && !due(last, frame.arrived, settings.fps) {
            tap.recycle(frame);
            continue;
        }

        let wanted = EncodeSettings {
            width: frame.width,
            height: frame.height,
            fps: settings.fps,
            bitrate_bps: settings.bitrate_mbps.saturating_mul(1_000_000),
        };
        if encoder
            .as_ref()
            .is_none_or(|(_, current)| *current != wanted)
        {
            // A new stream (first frame, or the resolution changed). A file
            // cannot change size halfway, so a running recording ends here.
            if let Some(active) = rec.active.take() {
                rec_finish(&mut rec, active, shared, EndReason::ResolutionChanged, true);
                rec.part += 1;
                if let Some(base) = rec.target.as_ref().map(RecordTarget::video_path) {
                    rec.pending = Some(part_path(&base, rec.part));
                    rec.pending_since = Some(Instant::now());
                }
            }
            match H264Encoder::new(&session, &wanted) {
                Ok(e) => {
                    encoder = Some((e, wanted));
                    shared.new_stream(wanted);
                }
                Err(e) => {
                    shared.set_status(RecorderStatus::Unsupported(e.message()));
                    tap.recycle(frame);
                    thread::sleep(POLL);
                    continue;
                }
            }
        }
        let Some((encoder, _)) = encoder.as_mut() else {
            tap.recycle(frame);
            continue;
        };

        // The same stream goes on after an outage, from a clean point.
        if last.is_some_and(|l| frame.arrived.saturating_duration_since(l) >= SIGNAL_GAP) {
            if let Err(e) = encoder.request_keyframe() {
                // There is one every second anyway.
                luminifex_domain::log_warn!("no keyframe after the gap: {}", e.message());
            }
        }

        let timestamp = (frame
            .arrived
            .saturating_duration_since(shared.epoch)
            .as_nanos()
            / 100) as i64;
        last = Some(frame.arrived);
        match encode_frame(encoder, &frame, timestamp, &mut scratch) {
            Ok(out) => {
                for encoded in out {
                    if encoded.keyframe
                        && shared
                            .header
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .is_none()
                    {
                        let header = encoder.output_type().ok().and_then(|t| sequence_header(&t));
                        *shared.header.lock().unwrap_or_else(|e| e.into_inner()) = header;
                    }
                    shared.encoded_frames.fetch_add(1, Ordering::Relaxed);
                    rec_on_frame(&mut rec, shared, &session, &wanted, &encoded);
                    if let Some(ring) = shared
                        .ring
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .as_mut()
                    {
                        ring.push(encoded);
                    }
                }
                shared.set_status(RecorderStatus::Recording);
            }
            Err(e) => shared.set_status(RecorderStatus::Failed(e.message())),
        }
        tap.recycle(frame);
    }
    // Closing the program while recording still finishes the files.
    rec_stop(&mut rec, shared, EndReason::Stopped);
    if let Some((mut encoder, _)) = encoder {
        let _ = encoder.flush();
    }
}

/// Whether the picture that arrived at `arrived` is recorded, after the one
/// that arrived at `last`, by a recorder of `fps` pictures a second.
fn due(last: Option<Instant>, arrived: Instant, fps: u32) -> bool {
    last.is_none_or(|last| video_frame_due(arrived.saturating_duration_since(last), Some(fps)))
}

/// Moves every queued audio block onto the shared timeline.
pub(super) fn drain_audio(audio: &AudioTap, mic: &AudioTap, shared: &Shared) {
    let to_ticks =
        |start: Instant| (start.saturating_duration_since(shared.epoch).as_nanos() / 100) as i64;
    {
        let mut pcm = shared.mic_pcm.lock().unwrap_or_else(|e| e.into_inner());
        while let Some(chunk) = mic.take(Duration::ZERO) {
            pcm.push(to_ticks(chunk.start), &chunk.samples);
        }
    }
    let offset = i64::from(shared.audio_offset_ms.load(Ordering::Relaxed)) * 10_000;
    let mut pcm = shared.pcm.lock().unwrap_or_else(|e| e.into_inner());
    while let Some(chunk) = audio.take(Duration::ZERO) {
        let start = (chunk
            .start
            .saturating_duration_since(shared.epoch)
            .as_nanos()
            / 100) as i64;
        pcm.push(start + offset, &chunk.samples);
    }
}

/// Encodes `frame`, repacking its rows first when the stride is padded.
pub(super) fn encode_frame(
    encoder: &mut H264Encoder,
    frame: &Frame,
    timestamp: i64,
    scratch: &mut Vec<u8>,
) -> windows::core::Result<Vec<EncodedFrame>> {
    encoder.encode(crate::encode::tight_nv12(frame, scratch), timestamp)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many of the pictures arriving at `times` (milliseconds) are
    /// recorded at 60 fps.
    fn recorded(times: impl IntoIterator<Item = f64>) -> usize {
        let start = Instant::now();
        let mut last = None;
        times
            .into_iter()
            .map(|ms| start + Duration::from_secs_f64(ms / 1000.0))
            .filter(|&arrived| {
                let taken = due(last, arrived, 60);
                if taken {
                    last = Some(arrived);
                }
                taken
            })
            .count()
    }

    /// Ten seconds of a source at `fps`, each picture up to `jitter` ms late.
    fn source(fps: u32, jitter: f64) -> impl Iterator<Item = f64> {
        (0..fps * 10).map(move |i| {
            f64::from(i) * 1000.0 / f64::from(fps) + if i % 2 == 0 { 0.0 } else { jitter }
        })
    }

    #[test]
    fn a_120_fps_source_is_recorded_at_60() {
        assert_eq!(recorded(source(120, 0.0)), 600);
        let jittered = recorded(source(120, 1.0));
        assert!((590..=610).contains(&jittered), "{jittered}");
    }

    #[test]
    fn a_60_or_50_fps_source_is_recorded_whole() {
        for (fps, all) in [(60, 600), (50, 500)] {
            assert_eq!(recorded(source(fps, 0.0)), all, "{fps}");
            assert_eq!(recorded(source(fps, 3.0)), all, "{fps} with jitter");
        }
    }

    #[test]
    fn the_first_picture_is_always_recorded() {
        let now = Instant::now();
        assert!(due(None, now, 60));
        assert!(!due(Some(now), now, 60));
    }
}
