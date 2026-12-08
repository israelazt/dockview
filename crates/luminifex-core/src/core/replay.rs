//! The app's side of instant replay, clips, recording and the microphone: it
//! feeds the settings to the `ReplayService` and shows what it reports.

use super::follow_mode::replay_should_run;
use super::*;
use crate::sources::AudioRoute;
use luminifex_domain::scene::scene_for_slot;
use luminifex_domain::take::RecordKind;
use luminifex_domain::view::SceneAction;

impl Core {
    /// Registers the hotkey and starts the replay buffer if it is enabled.
    pub(super) fn start_replay_services(&mut self) {
        if self.cli.ui_preview {
            return;
        }
        self.clamp_replay_length();
        self.replay.register_hotkeys();
        self.sync_replay();
    }

    /// Makes the recorder match what the user chose and the mode asks for (see
    /// [`replay_should_run`]).
    pub(super) fn sync_replay(&mut self) {
        self.match_replay(self.replay.is_on());
    }

    /// [`Core::sync_replay`] for a buffer that was on (or not) before.
    fn match_replay(&mut self, was_on: bool) {
        if !self.settings.replay_enabled {
            self.mic_paused = false;
        }
        let wanted = replay_should_run(
            self.settings.replay_enabled,
            self.base_mode(),
            was_on,
            self.output_in_use(),
        );
        if wanted == self.replay.is_on() {
            return;
        }
        if wanted {
            self.replay.start_buffer(
                self.replay_feed(),
                ReplaySettings {
                    // A little extra so a clip of the chosen length always fits
                    // (it starts at the keyframe before the cut).
                    keep_seconds: f64::from(
                        self.settings.replay_seconds + settings::REPLAY_MARGIN_SECONDS,
                    ),
                    bitrate_mbps: self.settings.replay_bitrate_mbps,
                    fps: 60,
                },
            );
            self.replay
                .set_camera_delay_ms(self.settings.camera_delay_ms);
        } else {
            // Stopped by the mode, not by the user: the microphone, which goes
            // with the buffer, comes back with it (R5).
            self.mic_paused = self.settings.replay_enabled && self.replay.mic_on();
            self.replay.stop_buffer();
        }
        self.route_audio();
        if wanted && std::mem::take(&mut self.mic_paused) {
            self.set_mic(true);
        }
    }

    /// Names for the microphone list: the Windows default, then every input.
    pub(super) fn mic_device_names(&self, lang: Lang) -> Vec<String> {
        std::iter::once(i18n::tr(lang, i18n::Key::MicDefault).to_owned())
            .chain(
                self.sources
                    .audio_devices
                    .iter()
                    .map(|d| d.friendly_name.clone()),
            )
            .collect()
    }

    /// Index in [`Self::mic_device_names`] of the chosen microphone.
    pub(super) fn mic_selected(&self) -> usize {
        mic_index_of(
            self.settings.last_mic_device_id.as_deref(),
            &self.sources.audio_devices,
        )
    }

    /// Starts or stops recording the session.
    pub(super) fn toggle_record(&mut self) {
        // Stopping is always possible; starting depends on the mode (R7, R8).
        if self.replay.recording_active() || self.replay.waiting_to_record() {
            self.replay.toggle_record(RecordKind::Movie);
            return;
        }
        match self.base_mode() {
            AppMode::Viewer => self.emit(AppEvent::RecordInCreator),
            AppMode::Creator if self.stream.is_active() => self.emit(AppEvent::NoTakeWhileLive),
            AppMode::Creator => self.start_take(),
            _ => self.start_recording(RecordKind::Movie),
        }
    }

    /// Records a take, of the source alone even if the mode could not give it
    /// to the buffer yet (a clip was being saved).
    fn start_take(&mut self) {
        if !self.view.clean_feed {
            self.set_clean_feed(true);
        }
        self.hand_camera_to_take();
        self.hand_voice_to_replay();
        self.replay
            .set_take_from_replay(self.settings.record_from_replay);
        self.start_recording(RecordKind::Take);
        if !self.replay.mic_on() {
            self.emit(AppEvent::TakeWithoutMic);
        }
        if self.sources.source_kind.audio_route() == AudioRoute::System {
            self.emit(AppEvent::TakeWithoutGameSound);
        }
    }

