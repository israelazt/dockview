//! The recording the user asked for (as opposed to the replay buffer): waiting
//! for a keyframe, writing the file, splitting it when the picture changes size
//! and ending it cleanly.

use super::take::ActiveTake;
use super::take_camera::TakeCamera;
use super::*;
use crate::recording::CATCH_UP;

/// How often the free disk space is checked while recording.
pub(super) const DISK_CHECK_EVERY: Duration = Duration::from_secs(2);

/// The recording's state on the recorder thread.
pub(super) struct RecCtx {
    /// The file to start, waiting for a keyframe.
    pub(super) pending: Option<PathBuf>,
    /// When the wait began, to give up if no video arrives.
    pub(super) pending_since: Option<Instant>,
    pub(super) active: Option<ActiveRecording>,
    /// What the user asked for; later videos are named after it.
    pub(super) target: Option<RecordTarget>,
    /// The take being recorded, from its first frame to its end.
    pub(super) take: Option<ActiveTake>,
    /// The camera of that take, from the request to its end.
    pub(super) camera: Option<TakeCamera>,
    /// Which video of the recording is being written (1 is the first).
    pub(super) part: u32,
    pub(super) last_disk_check: Instant,
}

impl Default for RecCtx {
    fn default() -> Self {
        Self {
            pending: None,
            pending_since: None,
            active: None,
            target: None,
            take: None,
            camera: None,
            part: 1,
            last_disk_check: Instant::now(),
        }
    }
}

/// Ends the recording (or one of its videos). With `continues`, the next one
/// is already waiting, so the state goes back to "starting" instead of idle.
/// Without it, a take is closed before anything is said.
pub(super) fn rec_end(
    rec: &mut RecCtx,
    shared: &Shared,
    mut result: Result<SavedClip, String>,
    mut reason: EndReason,
    continues: bool,
) {
    // The camera ends first, so the take is closed with all of its video.
    if let Some(camera) = rec.camera.take_if(|_| !continues) {
        camera.finish();
    }
    if continues {
        if let (Some(take), Ok(clip)) = (&rec.take, &mut result) {
            clip.path = take.video_file();
        }
    } else if let Some(take) = rec.take.take() {
        match close_take(take, shared) {
            Ok(whole) => result = result.map(|_| whole),
            Err(e) => (result, reason) = (Err(e), EndReason::Failed),
        }
    }
    // The result goes first: whoever sees the state idle may drop the
    // recorder at once, and must find the result already there.
    shared
        .rec_result
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push_back(RecordingOutcome {
            result,
            reason,
            continues,
        });
    shared.rec_seconds.store(0f64.to_bits(), Ordering::Relaxed);
    *shared.rec_state.lock().unwrap_or_else(|e| e.into_inner()) = if continues {
        RecordingState::Starting
    } else {
        RecordingState::Idle
    };
}

fn close_take(take: ActiveTake, shared: &Shared) -> Result<SavedClip, String> {
    let game = shared.pcm.lock().unwrap_or_else(|e| e.into_inner());
    let mic = shared.mic_pcm.lock().unwrap_or_else(|e| e.into_inner());
    take.finish(shared.now(), &game, &mic)
}

/// Closes the video being written and reports it.
pub(super) fn rec_finish(
    rec: &mut RecCtx,
    active: ActiveRecording,
    shared: &Shared,
    reason: EndReason,
    continues: bool,
) {
    let result = {
        let game = shared.pcm.lock().unwrap_or_else(|e| e.into_inner());
        let mic = shared.mic_pcm.lock().unwrap_or_else(|e| e.into_inner());
        active.finish(&game, &mic)
    };
    let reason = if result.is_err() {
        EndReason::Failed
    } else {
        reason
    };
    rec_end(rec, shared, result, reason, continues);
}

/// Ends whatever is being recorded or waited for.
pub(super) fn rec_stop(rec: &mut RecCtx, shared: &Shared, reason: EndReason) {
    // The camera stops when the game does, not once its file is closed.
    if let Some(camera) = &rec.camera {
        camera.request_stop();
    }
    let waiting = rec.pending.take().is_some();
    if let Some(active) = rec.active.take() {
        rec_finish(rec, active, shared, reason, false);
    } else if rec.take.is_some() {
        // Between two videos: the take itself is whole, and says what it is.
        let whole = SavedClip::default();
        rec_end(rec, shared, Ok(whole), reason, false);
    } else if waiting {
        rec_end(
            rec,
            shared,
            Err("stopped before the first frame".into()),
            EndReason::Cancelled,
            false,
        );
    }
}

