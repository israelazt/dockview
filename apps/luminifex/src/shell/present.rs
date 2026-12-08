//! How the application's events are shown: the words and the kind of toast.

use std::path::Path;

use luminifex_domain::events::AppEvent;
use luminifex_domain::i18n::{self, Key, Lang};
use luminifex_ui::arena::toast::ToastKind;

/// Why the program could not start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupFailure {
    /// The window (or the event loop behind it) could not be created.
    Window,
    /// Direct3D could not be started.
    Graphics,
}

/// What the box says when the program cannot start: the reason in the user's
/// words, then the technical detail and where the log is.
pub fn startup_failure_text(
    lang: Lang,
    failure: StartupFailure,
    detail: &str,
    log: Option<&Path>,
) -> String {
    let reason = match failure {
        StartupFailure::Window => Key::StartupFailedWindow,
        StartupFailure::Graphics => Key::StartupFailedGraphics,
    };
    let mut text = format!("{}\n\n{detail}", i18n::tr(lang, reason));
    if let Some(log) = log {
        text.push_str(&format!(
            "\n\n{}\n{}",
            i18n::tr(lang, Key::StartupFailedLog),
            log.display()
        ));
    }
    text
}

/// Tells the user the program cannot start. With no window to show it in, a
/// message box does it; `silent` (a scripted run) skips the box, because
/// nobody is there to close it and the exit code and the log say it already.
pub fn report_startup_failure(lang: Lang, failure: StartupFailure, detail: &str, silent: bool) {
    if silent {
        return;
    }
    let log = crate::os::default_log_path();
    let text = startup_failure_text(lang, failure, detail, log.as_deref());
    let title = i18n::tr(lang, Key::StartupFailedTitle);
    crate::os::show_error_box(title, &text);
}

