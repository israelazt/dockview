//! Building the core and starting it: the devices and the first source.

use super::*;
use luminifex_domain::scene::{Scene, SourceRef};

impl Core {
    pub fn new(
        slot: Arc<FrameSlot>,
        settings: AppSettings,
        ports: Ports,
        cli: Cli,
        system_lang: Lang,
    ) -> Self {
        let system = ports.system;
        // The synthetic source has no devices; the real machine lists them.
        let DeviceLists {
            video: video_devices,
            audio: audio_devices,
        } = if cli.test_pattern {
            DeviceLists::default()
        } else {
            ports.sources.devices()
        };
        let test_pattern = cli.test_pattern;
        let preview = cli.ui_preview;
        // The main source has a slot of its own that forwards to the output
        // one, so a scene can start or stop without restarting anything.
        let input_slot = Arc::new(FrameSlot::new());
        input_slot.set_forward(Some(Arc::clone(&slot)));
        let mut settings = settings;
        if preview {
            settings.scenes = preview_scenes();
            settings.active_scene = Some(0);
        }
        if cli.open_studio {
            settings.studio_open = true;
        }
        // The Studio is remembered; the Creator never is, and only the command
        // line opens on it.
        let start_mode = if let Some(mode) = cli.mode {
            mode
        } else if settings.studio_open {
            AppMode::Studio
        } else if cli.mic || cli.record {
            AppMode::Creator
        } else {
            AppMode::Viewer
        };
        let player = if start_mode.is_player() {
            start_mode
        } else {
            AppMode::Viewer
        };
        let edit_layers = cli.edit_layers || cli.demo == Some(crate::core::Demo::MoveLayers);
        let mut app = Self {
            slot,
            scenes: ScenesService::new(),
            camera: CameraService::new(),
            sources: SourcesService::new(ports.sources, video_devices, audio_devices, input_slot),
            settings,
            storage: SettingsStorage::new(ports.settings),
            view: ViewState {
                rendered: 0,
                video_size: (0, 0),
                fullscreen: false,
                exclusion: None,
                system_appearance: Appearance::Dark,
                system_lang,
                mode: start_mode,
                player,
                before_settings: luminifex_domain::navigation::AppMode::Viewer,
                scene_paused: false,
                scene_base_missing: false,
                clean_feed: start_mode == AppMode::Creator,
                layer_selected: edit_layers.then_some(1),
                scene_editing: edit_layers,
                window_hidden: false,
                last_screenshot: None,
                layer_undo: Vec::new(),
                edit_pending: None,
            },
            measures: Measurements {
                stats: Stats::default(),
                sink: ports.stats_sink,
                telemetry: Telemetry::new(Arc::clone(&system)),
                auto: AutoSwitch::new(),
            },
            cli,
            host: ports.host,
            replay: ReplayService::new(ports.replay),
            resident: ResidentService::new(ports.capture_hotkeys, ports.tray),
            stream: StreamService::new(ports.stream, ports.secrets),
            stills: StillService::new(ports.stills),
            voice: VoiceService::new(ports.voice),
            take_watching: Default::default(),
            stream_health: HealthMonitor::default(),
            mic_auto: None,
            mic_checked: None,
            mic_paused: false,
            total_ram: system.total_ram_bytes(),
            events: Vec::new(),
        };

        if test_pattern {
            // The preview exists for screenshots, which must be the same every
            // time: one picture a second keeps the moving stripe at its start.
            let fps = if preview { 1 } else { 30 };
            app.sources.open_test_pattern(fps);
            if preview {
                app.install_preview_devices();
            }
            app.start_cli_scene();
            app.finish_startup();
            return app;
        }

        // Restore the last devices, else the first video device and the audio
        // device whose name matches it.
        let video = pick_video(
            &app.sources.video_devices,
            app.cli.video.as_deref(),
            app.settings.last_video_device_symbolic_link.as_deref(),
        );
        let matched_audio = app.sources.match_audio(video);
        let audio = pick_audio(
            &app.sources.audio_devices,
            app.settings.last_audio_device_id.as_deref(),
            matched_audio,
        );

        app.select_video(video);
        app.select_audio(audio);
        app.refresh_sources();
        app.restore_screen();
        let chose_main =
            app.cli.video.is_some() || app.cli.screen.is_some() || app.cli.capture_window.is_some();
        match startup_scene(
            app.cli.pip.is_some(),
            chose_main,
            app.cli.ui_preview,
            app.settings.active_scene,
        ) {
            StartupScene::FromCommandLine => app.start_cli_scene(),
            StartupScene::Saved(index) if start_mode.is_player() => {
                app.start_with_scene_waiting(index);
            }
            StartupScene::Saved(index) => app.activate_scene(Some(index)),
            StartupScene::None => {}
        }
        app.finish_startup();
        app
    }

    /// The last steps of starting: the hotkeys and the replay buffer, then the
    /// microphone and the recording if the command line asked for them.
    fn finish_startup(&mut self) {
        self.start_replay_services();
        self.start_voice();
        self.follow_mode();
        self.maintain_resident();
        if self.cli.mic {
            self.set_mic(true);
        }
        if self.cli.record {
            self.toggle_record();
        }
    }

    /// Fake devices so the interface can be explored without hardware.
    pub(super) fn install_preview_devices(&mut self) {
        let video = |name: &str, link: &str| VideoDevice {
            friendly_name: name.into(),
            symbolic_link: link.into(),
        };
        let audio = |name: &str, id: &str| AudioDevice {
            friendly_name: name.into(),
            device_id: id.into(),
        };
        self.sources.video_devices = vec![
            video("UGREEN 25173", "preview:video:0"),
            video("Integrated Camera", "preview:video:1"),
        ];
        self.sources.audio_devices = vec![
            audio("HDMI (UGREEN 25173)", "preview:audio:0"),
            audio("Microphone (Integrated Camera)", "preview:audio:1"),
            audio("Desktop Microphone (RØDE NT-USB Mini)", "preview:audio:2"),
        ];
        self.sources.video_index = Some(0);
        self.sources.audio_index = Some(0);
    }
}

/// Two scenes for the interface preview, so the Scenes section has something to
/// show (nothing runs: a preview only draws).
fn preview_scenes() -> Vec<Scene> {
    let screen = SourceRef::Monitor {
        device_name: r"\\.\DISPLAY1".into(),
    };
    let mut game = Scene::with_base("Juego + cámara", screen.clone());
    game.add_layer(SourceRef::Window {
        title: "Mi juego".into(),
    });
    vec![game, Scene::with_base("Solo pantalla", screen)]
}
