//! Changing mode and what is running, on fakes (R1-R10 of `CREATOR_PLAN.md`).

use std::time::Duration;

use luminifex_domain::events::AppEvent;
use luminifex_domain::navigation::AppMode;
use luminifex_domain::recording::{RecordingInfo, RecordingState};
use luminifex_domain::scene::{Scene, SourceRef};
use luminifex_domain::settings::AppSettings;
use luminifex_domain::sources::WindowInfo;
use luminifex_domain::view::Action;

use crate::sources::SourceKind;
use crate::testing::replay::idle_info;
use crate::testing::rig::Rig;

fn card(link: &str) -> SourceRef {
    SourceRef::Capture {
        symbolic_link: link.into(),
    }
}

/// A scene of two layers: the main card with the webcam over it.
fn two_layers(name: &str) -> Scene {
    let mut scene = Scene::with_base(name, card("link:ugreen"));
    scene.add_layer(card("link:webcam"));
    scene
}

/// The usual devices, with `scenes` saved and the first one in use.
fn rig_with(scenes: Vec<Scene>) -> Rig {
    Rig::builder()
        .video(&[
            ("UGREEN 25173", "link:ugreen"),
            ("Integrated Camera", "link:webcam"),
        ])
        .audio(&[
            ("Microphone (Integrated Camera)", "audio:webcam"),
            ("HDMI (UGREEN 25173)", "audio:ugreen"),
        ])
        .settings(AppSettings {
            scenes,
            active_scene: Some(0),
            ..AppSettings::default()
        })
        .build()
}

/// A rig in the Studio with its scene running.
fn rig_with_scene() -> Rig {
    let mut rig = rig_with(vec![two_layers("Two")]);
    go(&mut rig, AppMode::Studio);
    rig
}

fn go(rig: &mut Rig, mode: AppMode) {
    rig.core.apply(Action::GoTo(mode));
}

/// Whether the scene is running: its compositor and its overlay are open.
fn scene_runs(rig: &Rig) -> bool {
    let compositors = rig
        .sources
        .lock()
        .unwrap()
        .compositors
        .iter()
        .filter(|c| c.lock().unwrap().alive)
        .count();
    let overlays = rig.core.scenes.overlays.len();
    assert_eq!(compositors, overlays, "a compositor goes with the overlay");
    compositors == 1
}

/// How many times the main card was opened, and the sound played.
fn opened(rig: &Rig) -> (usize, usize) {
    let sources = rig.sources.lock().unwrap();
    let main = sources
        .captures
        .iter()
        .filter(|c| c.lock().unwrap().link == "link:ugreen")
        .count();
    (main, sources.playbacks.len())
}

/// The fake recorder says a file is being written.
fn recording(rig: &mut Rig) {
    rig.replay.lock().unwrap().info = Some(RecordingInfo {
        state: RecordingState::Recording,
        ..idle_info()
    });
    rig.advance(Duration::from_millis(100));
}

/// A rig in the Creator with a recording running.
fn rig_recording() -> Rig {
    let mut rig = Rig::new();
    go(&mut rig, AppMode::Creator);
    rig.core.apply(Action::ToggleRecord);
    rig.advance(Duration::from_millis(100));
    recording(&mut rig);
    rig
}

fn buffer_on(rig: &Rig) -> bool {
    rig.core.replay.is_on()
}

fn mic_on(rig: &Rig) -> bool {
    rig.core.replay.mic_on()
}

fn go_live(rig: &mut Rig) {
    rig.core
        .apply(Action::SetStreamUrl("rtmp://live.example/app".into()));
    rig.core.apply(Action::SetStreamKey("k".into()));
    rig.core.apply(Action::ToggleStream);
}