/// How an event is shown: the words and the kind of toast.
pub fn toast_for(event: AppEvent) -> (Key, ToastKind) {
    match event {
        AppEvent::ReplayIsOff => (Key::ToastTurnOnFirst, ToastKind::Info),
        AppEvent::ClipSaving => (Key::ToastSaving, ToastKind::Info),
        AppEvent::ClipSaved => (Key::ToastClipSaved, ToastKind::Success),
        AppEvent::ClipFailed => (Key::ToastClipFailed, ToastKind::Error),
        AppEvent::RecordingStarted => (Key::ToastRecStarted, ToastKind::Info),
        AppEvent::RecordingFailed => (Key::ToastRecFailed, ToastKind::Error),
        AppEvent::RecordingNoSpace => (Key::ToastRecNoSpace, ToastKind::Error),
        AppEvent::RecordingSaved => (Key::ToastRecSaved, ToastKind::Success),
        AppEvent::RecordingNewPart => (Key::ToastRecNewPart, ToastKind::Info),
        AppEvent::RecordingDiskFull => (Key::ToastRecDiskFull, ToastKind::Error),
        AppEvent::RecordingNoSignal => (Key::ToastRecNoSignal, ToastKind::Error),
        AppEvent::LowDisk => (Key::ToastLowDisk, ToastKind::Error),
        AppEvent::StopRecordingFirst => (Key::ToastStopRecordingFirst, ToastKind::Info),
        AppEvent::ReplayOn => (Key::ToastReplayOn, ToastKind::Info),
        AppEvent::ReplayOff => (Key::ToastReplayOff, ToastKind::Info),
        AppEvent::MicOn => (Key::ToastMicOn, ToastKind::Info),
        AppEvent::MicOff => (Key::ToastMicOff, ToastKind::Info),
        AppEvent::ReadyClipFailed => (Key::ToastReadyClipFailed, ToastKind::Error),
        AppEvent::QualityChanged => (Key::ToastQualityChanged, ToastKind::Info),
        AppEvent::ReplayRestarted => (Key::ToastReplayRestarted, ToastKind::Info),
        AppEvent::FolderNotWritable => (Key::ToastFolderNotWritable, ToastKind::Error),
        AppEvent::SceneMissing => (Key::ToastSceneMissing, ToastKind::Error),
        AppEvent::PipLost => (Key::ToastPipLost, ToastKind::Error),
        AppEvent::SourceLost => (Key::ToastSourceLost, ToastKind::Error),
        AppEvent::SourceFailed => (Key::ToastSourceFailed, ToastKind::Error),
        AppEvent::AudioLost => (Key::ToastAudioLost, ToastKind::Error),
        AppEvent::AudioBack => (Key::ToastAudioBack, ToastKind::Success),
        AppEvent::MicLost => (Key::ToastMicLost, ToastKind::Error),
        AppEvent::MicBack => (Key::ToastMicBack, ToastKind::Success),
        AppEvent::SettingsNotSaved => (Key::ToastSettingsNotSaved, ToastKind::Error),
        AppEvent::CaptureHotkeyBusy => (Key::ToastHotkeyBusy, ToastKind::Error),
        AppEvent::PrintScreenIsWindows => (Key::ToastPrintScreenWindows, ToastKind::Error),
        AppEvent::ScreenshotSaved => (Key::ToastScreenshotSaved, ToastKind::Success),
        AppEvent::ScreenshotCopied => (Key::ToastScreenshotCopied, ToastKind::Success),
        AppEvent::ScreenshotFailed => (Key::ToastScreenshotFailed, ToastKind::Error),
        AppEvent::ScreenshotSavedCopied => (Key::ToastScreenshotSavedCopied, ToastKind::Success),
        AppEvent::StreamLive => (Key::ToastStreamLive, ToastKind::Success),
        AppEvent::StreamReconnecting => (Key::ToastStreamReconnecting, ToastKind::Error),
        AppEvent::StreamBack => (Key::ToastStreamBack, ToastKind::Success),
        AppEvent::StreamFailed => (Key::ToastStreamFailed, ToastKind::Error),
        AppEvent::StreamNoKey => (Key::ToastStreamNoKey, ToastKind::Info),
        AppEvent::StreamBadAddress => (Key::ToastStreamBadAddress, ToastKind::Info),
        AppEvent::StreamStartFailed => (Key::ToastStreamStartFailed, ToastKind::Error),
        AppEvent::StreamStopped => (Key::ToastStreamStopped, ToastKind::Info),
        AppEvent::StreamPoor => (Key::ToastStreamPoor, ToastKind::Error),
        AppEvent::CreatorShowsOutput => (Key::ToastCreatorShowsOutput, ToastKind::Info),
        AppEvent::RecordInCreator => (Key::ToastRecordInCreator, ToastKind::Info),
        AppEvent::NoTakeWhileLive => (Key::ToastNoTakeWhileLive, ToastKind::Info),
        AppEvent::MicStillOpen => (Key::ToastMicStillOpen, ToastKind::Info),
        AppEvent::TakeWithoutMic => (Key::ToastTakeWithoutMic, ToastKind::Info),
        AppEvent::TakeWithoutCamera => (Key::ToastTakeWithoutCamera, ToastKind::Info),
        AppEvent::TakeCameraFailed => (Key::ToastTakeCameraFailed, ToastKind::Error),
        AppEvent::ClipWithoutCamera => (Key::ToastClipWithoutCamera, ToastKind::Info),
        AppEvent::TakeGameLost => (Key::ToastTakeGameLost, ToastKind::Error),
        AppEvent::TakeGameBack => (Key::ToastTakeGameBack, ToastKind::Success),
        AppEvent::TakeCameraLost => (Key::ToastTakeCameraLost, ToastKind::Error),
        AppEvent::TakeCameraBack => (Key::ToastTakeCameraBack, ToastKind::Success),
        AppEvent::FinishTakeFirst => (Key::ToastFinishTakeFirst, ToastKind::Info),
        AppEvent::TakeWithoutGameSound => (Key::ToastTakeWithoutGameSound, ToastKind::Info),
        AppEvent::VoiceCleaning => (Key::ToastVoiceCleaning, ToastKind::Info),
        AppEvent::VoiceCleaned => (Key::ToastVoiceCleaned, ToastKind::Success),
        AppEvent::VoiceCleanedLow => (Key::ToastVoiceCleanedLow, ToastKind::Info),
        AppEvent::VoiceCleanFailed => (Key::ToastVoiceCleanFailed, ToastKind::Error),
        AppEvent::DictifexMissing => (Key::VoiceDictifexMissing, ToastKind::Info),
        AppEvent::DictifexOld => (Key::VoiceDictifexOld, ToastKind::Info),
    }
}

