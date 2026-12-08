//! What the services tell the rest of the app. An event says what happened, in
//! the application's words; it knows nothing about how it will be shown (a
//! toast today, perhaps a sound or a plugin tomorrow).

use crate::recording::EndReason;

/// Something that happened and the user should know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppEvent {
    /// A clip or a recording was asked for but the replay buffer is off.
    ReplayIsOff,
    ClipSaving,
    ClipSaved,
    ClipFailed,
    /// A clip by parts was saved, but not its movie ready to share.
    ReadyClipFailed,
    RecordingStarted,
    RecordingFailed,
    /// There is not enough free disk to start a recording.
    RecordingNoSpace,
    RecordingSaved,
    /// The picture changed size: the file was closed and a new one started.
    RecordingNewPart,
    RecordingDiskFull,
    RecordingNoSignal,
    /// The disk is running low while recording.
    LowDisk,
    /// Something cannot be changed while a recording is running.
    StopRecordingFirst,
    ReplayOn,
    ReplayOff,
    MicOn,
    MicOff,
    /// The recording quality changed and the buffer was restarted.
    QualityChanged,
    /// The picture changed and the replay lost what it held.
    ReplayRestarted,
    /// The chosen folder cannot be written to.
    FolderNotWritable,
    /// A source of the scene could not be started.
    SceneMissing,
    /// The picture in the corner went away.
    PipLost,
    /// The window or screen being captured is gone.
    SourceLost,
    /// The screen or window could not be captured.
    SourceFailed,
    /// The capture card's sound stopped; it is being reconnected.
    AudioLost,
    /// The capture card's sound is playing again.
    AudioBack,
    /// The microphone went away; it is being reconnected.
    MicLost,
    /// The microphone is working again after it went away.
    MicBack,
    /// The settings could not be written to disk.
    SettingsNotSaved,
    /// The capture hotkey is already used by another program.
    CaptureHotkeyBusy,
    /// Windows keeps Print Screen for its own Snipping Tool.
    PrintScreenIsWindows,
    /// A screenshot was saved to a file.
    ScreenshotSaved,
    /// A screenshot was put on the clipboard (and not saved).
    ScreenshotCopied,
    /// A screenshot could not be taken or saved.
    ScreenshotFailed,
    /// A screenshot was saved and also put on the clipboard.
    ScreenshotSavedCopied,
    /// The server accepted the stream: the user is live.
    StreamLive,
    /// The connection to the server dropped; it keeps trying.
    StreamReconnecting,
    /// The stream is back after a drop.
    StreamBack,
    /// The stream ended on its own (the server refused it or it gave up).
    StreamFailed,
    /// There is no stream key yet.
    StreamNoKey,
    /// The server address is missing or is not an rtmp:// or rtmps:// one.
    StreamBadAddress,
    /// The stream could not be started on this PC.
    StreamStartFailed,
    /// The stream ended because the user stopped it.
    StreamStopped,
    /// The connection is losing many pictures: viewers see stutter.
    StreamPoor,
    /// The Creator was entered while a scene is being streamed or recorded:
    /// it is what shows.
    CreatorShowsOutput,
    /// A recording or a clip was asked for in the viewer, which only plays.
    RecordInCreator,
    /// The Creator cannot start a recording while live.
    NoTakeWhileLive,
    /// The viewer was entered with the microphone still open.
    MicStillOpen,
    /// A take started with the microphone off.
    TakeWithoutMic,
    /// Going live waits for the take to end.
    FinishTakeFirst,
    /// A take of a whole monitor started: it has no sound of the game.
    TakeWithoutGameSound,
    /// A take started with the chosen camera giving no picture.
    TakeWithoutCamera,
    /// The camera, of a take or kept for clips, could not be recorded.
    TakeCameraFailed,
    /// A clip by parts was asked for with the chosen camera giving no picture.
    ClipWithoutCamera,
    /// The game of a take has been without picture for a moment.
    TakeGameLost,
    TakeGameBack,
    /// The camera of a take has been without picture for a moment.
    TakeCameraLost,
    TakeCameraBack,
    /// Dictifex started cleaning the voice of a take.
    VoiceCleaning,
    VoiceCleaned,
    /// Cleaned, but the voice did not reach the volume asked for.
    VoiceCleanedLow,
    /// The voice could not be cleaned; the original is untouched.
    VoiceCleanFailed,
    /// Dictifex was chosen and there is none.
    DictifexMissing,
    /// Dictifex was chosen and the one there is cannot be used.
    DictifexOld,
}

/// What to tell the user when a recording (or one of its files) ends, if
/// anything. `saved` says whether the file could be written.
pub fn outcome_event(reason: EndReason, saved: bool) -> Option<AppEvent> {
    match (reason, saved) {
        // The user cancelled before anything was recorded: nothing to say.
        (EndReason::Cancelled, _) => None,
        (EndReason::ResolutionChanged, true) => Some(AppEvent::RecordingNewPart),
        (EndReason::DiskFull, true) => Some(AppEvent::RecordingDiskFull),
        (EndReason::NoSignal, _) => Some(AppEvent::RecordingNoSignal),
        (_, true) => Some(AppEvent::RecordingSaved),
        (_, false) => Some(AppEvent::RecordingFailed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_way_a_recording_can_end_says_the_right_thing() {
        assert_eq!(outcome_event(EndReason::Cancelled, false), None);
        assert_eq!(
            outcome_event(EndReason::Stopped, true),
            Some(AppEvent::RecordingSaved)
        );
        assert_eq!(
            outcome_event(EndReason::ResolutionChanged, true),
            Some(AppEvent::RecordingNewPart)
        );
        assert_eq!(
            outcome_event(EndReason::DiskFull, true),
            Some(AppEvent::RecordingDiskFull)
        );
        assert_eq!(
            outcome_event(EndReason::NoSignal, false),
            Some(AppEvent::RecordingNoSignal)
        );
        assert_eq!(
            outcome_event(EndReason::Failed, false),
            Some(AppEvent::RecordingFailed)
        );
    }
}
