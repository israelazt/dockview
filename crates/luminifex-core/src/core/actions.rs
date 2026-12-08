//! What the user asks for (clicks and keys) and what the controls are shown.

use super::*;

impl Core {
    /// Tells the user something happened; it is shown on the next tick.
    pub(super) fn emit(&mut self, event: AppEvent) {
        self.events.push(event);
    }

    pub(super) fn change_volume(&mut self, delta: f32) {
        self.settings.volume = settings::step_volume(self.settings.volume, delta);
        self.sources.set_volume(self.settings.volume);
        self.settings_changed();
    }

    pub(super) fn change_offset(&mut self, delta_ms: i32) {
        self.settings.audio_offset_ms =
            settings::step_audio_offset(self.settings.audio_offset_ms, delta_ms);
        self.sources.set_offset_ms(self.settings.audio_offset_ms);
        self.settings_changed();
    }

    pub(super) fn cycle_preset(&mut self) {
        self.settings.render_preset = next_preset(self.settings.render_preset);
        self.host.set_render_preset(self.settings.render_preset);
        self.settings_changed();
    }

    /// Enters or leaves full screen.
    pub fn set_fullscreen(&mut self, on: bool) {
        self.view.fullscreen = on;
        self.host.set_fullscreen(on);
        self.settings_changed();
    }

    /// Something in the settings changed. It is written on a following tick,
    /// at most twice a second, so dragging a slider is not a write per pixel.
    pub(super) fn settings_changed(&mut self) {
        self.storage.changed();
    }

    /// Writes the settings now. The window calls it when it closes.
    pub fn save_settings(&mut self) {
        if self.cli.ui_preview {
            self.storage.discard();
            return;
        }
        self.settings.was_fullscreen = self.view.fullscreen;
        if self.storage.save(&self.settings) {
            self.emit(AppEvent::SettingsNotSaved);
        }
    }

    /// Writes the settings if they changed and it has been long enough since
    /// the last write.
    pub(super) fn flush_settings(&mut self, now: Instant) {
        if self.storage.is_due(now) {
            self.save_settings();
            self.storage.mark_handled(now);
        }
    }

    pub(super) fn theme_mode(&self) -> ThemeMode {
        self.cli.theme.unwrap_or(self.settings.theme)
    }

    pub(super) fn lang_mode(&self) -> LangMode {
        self.cli.lang.unwrap_or(self.settings.language)
    }

    /// Snapshot of everything the controls display.
    pub fn model(&self) -> Model {
        let status = status_kind(self.sources.video_state());
        let resolution =
            resolution_label(self.view.video_size, self.measures.telemetry.shown_fps());
        let appearance = self.theme_mode().resolve(self.view.system_appearance);
        let names = |devices: &[String]| devices.to_vec();
        let mut model = Model {
            theme: Theme::for_appearance(appearance),
            lang: self.lang_mode().resolve(self.view.system_lang),
            status,
            resolution,
            volume: self.settings.volume,
            sync_ms: self.settings.audio_offset_ms,
            fullscreen: self.view.fullscreen,
            // The names shown can differ from the ones Windows gives (aliases).
            video_devices: names(
                &self
                    .sources
                    .video_devices
                    .iter()
                    .map(|d| {
                        device_names::display_name(
                            &d.symbolic_link,
                            &d.friendly_name,
                            &self.settings.device_aliases,
                        )
                    })
                    .collect::<Vec<_>>(),
            ),
            video_selected: self.sources.video_index,
            audio_devices: names(
                &self
                    .sources
                    .audio_devices
                    .iter()
                    .map(|d| d.friendly_name.clone())
                    .collect::<Vec<_>>(),
            ),
            audio_selected: self.sources.audio_index,
            settings: self.settings_view(),
            mode: self.view.mode,
            snip: luminifex_domain::snap::ENABLED,
            replay: self.replay_view(),
            mic_devices: self.mic_device_names(self.lang_mode().resolve(self.view.system_lang)),
            mic_selected: Some(self.mic_selected()),
            mic: self.mic_view(),
            rec: self.rec_view(),
            take: self.take_view(),
            camera: self.camera_view(),
            voice: self.voice_view(),
            sources: self
                .sources
                .view(self.lang_mode().resolve(self.view.system_lang)),
            scenes: self.scenes_view(self.lang_mode().resolve(self.view.system_lang)),
            stream: self.stream_view(),
            nav: self.nav_view(),
            hud: self.settings.hud,
        };
        if let (true, Some(demo)) = (self.cli.ui_preview, self.cli.demo) {
            preview::apply_demo(&mut model, demo);
        }
        model
    }