#[cfg(test)]
mod tests {
    use luminifex_domain::i18n;

    use super::*;

    #[test]
    fn the_start_up_failure_box_says_why_gives_the_detail_and_points_to_the_log() {
        let log = Path::new(r"C:\Users\me\AppData\Roaming\Fexarium\Luminifex\luminifex.log");
        let en = startup_failure_text(Lang::En, StartupFailure::Graphics, "E_FAIL", Some(log));
        assert!(en.contains("Direct3D") && en.contains("E_FAIL") && en.contains("luminifex.log"));
        let es = startup_failure_text(Lang::Es, StartupFailure::Window, "no handle", None);
        assert!(es.contains("ventana") && es.contains("no handle"));
        assert!(!es.contains("registro"), "no log line without a log");
    }

    #[test]
    fn every_event_has_a_message_and_failures_are_errors() {
        use AppEvent::*;
        for event in [
            ReplayIsOff,
            ClipSaving,
            ClipSaved,
            ClipFailed,
            RecordingStarted,
            RecordingFailed,
            RecordingNoSpace,
            RecordingSaved,
            RecordingNewPart,
            RecordingDiskFull,
            RecordingNoSignal,
            LowDisk,
            StopRecordingFirst,
            ReplayOn,
            ReplayOff,
            MicOn,
            MicOff,
            QualityChanged,
            ReadyClipFailed,
            ReplayRestarted,
            FolderNotWritable,
            SceneMissing,
            PipLost,
            SourceLost,
            SourceFailed,
            AudioLost,
            AudioBack,
            MicLost,
            MicBack,
            SettingsNotSaved,
            CaptureHotkeyBusy,
            PrintScreenIsWindows,
            ScreenshotSaved,
            ScreenshotCopied,
            ScreenshotFailed,
            ScreenshotSavedCopied,
            StreamLive,
            StreamReconnecting,
            StreamBack,
            StreamFailed,
            StreamNoKey,
            StreamBadAddress,
            StreamStartFailed,
            StreamStopped,
            StreamPoor,
            CreatorShowsOutput,
            RecordInCreator,
            NoTakeWhileLive,
            MicStillOpen,
            TakeWithoutMic,
            FinishTakeFirst,
            TakeWithoutGameSound,
            TakeWithoutCamera,
            TakeCameraFailed,
            ClipWithoutCamera,
            TakeGameLost,
            TakeGameBack,
            TakeCameraLost,
            TakeCameraBack,
            VoiceCleaning,
            VoiceCleaned,
            VoiceCleanedLow,
            VoiceCleanFailed,
            DictifexMissing,
            DictifexOld,
        ] {
            let (key, _) = toast_for(event);
            assert!(!i18n::tr(i18n::Lang::En, key).is_empty(), "{event:?}");
        }
        assert_eq!(toast_for(ClipSaved).1, ToastKind::Success);
        assert_eq!(toast_for(ClipFailed).1, ToastKind::Error);
        assert_eq!(toast_for(LowDisk).1, ToastKind::Error);
        assert_eq!(toast_for(AudioLost).1, ToastKind::Error);
        assert_eq!(toast_for(AudioBack).1, ToastKind::Success);
    }
}