#[test]
fn the_creator_shows_the_main_source_and_leaving_it_brings_the_scene_back() {
    let mut rig = rig_with_scene();
    assert!(scene_runs(&rig));
    go(&mut rig, AppMode::Creator);
    assert!(!scene_runs(&rig));
    assert_eq!(rig.sources.lock().unwrap().open_captures(), 1);
    assert_eq!(rig.core.model().scenes.active, Some(0), "it is remembered");
    go(&mut rig, AppMode::Viewer);
    assert!(!scene_runs(&rig), "the viewer is clean too");
    go(&mut rig, AppMode::Studio);
    assert!(scene_runs(&rig));
}

#[test]
fn pausing_and_restoring_a_scene_does_not_reopen_the_main_card() {
    let mut rig = rig_with_scene();
    let before = opened(&rig);
    go(&mut rig, AppMode::Creator);
    go(&mut rig, AppMode::Studio);
    go(&mut rig, AppMode::Creator);
    go(&mut rig, AppMode::Viewer);
    go(&mut rig, AppMode::Studio);
    assert!(scene_runs(&rig));
    assert_eq!(opened(&rig), before);
}

#[test]
fn settings_opened_from_the_creator_keep_the_clean_picture() {
    let mut rig = rig_with_scene();
    go(&mut rig, AppMode::Creator);
    go(&mut rig, AppMode::Settings);
    rig.advance(Duration::from_millis(100));
    assert!(!scene_runs(&rig));
}

#[test]
fn a_live_scene_is_left_alone_until_the_stream_ends() {
    let mut rig = rig_with_scene();
    go_live(&mut rig);
    rig.core.take_events();
    go(&mut rig, AppMode::Creator);
    assert!(scene_runs(&rig), "what is being streamed does not change");
    assert_eq!(rig.core.take_events(), [AppEvent::CreatorShowsOutput]);
    go(&mut rig, AppMode::Settings);
    go(&mut rig, AppMode::Creator);
    assert!(rig.core.take_events().is_empty(), "said once");
    rig.core.apply(Action::ToggleStream);
    rig.advance(Duration::from_millis(100));
    assert!(!scene_runs(&rig));
}

#[test]
fn a_recording_made_in_the_creator_stays_clean_in_the_studio() {
    let mut rig = rig_with_scene();
    go(&mut rig, AppMode::Creator);
    rig.core.apply(Action::ToggleRecord);
    rig.advance(Duration::from_millis(100));
    recording(&mut rig);
    go(&mut rig, AppMode::Studio);
    rig.advance(Duration::from_millis(100));
    assert!(!scene_runs(&rig));
    rig.replay.lock().unwrap().info = Some(idle_info());
    rig.advance(Duration::from_millis(100));
    assert!(scene_runs(&rig), "the scene is back once it stops");
}

#[test]
fn the_scene_hotkey_does_nothing_in_the_modes_to_play_in() {
    let mut rig = rig_with(vec![two_layers("One"), two_layers("Two")]);
    go(&mut rig, AppMode::Creator);
    rig.replay.lock().unwrap().scene_hotkey = Some(2);
    rig.advance(Duration::from_millis(100));
    assert_eq!(rig.core.model().scenes.active, Some(0));
    assert!(!scene_runs(&rig));
    assert_eq!(rig.replay.lock().unwrap().scene_hotkey, None, "not pending");
    go(&mut rig, AppMode::Viewer);
    rig.replay.lock().unwrap().scene_hotkey = Some(2);
    rig.advance(Duration::from_millis(100));
    assert_eq!(rig.core.model().scenes.active, Some(0));
    go(&mut rig, AppMode::Studio);
    rig.replay.lock().unwrap().scene_hotkey = Some(2);
    rig.advance(Duration::from_millis(100));
    assert_eq!(rig.core.model().scenes.active, Some(1));
}

#[test]
fn an_empty_scene_gives_way_to_the_main_source_outside_the_studio() {
    let mut rig = rig_with(vec![Scene::empty("Empty")]);
    go(&mut rig, AppMode::Studio);
    assert!(rig.core.sources.idle);
    go(&mut rig, AppMode::Creator);
    assert!(!rig.core.sources.idle);
    go(&mut rig, AppMode::Studio);
    assert!(rig.core.sources.idle);
}