    /// Applies a change requested through the controls.
    pub fn apply(&mut self, action: Action) {
        match action {
            Action::SetVolume(volume) => {
                self.settings.volume = volume;
                self.sources.set_volume(volume);
            }
            Action::SetSync(ms) => {
                self.settings.audio_offset_ms = ms;
                self.sources.set_offset_ms(ms);
            }
            Action::Scene(action) => {
                self.apply_scene_action(action);
                return;
            }
            Action::RenameScene(index, name) => {
                self.rename_scene(index, &name);
                return;
            }
            Action::ToggleFullscreen => {
                self.set_fullscreen(!self.view.fullscreen);
                return;
            }
            Action::SelectVideo(index) => {
                self.select_video(Some(index));
                // Follow the new video device with its matching audio.
                if let Some(audio) = self.sources.match_audio(Some(index)) {
                    self.select_audio(Some(audio));
                }
            }
            Action::SelectAudio(index) => self.select_audio(Some(index)),
            Action::ToggleReplay if self.replay.recording_active() => {
                // Turning the buffer off would cut the recording short.
                self.emit(AppEvent::StopRecordingFirst);
                return;
            }
            Action::ToggleReplay => {
                self.settings.replay_enabled = !self.settings.replay_enabled;
                self.sync_replay();
                self.emit(if self.settings.replay_enabled {
                    AppEvent::ReplayOn
                } else {
                    AppEvent::ReplayOff
                });
            }
            Action::GoTo(tab) => {
                self.go_to(tab);
                return;
            }
            Action::ToggleHud => self.settings.hud = !self.settings.hud,
            a @ (Action::SelectCamera(_) | Action::ToggleCameraView | Action::CameraDelay(_)) => {
                self.apply_camera(a);
                return;
            }
            Action::Capture => {
                if !luminifex_domain::snap::ENABLED {
                    return;
                }
                self.host.start_capture(self.settings.capture.mode);
                return;
            }
            Action::TakeStill => {
                self.take_still();
                return;
            }
            Action::ToggleStream => {
                self.toggle_stream();
                return;
            }
            Action::SetStreamUrl(url) => {
                self.settings.stream.url = url.trim().to_string();
            }
            Action::SetStreamKey(key) => {
                self.set_stream_key(&key);
                return; // the key is not part of the settings
            }
            Action::SetStreamFps(fps) => {
                self.settings.stream.fps = fps.clamp(
                    luminifex_domain::stream_settings::MIN_FPS,
                    luminifex_domain::stream_settings::MAX_FPS,
                );
            }
            Action::SetStreamKbps(kbps) => {
                self.settings.stream.video_kbps = kbps.clamp(
                    luminifex_domain::stream_settings::MIN_KBPS,
                    luminifex_domain::stream_settings::MAX_KBPS,
                );
            }
            Action::SelectMonitor(index) => {
                if let Some(monitor) = self.sources.monitors.get(index) {
                    let (handle, name) = (monitor.handle, monitor.device_name.clone());
                    self.start_screen(CaptureTarget::Monitor(handle), SourceKind::Monitor(handle));
                    self.settings.last_monitor = Some(index as u32);
                    self.settings.last_monitor_name = Some(name);
                }
            }
            Action::SelectWindow(index) => {
                if let Some(window) = self.sources.windows.get(index).cloned() {
                    self.start_screen(
                        CaptureTarget::Window(window.handle),
                        SourceKind::Window {
                            handle: window.handle,
                            pid: window.process_id,
                        },
                    );
                    self.settings.last_monitor = None;
                    self.settings.last_monitor_name = None;
                }
            }
            Action::ToggleRecord => {
                self.toggle_record();
                return;
            }
            Action::ToggleMic => {
                let on = !self.replay.mic_on();
                self.set_mic(on);
                if self.replay.mic_on() == on {
                    self.emit(if on {
                        AppEvent::MicOn
                    } else {
                        AppEvent::MicOff
                    });
                }
                return; // the microphone always starts off; nothing to save
            }
            Action::SelectMic(index) => {
                self.settings.last_mic_device_id =
                    mic_device_id(index, &self.sources.audio_devices);
                if self.replay.mic_on() {
                    // Reopen on the new device.
                    self.set_mic(false);
                    self.set_mic(true);
                }
            }
            Action::ReplayLength(delta) => {
                self.settings.replay_seconds =
                    settings::step_replay_seconds(self.settings.replay_seconds, delta);
                self.apply_replay_length();
            }
            Action::SetMicChoice(choice) => self.set_mic_choice(choice),
            Action::SaveReplay => {
                self.save_replay();
                return;
            }
            Action::OpenReplayFolder => {
                self.show_saved();
                return;
            }
            Action::ChooseFolder => self.choose_folder(),
            Action::SetQuality(quality) => {
                if self.replay.recording_active() {
                    // A new encoder would cut the recording short.
                    self.emit(AppEvent::StopRecordingFirst);
                    return;
                }
                if self.settings.replay_bitrate_mbps != quality.mbps() {
                    self.settings.replay_bitrate_mbps = quality.mbps();
                    self.clamp_replay_length();
                    if self.replay.is_on() {
                        self.restart_recorder();
                        self.emit(AppEvent::QualityChanged);
                    }
                }
            }
            Action::OpenStats => {
                // The interface shows the Statistics section of the Studio.
                self.open_studio();
                return;
            }
            Action::ToggleStudio => {
                self.toggle_studio();
                return;
            }
            Action::OpenStudio => {
                self.open_studio();
                return;
            }
            Action::SetSceneTransition(transition) => {
                self.settings.scene_transition = transition;
            }
            Action::SetTransitionMs(ms) => {
                self.settings.scene_transition_ms = ms.clamp(
                    luminifex_domain::settings::MIN_TRANSITION_MS,
                    luminifex_domain::settings::MAX_TRANSITION_MS,
                );
            }
            Action::ToggleCanvasSnap => {
                self.settings.canvas_snap = !self.settings.canvas_snap;
            }
            Action::ToggleCanvasGrid => {
                self.settings.canvas_grid = !self.settings.canvas_grid;
            }
            Action::Settings(change) => self.apply_settings(change),
        }
        self.settings_changed();
    }