    /// Recording rides on the replay buffer's encoder: it is switched on if
    /// the user had turned it off, and the recording starts once it runs.
    fn start_recording(&mut self, kind: RecordKind) {
        if self.replay.toggle_record(kind) == RecordToggle::NeedsBuffer {
            self.settings.replay_enabled = true;
            self.sync_replay();
            self.settings_changed();
            self.replay.wait_for_buffer(kind);
        }
    }

    /// Opens or closes the microphone. It needs the replay buffer, which is
    /// what carries its audio.
    pub(super) fn set_mic(&mut self, on: bool) {
        if !on {
            self.replay.close_mic();
            return;
        }
        if !self.replay.is_on() {
            self.emit(AppEvent::ReplayIsOff);
            return;
        }
        let chosen = self.settings.last_mic_device_id.clone();
        let device = chosen.clone().or_else(|| self.automatic_mic());
        // With no microphone chosen, the one picked here follows Windows'
        // default input (see `follow_default_mic`).
        self.mic_auto = if chosen.is_none() {
            device.clone()
        } else {
            None
        };
        luminifex_domain::log_info!(
            "microphone: {}",
            device
                .as_deref()
                .and_then(|id| self
                    .sources
                    .audio_devices
                    .iter()
                    .find(|d| d.device_id == id))
                .map_or("Windows default input".to_owned(), |d| d
                    .friendly_name
                    .clone())
        );
        self.replay.open_mic(device);
    }

    /// How often the default input is looked at while the microphone follows it.
    const MIC_FOLLOW_EVERY: Duration = Duration::from_secs(3);

    /// While the microphone is on and the user has not chosen one, it follows
    /// Windows: if the default input changes (a headset is plugged in), the
    /// microphone moves to it. A microphone the user chose is left alone.
    pub(super) fn follow_default_mic(&mut self, now: Instant) {
        if !self.replay.mic_on() || self.settings.last_mic_device_id.is_some() {
            return;
        }
        if self
            .mic_checked
            .is_some_and(|at| now.saturating_duration_since(at) < Self::MIC_FOLLOW_EVERY)
        {
            return;
        }
        self.mic_checked = Some(now);
        let current = self.automatic_mic();
        if current != self.mic_auto {
            luminifex_domain::log_info!("the default input changed: the microphone follows it");
            self.set_mic(true);
        }
    }

    /// The microphone to use when the user has not chosen one: Windows'
    /// default, unless that is the capture card's own audio (see
    /// [`luminifex_domain::device::pick_microphone`]).
    pub(super) fn automatic_mic(&self) -> Option<String> {
        let default = self.sources.machine.default_capture_device();
        let game_audio = self
            .sources
            .audio_index
            .and_then(|i| self.sources.audio_devices.get(i));
        pick_microphone(
            &self.sources.audio_devices,
            default.as_ref(),
            game_audio,
            &self.sources.video_devices,
        )
        .map(|d| d.device_id.clone())
    }

    /// The longest replay this PC's memory allows, in seconds.
    pub(super) fn replay_limit(&self) -> u32 {
        settings::max_replay_seconds(self.take_video_mbps(), self.total_ram)
    }

    /// Brings a saved length that is too long for this PC down to the limit.
    pub(super) fn clamp_replay_length(&mut self) {
        self.settings.replay_seconds = self.settings.replay_seconds.min(self.replay_limit());
    }

    /// Keeps the length within what fits and tells the buffer.
    pub(super) fn apply_replay_length(&mut self) {
        self.clamp_replay_length();
        self.replay.set_keep_seconds(f64::from(
            self.settings.replay_seconds + settings::REPLAY_MARGIN_SECONDS,
        ));
    }

