//! Changing mode and what is running, on fakes (R1-R10 of `CREATOR_PLAN.md`).

use std::time::Duration;

use dockview_domain::events::AppEvent;
use dockview_domain::navigation::AppMode;
use dockview_domain::recording::RecordingState;
use dockview_domain::scene::{Scene, SourceRef};
use dockview_domain::settings::AppSettings;
use dockview_domain::view::Action;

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

fn rig_with_scene() -> Rig {
    rig_with(vec![two_layers("Two")])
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
    rig.replay.lock().unwrap().info = Some(dockview_domain::recording::RecordingInfo {
        state: RecordingState::Recording,
        ..idle_info()
    });
    rig.advance(Duration::from_millis(100));
    go(&mut rig, AppMode::Studio);
    rig.advance(Duration::from_millis(100));
    assert!(!scene_runs(&rig));
    rig.replay.lock().unwrap().info = Some(idle_info());
    rig.advance(Duration::from_millis(100));
    assert!(scene_runs(&rig), "the scene is back once it stops");
}

#[test]
fn the_scene_hotkey_does_nothing_in_the_creator() {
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
    assert_eq!(rig.core.model().scenes.active, Some(1));
}

#[test]
fn an_empty_scene_gives_way_to_the_main_source_in_the_creator() {
    let mut rig = rig_with(vec![Scene::empty("Empty")]);
    assert!(rig.core.sources.idle);
    go(&mut rig, AppMode::Creator);
    assert!(!rig.core.sources.idle);
    go(&mut rig, AppMode::Viewer);
    assert!(rig.core.sources.idle);
}
