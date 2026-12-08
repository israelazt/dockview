//! The application core. Each file here is one responsibility of `Core`; the
//! decisions themselves live in the modules next to this one (`replay_service`,
//! `auto_switch`, `telemetry`, `sources`) and are tested without a window.

/// What the scenes service needs to run the compositor, borrowed from the
/// fields it lives in, so `self.scenes` can be borrowed mutably at the same time.
macro_rules! scene_env {
    ($core:expr) => {
        $crate::scenes_service::SceneEnv {
            machine: &*$core.sources.machine,
            input_slot: &$core.sources.input_slot,
            slot: &$core.slot,
        }
    };
}

mod actions;
mod api;
mod camera;
#[cfg(test)]
mod camera_buffer_tests;
#[cfg(test)]
mod camera_tests;
#[cfg(test)]
mod clip_tests;
mod devices;
mod follow_mode;
#[cfg(test)]
mod follow_mode_tests;
mod helpers;
mod nav;
#[cfg(test)]
mod nav_tests;
mod overlays;
mod preview;
mod replay;
mod resident;
#[cfg(test)]
mod resident_tests;
mod scene_actions;
#[cfg(test)]
mod scene_empty_tests;
mod scene_layer_changes;
mod scene_runtime;
#[cfg(test)]
mod scene_tests;
#[cfg(test)]
mod scene_tools_tests;
mod scene_transition;
mod settings_actions;
mod sources;
mod startup;
mod stats;
mod still;
#[cfg(test)]
mod still_tests;
mod stream;
#[cfg(test)]
mod stream_tests;
#[cfg(test)]
mod take_tests;
mod take_view;
mod take_watch;
#[cfg(test)]
mod take_watch_tests;
#[cfg(test)]
mod tests;
mod voice;
#[cfg(test)]
mod voice_tests;

pub use preview::Demo;

use std::sync::Arc;
use std::time::{Duration, Instant};

use helpers::{mic_device_id, mic_index_of, next_index, next_preset, resolution_label};
use luminifex_domain::audio_status::AudioStatus;
use luminifex_domain::broadcast::{SecretStore, StreamMachine};
use luminifex_domain::device::{pick_microphone, AudioDevice, DeviceLists, VideoDevice};
use luminifex_domain::device_names;
use luminifex_domain::diagnostics::{diagnose, Finding, Snapshot, VideoState};
use luminifex_domain::events::AppEvent;
use luminifex_domain::frame::FrameSlot;
use luminifex_domain::i18n::{self, Lang, LangModeExt};
use luminifex_domain::navigation::AppMode;
use luminifex_domain::ports::{
    CaptureHotkeys, Host, ReplayMachine, SourceMachine, StatsSink, StillOutput, SystemProbe,
    VoiceCleaner,
};
use luminifex_domain::recording::{RecorderStatus, RecordingInfo, RecordingState, ReplaySettings};
use luminifex_domain::settings::{
    self, AppSettings, LangMode, RenderPreset, SettingsStore, ThemeMode, VideoModePref,
};
use luminifex_domain::sources::{CaptureOptions, CaptureTarget, ScreenOptions};
use luminifex_domain::stats::Stats;
use luminifex_domain::stream::StreamInfo;
use luminifex_domain::stream_health::HealthMonitor;
use luminifex_domain::theme::{Appearance, Theme, ThemeModeExt};
use luminifex_domain::tray::TrayHost;
use luminifex_domain::view::{Action, MicState, MicView, Model, RecState, RecView, ReplayState};

use crate::auto_switch::{AutoSwitch, SwitchEvent};
use crate::camera_service::CameraService;
use crate::cli::Cli;
use crate::keys::KeyCommand;
use crate::replay_service::{RecordToggle, ReplayService};
use crate::resident_service::ResidentService;
use crate::scenes_service::ScenesService;
use crate::settings_storage::SettingsStorage;
use crate::sources::{
    find_window, monitor_to_restore, pick_audio, pick_video, reconcile, startup_scene, status_kind,
    Reconnect, SourceKind, StartupScene,
};
use crate::sources_service::{Maintained, Source, SourcesService};
use crate::still_service::StillService;
use crate::stream_service::StreamService;
use crate::telemetry::{Rates, Telemetry};
use crate::voice_service::VoiceService;

/// How often the lists of monitors and windows are refreshed while shown.
pub const SOURCES_REFRESH: Duration = Duration::from_millis(1500);
/// Volume change per key press.
const VOLUME_STEP: f32 = 0.05;
/// Audio offset change per key press, in milliseconds.
const OFFSET_STEP_MS: i32 = 10;