    /// Starts the buffer over, for a change that needs a new encoder. The
    /// microphone, which feeds the old recorder, is reopened on the new one.
    pub(super) fn restart_recorder(&mut self) {
        let (was_on, mic_on) = (self.replay.is_on(), self.replay.mic_on());
        self.replay.stop_buffer();
        self.match_replay(was_on);
        if mic_on {
            self.set_mic(true);
        }
    }

    /// Lets the user pick the folder for clips and recordings.
    pub(super) fn choose_folder(&mut self) {
        let start = self.clips_folder();
        let Some(folder) = self.host.pick_folder(&start) else {
            return; // cancelled
        };
        if !self.replay.is_writable_folder(&folder) {
            self.emit(AppEvent::FolderNotWritable);
            return;
        }
        self.settings.replay_folder = Some(folder.display().to_string());
        self.host.request_redraw();
    }

    /// Opens Explorer on the newest file saved this session, or on the folder
    /// when there is none (or it was moved).
    pub(super) fn show_saved(&self) {
        self.replay.show_saved(&self.clips_folder());
    }

    /// Folder clips are saved to.
    pub(super) fn clips_folder(&self) -> std::path::PathBuf {
        self.settings
            .replay_folder
            .as_deref()
            .map_or_else(|| self.replay.default_folder(), std::path::PathBuf::from)
    }

    pub(super) fn replay_view(&self) -> luminifex_domain::view::ReplayView {
        use luminifex_domain::view::ReplayView;
        let (save_label, record_label) = self.replay.hotkey_labels();
        let mut view = ReplayView::off(&save_label);
        view.record_hotkey = record_label;
        view.keep_seconds = self.settings.replay_seconds;
        view.bitrate_mbps = self.settings.replay_bitrate_mbps;
        view.memory_bytes =
            settings::replay_memory_bytes(self.settings.replay_seconds, self.take_video_mbps());
        view.at_limit = self.settings.replay_seconds >= self.replay_limit();
        view.folder = self.clips_folder().display().to_string();
        view.saving = self.replay.saving();
        if let Some(buffer) = self.replay.buffer_info() {
            view.state = replay_state_of(&buffer.status);
            view.buffered_seconds = buffer.buffered_seconds as f32;
            view.buffered_mb = buffer.buffered_bytes as f32 / 1e6;
        }
        view
    }

    /// What the record button shows.
    pub fn rec_view(&self) -> RecView {
        rec_view_of(
            self.replay.waiting_to_record(),
            self.replay.recording_info(),
        )
    }

    /// What the microphone controls show.
    pub(super) fn mic_view(&self) -> MicView {
        mic_view_of(self.replay.mic_status(), self.replay.mic_level())
    }

    pub(super) fn save_replay(&mut self) {
        if self.base_mode() == AppMode::Viewer && !self.replay.is_on() {
            return self.emit(AppEvent::RecordInCreator);
        }
        let folder = self.clips_folder();
        // From the clean source the clip is saved by parts (R14, D18).
        let kind = if self.view.clean_feed {
            RecordKind::Take
        } else {
            RecordKind::Movie
        };
        self.replay.set_ready_clip(self.settings.creator_ready_mp4);
        self.hand_voice_to_replay();
        self.replay
            .save_clip(&folder, f64::from(self.settings.replay_seconds), kind);
        if kind == RecordKind::Take && self.camera_without_picture() {
            self.emit(AppEvent::ClipWithoutCamera);
        }
    }