/// Gives the recording up after an error. What was written stays.
fn rec_fail(rec: &mut RecCtx, shared: &Shared, why: String) {
    rec.active = None;
    rec.pending = None;
    rec_end(rec, shared, Err(why), EndReason::Failed, false);
}

/// Applies the start and stop requests, in order.
pub(super) fn rec_commands(rec: &mut RecCtx, shared: &Shared) {
    let queued: Vec<RecCommand> = shared
        .rec_commands
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .drain(..)
        .collect();
    for command in queued {
        match command {
            RecCommand::Start(target)
                if rec.active.is_none() && rec.pending.is_none() && rec.take.is_none() =>
            {
                if let RecordTarget::Take(folder) = &target {
                    rec.camera = TakeCamera::start(&shared.camera, folder);
                }
                rec.pending = Some(target.video_path());
                rec.target = Some(target);
                rec.part = 1;
                rec.pending_since = Some(Instant::now());
            }
            RecCommand::Start(_) => {}
            RecCommand::Stop => rec_stop(rec, shared, EndReason::Stopped),
        }
    }
}

/// Writes the sound that has arrived to the recording, and watches the disk
/// and the video signal.
pub(super) fn rec_pump(rec: &mut RecCtx, shared: &Shared) {
    give_up_without_video(rec, shared);
    if let Some(Err(e)) = rec.active.as_mut().map(|a| a.catch_up(CATCH_UP)) {
        return rec_fail(rec, shared, e);
    }
    if let Err(e) = write_sound(rec, shared) {
        // The files stay valid up to what was written; just stop writing.
        return rec_fail(rec, shared, e);
    }
    if rec.take.as_ref().is_some_and(ActiveTake::is_full) {
        luminifex_domain::log_info!("the take's sound files are full: the take ends");
        return rec_stop(rec, shared, EndReason::Stopped);
    }
    watch_disk(rec, shared);
}

/// Gives up on a start that never gets video. A take that has begun does not:
/// it goes on with its sound until the picture is back.
fn give_up_without_video(rec: &mut RecCtx, shared: &Shared) {
    let (Some(_), Some(since), None) = (&rec.pending, rec.pending_since, &rec.take) else {
        return;
    };
    let wait = Duration::from_millis(shared.no_signal_ms.load(Ordering::Relaxed));
    if since.elapsed() > wait {
        rec.pending = None;
        rec_end(
            rec,
            shared,
            Err("no video signal arrived".into()),
            EndReason::NoSignal,
            false,
        );
    }
}

fn write_sound(rec: &mut RecCtx, shared: &Shared) -> Result<(), String> {
    let game = shared.pcm.lock().unwrap_or_else(|e| e.into_inner());
    let mic = shared.mic_pcm.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(take) = rec.take.as_mut() {
        take.pump(&game, &mic)?;
    }
    match rec.active.as_mut() {
        Some(active) => active.pump_audio(&game, &mic, false),
        None => Ok(()),
    }
}

/// Stops the recording before the disk fills up, with or without picture.
fn watch_disk(rec: &mut RecCtx, shared: &Shared) {
    if rec.last_disk_check.elapsed() < DISK_CHECK_EVERY {
        return;
    }
    let path = match (&rec.active, &rec.take) {
        (Some(active), _) => active.path(),
        (None, Some(take)) => take.folder(),
        (None, None) => return,
    };
    let free = disk_free_bytes(path);
    rec.last_disk_check = Instant::now();
    let stop = shared.disk_stop_bytes.load(Ordering::Relaxed);
    match free.map(|free| disk_level(free, stop)) {
        Some(DiskLevel::Full) => rec_stop(rec, shared, EndReason::DiskFull),
        Some(DiskLevel::Low) => shared.rec_low_disk.store(true, Ordering::Relaxed),
        _ => {}
    }
}