#[test]
fn opening_the_app_in_the_viewer_says_nothing_of_the_saved_scene() {
    let mut scene = Scene::with_base("Game", card("link:ugreen"));
    scene.add_layer(SourceRef::Window {
        title: "Not open".into(),
    });
    let mut rig = rig_with(vec![scene]);
    rig.advance(Duration::from_millis(100));
    assert!(!scene_runs(&rig));
    assert!(!rig.core.take_events().contains(&AppEvent::SceneMissing));
    go(&mut rig, AppMode::Creator);
    go(&mut rig, AppMode::Viewer);
    assert!(!rig.core.take_events().contains(&AppEvent::SceneMissing));
    go(&mut rig, AppMode::Studio);
    assert!(rig.core.take_events().contains(&AppEvent::SceneMissing));
}

#[test]
fn a_scene_whose_main_source_appears_later_gets_it_in_the_studio() {
    let mut rig = rig_with(vec![Scene::with_base(
        "Game",
        SourceRef::Window {
            title: "A game".into(),
        },
    )]);
    assert!(
        !rig.core.sources.idle,
        "the viewer shows the card meanwhile"
    );
    rig.sources.lock().unwrap().windows = vec![WindowInfo {
        handle: 9,
        title: "A game".into(),
        process_id: 4242,
    }];
    rig.core.take_events();
    go(&mut rig, AppMode::Studio);
    assert!(matches!(
        rig.core.sources.source_kind,
        SourceKind::Window { handle: 9, .. }
    ));
    assert!(!rig.core.take_events().contains(&AppEvent::SceneMissing));
}

#[test]
fn the_viewer_does_not_run_the_replay_and_the_creator_does() {
    let mut rig = Rig::new();
    assert!(!buffer_on(&rig));
    go(&mut rig, AppMode::Creator);
    assert!(buffer_on(&rig));
    go(&mut rig, AppMode::Viewer);
    assert!(!buffer_on(&rig));
}

#[test]
fn going_to_the_viewer_keeps_the_choice_of_the_replay() {
    let mut rig = Rig::new();
    go(&mut rig, AppMode::Studio);
    go(&mut rig, AppMode::Viewer);
    let saved = rig.saved_soon().expect("saved");
    assert!(saved.replay_enabled);
}

#[test]
fn a_recording_survives_the_change_to_the_viewer_and_the_buffer_stops_after_it() {
    let mut rig = rig_recording();
    go(&mut rig, AppMode::Viewer);
    rig.advance(Duration::from_millis(100));
    assert!(buffer_on(&rig));
    assert_eq!(rig.replay.lock().unwrap().stops, 0);
    rig.replay.lock().unwrap().info = Some(idle_info());
    rig.advance(Duration::from_millis(100));
    assert!(!buffer_on(&rig));
}

#[test]
fn the_streams_microphone_survives_the_change_to_the_viewer() {
    let mut rig = Rig::new();
    go(&mut rig, AppMode::Studio);
    go_live(&mut rig);
    rig.core.apply(Action::ToggleMic);
    rig.core.take_events();
    go(&mut rig, AppMode::Viewer);
    rig.advance(Duration::from_millis(100));
    assert!(buffer_on(&rig) && mic_on(&rig));
    assert_eq!(rig.core.take_events(), [AppEvent::MicStillOpen]);
}

#[test]
fn the_microphone_comes_back_with_the_creator() {
    let mut rig = Rig::new();
    go(&mut rig, AppMode::Creator);
    rig.core.apply(Action::ToggleMic);
    go(&mut rig, AppMode::Viewer);
    assert!(!mic_on(&rig));
    go(&mut rig, AppMode::Creator);
    assert!(mic_on(&rig));
    assert_eq!(rig.replay.lock().unwrap().mics_opened.len(), 2);
    // Turned off by the user, it stays off.
    go(&mut rig, AppMode::Viewer);
    rig.core.apply(Action::ToggleReplay);
    rig.core.apply(Action::ToggleReplay);
    go(&mut rig, AppMode::Creator);
    assert!(!mic_on(&rig));
}