    /// Per-tick work: the hotkeys, and whatever the replay service reports.
    pub(super) fn poll_replay(&mut self) {
        let (save, record) = self.replay.take_hotkeys();
        if save {
            self.save_replay();
        }
        if record {
            self.toggle_record();
        }
        // Read even when it is ignored, so it is not left pending. In the
        // modes to play in it only counts while live (R7).
        let scene_slot = self.replay.take_scene_hotkey();
        let ignored = self.base_mode().is_player() && !self.stream.is_active();
        if let Some(slot) = scene_slot.filter(|_| !ignored) {
            let scenes = self.settings.scenes.len();
            if let Some(scene) = scene_for_slot(slot, scenes) {
                self.apply_scene_action(SceneAction::Activate(scene));
            }
        }
        let folder = self.clips_folder();
        self.replay.poll(&folder);
        let replay_events = self.replay.take_events();
        self.events.extend(replay_events);
    }
}

/// What the record button shows: "starting" while it waits for the buffer.
fn rec_view_of(waiting: bool, info: Option<RecordingInfo>) -> RecView {
    if waiting {
        return RecView {
            state: RecState::Starting,
            seconds: 0.0,
        };
    }
    let Some(info) = info else {
        return RecView::idle();
    };
    RecView {
        state: match info.state {
            RecordingState::Idle => RecState::Idle,
            RecordingState::Starting => RecState::Starting,
            RecordingState::Recording => RecState::Recording,
        },
        seconds: info.seconds as f32,
    }
}

/// What the microphone controls show for the microphone's state (`None` is off).
fn mic_view_of(status: Option<AudioStatus>, level: f32) -> MicView {
    let state = match status {
        None | Some(AudioStatus::Stopped) => MicState::Off,
        Some(AudioStatus::Starting) => MicState::Starting,
        Some(AudioStatus::Running) => MicState::Live,
        Some(AudioStatus::Disconnected(_) | AudioStatus::Failed(_)) => MicState::Unavailable,
    };
    MicView { state, level }
}

/// How the replay popover shows the state of the buffer.
fn replay_state_of(status: &RecorderStatus) -> ReplayState {
    match status {
        RecorderStatus::Starting => ReplayState::Starting,
        RecorderStatus::Recording => ReplayState::Recording,
        RecorderStatus::Unsupported(_) | RecorderStatus::Failed(_) => ReplayState::Unavailable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(state: RecordingState, seconds: f64) -> RecordingInfo {
        RecordingInfo {
            state,
            seconds,
            bytes: 0,
            low_disk: false,
        }
    }

    #[test]
    fn the_record_button_follows_the_wait_then_the_recording() {
        assert_eq!(rec_view_of(false, None), RecView::idle());
        // Waiting for the buffer wins over whatever the recorder says.
        let waiting = rec_view_of(true, Some(info(RecordingState::Idle, 0.0)));
        assert_eq!((waiting.state, waiting.seconds), (RecState::Starting, 0.0));
        let live = rec_view_of(false, Some(info(RecordingState::Recording, 12.5)));
        assert_eq!((live.state, live.seconds), (RecState::Recording, 12.5));
        assert!(rec_view_of(false, Some(info(RecordingState::Starting, 0.0))).is_on());
    }

    #[test]
    fn the_microphone_light_follows_its_state() {
        assert_eq!(mic_view_of(None, 0.0).state, MicState::Off);
        assert_eq!(
            mic_view_of(Some(AudioStatus::Starting), 0.0).state,
            MicState::Starting
        );
        assert_eq!(
            mic_view_of(Some(AudioStatus::Running), 0.4).state,
            MicState::Live
        );
        assert_eq!(mic_view_of(Some(AudioStatus::Running), 0.4).level, 0.4);
        assert_eq!(
            mic_view_of(Some(AudioStatus::Failed("x".into())), 0.0).state,
            MicState::Unavailable
        );
    }

    #[test]
    fn the_buffer_state_maps_to_the_popover_state() {
        assert_eq!(
            replay_state_of(&RecorderStatus::Starting),
            ReplayState::Starting
        );
        assert_eq!(
            replay_state_of(&RecorderStatus::Recording),
            ReplayState::Recording
        );
        assert_eq!(
            replay_state_of(&RecorderStatus::Unsupported("no encoder".into())),
            ReplayState::Unavailable
        );
    }
}