    /// Carries out what a key asked for.
    pub fn on_key(&mut self, command: KeyCommand) {
        // Undo, the audio sync and the choice of the source belong to the
        // Studio: in the viewer and in Settings they do nothing.
        let studio_only = matches!(
            command,
            KeyCommand::Undo
                | KeyCommand::SyncEarlier
                | KeyCommand::SyncLater
                | KeyCommand::NextVideo
                | KeyCommand::NextAudio
        );
        if studio_only && self.view.mode != AppMode::Studio {
            return;
        }
        // In the layer editor the arrows push the chosen layer instead.
        if self.view.scene_editing && self.view.layer_selected.is_some() {
            let step = match command {
                KeyCommand::SyncEarlier => Some((-1, 0)),
                KeyCommand::SyncLater => Some((1, 0)),
                KeyCommand::VolumeUp => Some((0, -1)),
                KeyCommand::VolumeDown => Some((0, 1)),
                _ => None,
            };
            if let Some((dx, dy)) = step {
                self.nudge_layer(dx, dy);
                return;
            }
        }
        match command {
            KeyCommand::Undo => self.undo_layer_edit(),
            KeyCommand::ToggleFullscreen => self.set_fullscreen(!self.view.fullscreen),
            KeyCommand::Escape => {
                // The layer editor goes first, then full screen, then the panel.
                if self.view.scene_editing {
                    self.view.scene_editing = false;
                } else if self.view.fullscreen {
                    self.set_fullscreen(false);
                } else {
                    self.leave_mode();
                }
            }
            KeyCommand::ToggleStudio => self.toggle_studio(),
            KeyCommand::VolumeUp => self.change_volume(VOLUME_STEP),
            KeyCommand::VolumeDown => self.change_volume(-VOLUME_STEP),
            KeyCommand::SyncEarlier => self.change_offset(-OFFSET_STEP_MS),
            KeyCommand::SyncLater => self.change_offset(OFFSET_STEP_MS),
            KeyCommand::CyclePreset => self.cycle_preset(),
            KeyCommand::TakeStill => self.take_still(),
            KeyCommand::ToggleHud => {
                self.settings.hud = !self.settings.hud;
                self.settings_changed();
            }
            KeyCommand::NextVideo => {
                let next = next_index(self.sources.video_index, self.sources.video_devices.len());
                self.select_video(next);
                // Follow the new video device with its matching audio.
                if let Some(audio) = self.sources.match_audio(next) {
                    self.select_audio(Some(audio));
                }
                self.settings_changed();
            }
            KeyCommand::NextAudio => {
                let next = next_index(self.sources.audio_index, self.sources.audio_devices.len());
                self.select_audio(next);
                self.settings_changed();
            }
        }
    }
}