/// Gives a freshly compressed frame to the recording: starts a video at the
/// first keyframe after the request, then writes every frame.
pub(super) fn rec_on_frame(
    rec: &mut RecCtx,
    shared: &Shared,
    session: &MfSession,
    settings: &EncodeSettings,
    encoded: &EncodedFrame,
) {
    if rec.active.is_some() {
        write_video(rec, shared, encoded);
    } else if encoded.keyframe {
        let Some(path) = rec.pending.take() else {
            return;
        };
        // The footage the take begins with, if it begins in the past.
        let before = footage_before(rec, shared);
        let first = before.first().map_or(encoded, |first| first);
        match begin_video(rec, shared, session, &path, settings, first) {
            Ok(mut active) => {
                if let Some((_, rest)) = before.split_first() {
                    active.write_later(rest.iter().cloned());
                    active.write_later([Arc::new(encoded.clone())]);
                    if let Some(take) = rec.take.as_mut() {
                        take.video_wrote(active.video_end());
                    }
                }
                *shared.rec_path.lock().unwrap_or_else(|e| e.into_inner()) =
                    Some(active.path().to_owned());
                *shared.rec_state.lock().unwrap_or_else(|e| e.into_inner()) =
                    RecordingState::Recording;
                rec.pending_since = None;
                rec.active = Some(active);
            }
            Err(e) => rec_fail(rec, shared, e),
        }
    }
}

fn write_video(rec: &mut RecCtx, shared: &Shared, encoded: &EncodedFrame) {
    let Some(active) = rec.active.as_mut() else {
        return;
    };
    if let Err(e) = active.write_frame(encoded) {
        return rec_fail(rec, shared, e);
    }
    // A take counts from its start, across all its videos.
    let seconds = match rec.take.as_mut() {
        Some(take) => {
            take.video_wrote(active.video_end());
            take.video_seconds()
        }
        None => active.seconds(),
    };
    shared
        .rec_seconds
        .store(seconds.to_bits(), Ordering::Relaxed);
}

/// What a take about to open takes from the buffer: nothing unless it was
/// asked to begin with it. `encoded`, the newest picture, is not there yet.
fn footage_before(rec: &RecCtx, shared: &Shared) -> Vec<Arc<EncodedFrame>> {
    let opening = matches!(rec.target, Some(RecordTarget::Take(_))) && rec.take.is_none();
    if opening && shared.take_from_replay.load(Ordering::Relaxed) {
        shared.clean_footage()
    } else {
        Vec::new()
    }
}

/// Starts the video file at `first`. A take's has no sound of its own, and
/// its first one opens the take.
fn begin_video(
    rec: &mut RecCtx,
    shared: &Shared,
    session: &MfSession,
    path: &Path,
    settings: &EncodeSettings,
    first: &EncodedFrame,
) -> Result<ActiveRecording, String> {
    let folder = match &rec.target {
        Some(RecordTarget::Take(folder)) => Some(folder.clone()),
        _ => None,
    };
    let tracks = match folder {
        Some(_) => 0,
        None => movie_tracks(shared),
    };
    let header = shared
        .header
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let active = ActiveRecording::begin(session, path, settings, header.as_deref(), tracks, first)?;
    if let Some(folder) = folder {
        let take = match rec.take.take() {
            Some(take) => take,
            None => {
                // The time of its first picture, which may be minutes ago.
                let ago = (shared.now() - first.timestamp).max(0) as u64;
                let started = clips::stamp_ago(Duration::from_nanos(ago * 100));
                let mut take = ActiveTake::begin(&folder, first.timestamp, started)?;
                if let Some(camera) = &rec.camera {
                    take.attach_camera(camera.link());
                }
                take
            }
        };
        let take = rec.take.insert(take);
        take.add_video(path, first.timestamp, settings)?;
        take.video_wrote(active.video_end());
    }
    Ok(active)
}

/// How many audio tracks a movie gets, by what has been heard.
fn movie_tracks(shared: &Shared) -> usize {
    let game = shared.pcm.lock().unwrap_or_else(|e| e.into_inner());
    let mic = shared.mic_pcm.lock().unwrap_or_else(|e| e.into_inner());
    audio_track_count(!game.is_empty(), !mic.is_empty())
}