/// Everything the application needs from the machine, behind ports. The real
/// ones are made by the binary; tests pass fakes.
pub struct Ports {
    /// Where the settings are saved.
    pub settings: Box<dyn SettingsStore>,
    /// The replay buffer, the microphone, the hotkeys and the clips folder.
    pub replay: Box<dyn ReplayMachine>,
    /// The capture cards, screens, audio and the scene compositor.
    pub sources: Box<dyn SourceMachine>,
    /// CPU, memory and installed RAM.
    pub system: Arc<dyn SystemProbe>,
    /// Where the measurements are logged, when asked for.
    pub stats_sink: Option<Box<dyn StatsSink>>,
    /// The window.
    pub host: Box<dyn Host>,
    /// The global hotkey that starts a screenshot.
    pub capture_hotkeys: Box<dyn CaptureHotkeys>,
    /// The tray icon.
    pub tray: Box<dyn TrayHost>,
    /// Going live.
    pub stream: Box<dyn StreamMachine>,
    /// Where the stream key is kept.
    pub secrets: Box<dyn SecretStore>,
    /// Where the pictures of the game go.
    pub stills: Arc<dyn StillOutput>,
    /// The program that cleans voices (Dictifex).
    pub voice: Box<dyn VoiceCleaner>,
}

/// The state and the services of the application. The binary creates one,
/// feeds it what happens (frames, ticks, actions, keys) and draws its model.
pub struct Core {
    /// What the viewer, the replay and the recording read.
    slot: Arc<FrameSlot>,
    /// The scene that is running and the change to another (see
    /// `scenes_service`).
    scenes: ScenesService,
    /// The devices, the monitors and the windows, the main source and the
    /// machine they are started on (see `sources_service`).
    sources: SourcesService,
    /// The Creator's camera (see `camera_service`).
    camera: CameraService,
    settings: AppSettings,
    /// When to write the settings to disk, and what to do when that fails.
    storage: SettingsStorage,
    /// What the window shows and knows about itself.
    view: ViewState,
    /// What is measured once a second and acted on.
    measures: Measurements,
    cli: Cli,
    /// Instant replay, clips, recording and the microphone (see `replay_service`).
    replay: ReplayService,
    /// The capture hotkey and the tray icon (see `resident_service`).
    resident: ResidentService,
    /// Going live (see `stream_service`).
    stream: StreamService,
    /// The picture of the game being taken (see `still_service`).
    stills: StillService,
    /// The voices waiting to be cleaned (see `voice_service`).
    voice: VoiceService,
    /// What the take being recorded is missing (see `take_watch`).
    take_watching: take_watch::TakeWatching,
    /// Judges how the stream's connection is doing.
    stream_health: HealthMonitor,
    /// The microphone Core picked by itself (the user had not chosen one),
    /// to notice when Windows' default input changes.
    mic_auto: Option<String>,
    /// When the default input was last looked at.
    mic_checked: Option<Instant>,
    /// The microphone was closed because the mode stopped the replay buffer,
    /// which carries it: it opens again with the buffer.
    mic_paused: bool,
    /// Installed RAM, which caps the replay length.
    total_ram: u64,
    /// What happened since the last tick, to be shown (see `toast_for`).
    events: Vec<AppEvent>,
    /// What the application asks of the window (the real one, or none in tests).
    host: Box<dyn Host>,
}

/// What the window shows and knows about itself.
struct ViewState {
    /// Pictures shown so far.
    rendered: u64,
    /// The size of the last picture shown.
    video_size: (u32, u32),
    fullscreen: bool,
    /// What the window's exclusion from captures was last set to.
    exclusion: Option<bool>,
    /// The system's light or dark setting, which `auto` follows.
    system_appearance: Appearance,
    system_lang: Lang,
    /// The tab chosen in the navigation row while the panel is open.
    /// The mode that is on (the Studio panel is open in every mode but the
    /// viewer).
    mode: luminifex_domain::navigation::AppMode,
    /// The last mode to play in (see `AppMode::is_player`): where the Studio
    /// goes back to.
    player: luminifex_domain::navigation::AppMode,
    /// Where Settings was opened from (it goes back there when it is left).
    before_settings: luminifex_domain::navigation::AppMode,
    /// The active scene is stopped to show the main source clean (see
    /// `follow_mode`).
    scene_paused: bool,
    /// The waiting scene never got its main source.
    scene_base_missing: bool,
    /// The buffer reads the source alone, not the output (R11).
    clean_feed: bool,
    /// The layer of the active scene the editor works on.
    layer_selected: Option<usize>,
    /// The layer editor is on, over the picture.
    scene_editing: bool,
    /// The window is hidden: Luminifex is only in the tray.
    window_hidden: bool,
    /// The file of the last screenshot, if it was saved.
    last_screenshot: Option<std::path::PathBuf>,
    /// Where layers were before the editor moved them, most recent last: (the
    /// scene, the layer, its rectangle).
    layer_undo: Vec<(usize, usize, luminifex_domain::scene::NormRect)>,
    /// The layer the editor holds, until its first change commits it to
    /// `layer_undo`.
    edit_pending: Option<(usize, usize, luminifex_domain::scene::NormRect)>,
}

/// What is measured once a second and acted on (see `stats`).
struct Measurements {
    /// The last measurements, shown by the statistics panel.
    stats: Stats,
    /// Where they are logged, when asked for.
    sink: Option<Box<dyn StatsSink>>,
    /// The once-a-second counters (see `telemetry`).
    telemetry: Telemetry,
    /// The automatic move to a compressed mode (see `auto_switch`).
    auto: AutoSwitch,
}

impl Drop for Core {
    /// Whatever was changed last is not lost when the program ends.
    fn drop(&mut self) {
        if self.storage.is_dirty() {
            self.save_settings();
        }
    }
}