#[test]
fn a_new_encoder_while_live_keeps_the_buffer_and_opens_the_microphone_once() {
    use luminifex_domain::settings::RecordingQuality;
    let mut rig = Rig::new();
    go(&mut rig, AppMode::Studio);
    go_live(&mut rig);
    rig.core.apply(Action::ToggleMic);
    go(&mut rig, AppMode::Viewer);
    go(&mut rig, AppMode::Settings);
    rig.core.apply(Action::SetQuality(RecordingQuality::Normal));
    assert!(buffer_on(&rig) && mic_on(&rig));
    let world = rig.replay.lock().unwrap();
    assert_eq!((world.buffers_started, world.mics_opened.len()), (2, 2));
}

#[test]
fn the_record_hotkey_in_the_viewer_starts_nothing_but_stops_a_recording() {
    let mut rig = Rig::new();
    rig.replay.lock().unwrap().hotkeys = (false, true);
    rig.advance(Duration::from_millis(100));
    assert!(rig.core.take_events().contains(&AppEvent::RecordInCreator));
    assert!(!buffer_on(&rig) && !rig.core.rec_is_on());

    let mut rig = rig_recording();
    go(&mut rig, AppMode::Viewer);
    rig.replay.lock().unwrap().hotkeys = (false, true);
    rig.advance(Duration::from_millis(100));
    assert_eq!(rig.replay.lock().unwrap().stops, 1);
}

#[test]
fn the_clip_hotkey_in_the_viewer_says_where_clips_are_made() {
    let mut rig = Rig::new();
    rig.replay.lock().unwrap().hotkeys = (true, false);
    rig.advance(Duration::from_millis(100));
    assert!(rig.core.take_events().contains(&AppEvent::RecordInCreator));
    assert!(rig.replay.lock().unwrap().saves.is_empty());
}

#[test]
fn no_recording_starts_in_the_creator_while_live() {
    let mut rig = Rig::new();
    go(&mut rig, AppMode::Studio);
    go_live(&mut rig);
    go(&mut rig, AppMode::Creator);
    rig.core.take_events();
    rig.core.apply(Action::ToggleRecord);
    assert_eq!(rig.core.take_events(), [AppEvent::NoTakeWhileLive]);
    assert!(!rig.core.rec_is_on());
}

#[test]
fn between_the_creator_and_the_studio_the_buffer_is_not_restarted() {
    let mut rig = Rig::new();
    go(&mut rig, AppMode::Creator);
    go(&mut rig, AppMode::Studio);
    go(&mut rig, AppMode::Settings);
    go(&mut rig, AppMode::Studio);
    go(&mut rig, AppMode::Creator);
    assert_eq!(rig.replay.lock().unwrap().buffers_started, 1);
}

// -- Which pictures the buffer reads (R11) ------------------------------------

#[test]
fn the_creator_records_the_clean_source_and_the_studio_the_output() {
    let mut rig = rig_with(vec![two_layers("Two")]);
    go(&mut rig, AppMode::Creator);
    go(&mut rig, AppMode::Studio);
    go(&mut rig, AppMode::Creator);
    let world = rig.replay.lock().unwrap();
    assert_eq!(world.feeds, [true, false, true]);
    assert_eq!(world.buffers_started, 1, "the buffer goes on");
}

#[test]
fn the_feed_does_not_change_while_live_or_recording() {
    let mut rig = rig_recording();
    go(&mut rig, AppMode::Studio);
    rig.advance(Duration::from_millis(100));
    assert_eq!(rig.replay.lock().unwrap().feeds, [true]);
    rig.replay.lock().unwrap().info = Some(idle_info());
    rig.advance(Duration::from_millis(100));
    assert_eq!(rig.replay.lock().unwrap().feeds, [true, false]);

    go_live(&mut rig);
    go(&mut rig, AppMode::Creator);
    assert_eq!(rig.replay.lock().unwrap().feeds, [true, false]);
}
