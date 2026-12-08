//! Save clip, on fakes: by parts from the clean source and one movie
//! otherwise (D18, R14).

use std::sync::{Arc, Mutex};
use std::time::Duration;

use luminifex_domain::events::AppEvent;
use luminifex_domain::navigation::AppMode;
use luminifex_domain::ports::Loopback;
use luminifex_domain::recording::{RecordingInfo, RecordingState, SavedClip};
use luminifex_domain::settings::AppSettings;
use luminifex_domain::settings_view::SettingsAction;
use luminifex_domain::sources::{CaptureStatus, MonitorInfo};
use luminifex_domain::view::Action;

use crate::testing::replay::idle_info;
use crate::testing::rig::Rig;
use crate::testing::sources::running_capture;

const A_TICK: Duration = Duration::from_millis(100);

fn go(rig: &mut Rig, mode: AppMode) {
    rig.core.apply(Action::GoTo(mode));
}

fn rig_in(mode: AppMode) -> Rig {
    let mut rig = Rig::new();
    go(&mut rig, mode);
    rig
}

/// Saves a clip and lets it finish; says how many were saved so far, by parts
/// and as one movie.
fn clip(rig: &mut Rig) -> (usize, usize) {
    rig.core.apply(Action::SaveReplay);
    rig.advance(A_TICK);
    let saved = SavedClip {
        path: "clips/clip.mp4".into(),
        frames: 1,
        seconds: 1.0,
        bytes: 1,
        ..SavedClip::default()
    };
    *rig.replay.lock().unwrap().save_result.lock().unwrap() = Some(Ok(saved));
    rig.advance(A_TICK);
    rig.replay
        .lock()
        .unwrap()
        .save_result
        .lock()
        .unwrap()
        .take();
    let world = rig.replay.lock().unwrap();
    (world.clip_folders.len(), world.saves.len())
}

#[test]
fn saving_a_clip_in_the_creator_makes_a_folder_and_in_the_studio_a_movie() {
    let mut rig = rig_in(AppMode::Creator);
    assert_eq!(clip(&mut rig), (1, 0));
    go(&mut rig, AppMode::Studio);
    assert_eq!(clip(&mut rig), (1, 1));
}

#[test]
fn a_clip_saved_from_settings_follows_the_mode_it_came_from() {
    let mut rig = rig_in(AppMode::Creator);
    go(&mut rig, AppMode::Settings);
    assert_eq!(clip(&mut rig), (1, 0));
    go(&mut rig, AppMode::Studio);
    go(&mut rig, AppMode::Settings);
    assert_eq!(clip(&mut rig), (1, 1));
}

#[test]
fn a_clip_saved_in_the_studio_during_a_take_is_by_parts() {
    let mut rig = rig_in(AppMode::Creator);
    rig.core.apply(Action::ToggleRecord);
    rig.advance(A_TICK);
    rig.replay.lock().unwrap().info = Some(RecordingInfo {
        state: RecordingState::Recording,
        ..idle_info()
    });
    rig.advance(A_TICK);
    go(&mut rig, AppMode::Studio);
    assert_eq!(clip(&mut rig), (1, 0));
}

#[test]
fn while_live_a_clip_from_the_creator_is_the_movie_of_the_output() {
    let mut rig = rig_in(AppMode::Studio);
    rig.core
        .apply(Action::SetStreamUrl("rtmp://live.example/app".into()));
    rig.core.apply(Action::SetStreamKey("k".into()));
    rig.core.apply(Action::ToggleStream);
    go(&mut rig, AppMode::Creator);
    assert_eq!(clip(&mut rig), (0, 1));
}

#[test]
fn the_sound_of_the_pc_is_cut_before_the_buffer_turns_clean() {
    let mut rig = rig_in(AppMode::Studio);
    rig.sources.lock().unwrap().monitors = vec![MonitorInfo {
        handle: 7,
        device_name: r"\.\DISPLAY1".into(),
        width: 1920,
        height: 1080,
        primary: true,
    }];
    rig.core.refresh_sources();
    rig.core.apply(Action::SelectMonitor(0));
    let sources = Arc::clone(&rig.sources);
    // Whether the PC was being listened to as the buffer changed pictures.
    let heard = Arc::new(Mutex::new(Vec::new()));
    let noted = Arc::clone(&heard);
    rig.replay.lock().unwrap().at_feed = Some(Box::new(move || {
        let listening = sources.lock().unwrap().loopbacks.iter().any(|l| {
            let l = l.lock().unwrap();
            l.alive && l.source == Loopback::System
        });
        noted.lock().unwrap().push(listening);
    }));
    go(&mut rig, AppMode::Creator);
    assert_eq!(*heard.lock().unwrap(), [false]);
}

/// A rig with a camera chosen, whose capture reports `status`.
fn rig_with_camera(mode: AppMode, status: CaptureStatus) -> Rig {
    let mut rig = Rig::builder()
        .video(&[
            ("UGREEN 25173", "link:ugreen"),
            ("Integrated Camera", "link:webcam"),
        ])
        .settings(AppSettings {
            camera_device: Some("link:webcam".into()),
            ..AppSettings::default()
        })
        .build();
    go(&mut rig, AppMode::Creator);
    rig.advance(A_TICK);
    let capture = rig.sources.lock().unwrap().last_capture();
    capture.lock().unwrap().status = status;
    go(&mut rig, mode);
    rig.advance(A_TICK);
    rig
}

/// What is said on saving a clip.
fn said(rig: &mut Rig) -> Vec<AppEvent> {
    rig.core.take_events();
    clip(rig);
    rig.core.take_events()
}

#[test]
fn a_clip_without_the_cameras_picture_says_so() {
    let mut rig = rig_with_camera(AppMode::Creator, CaptureStatus::Starting);
    let events = said(&mut rig);
    assert!(events.contains(&AppEvent::ClipWithoutCamera));
    assert!(events.contains(&AppEvent::ClipSaving));
    assert!(events.contains(&AppEvent::ClipSaved));

    let mut rig = rig_with_camera(AppMode::Creator, running_capture());
    assert!(!said(&mut rig).contains(&AppEvent::ClipWithoutCamera));
}

#[test]
fn a_clip_of_the_studio_says_nothing_of_the_camera() {
    let mut rig = rig_with_camera(AppMode::Studio, CaptureStatus::Starting);
    let events = said(&mut rig);
    assert!(events.contains(&AppEvent::ClipSaved));
    assert!(!events.contains(&AppEvent::ClipWithoutCamera));
}

#[test]
fn the_user_is_told_once_when_the_replay_starts_over() {
    let mut rig = rig_in(AppMode::Creator);
    rig.advance(A_TICK);
    rig.core.take_events();
    rig.replay.lock().unwrap().restarted = true;
    rig.advance(A_TICK);
    rig.advance(A_TICK);
    let told = rig
        .core
        .take_events()
        .into_iter()
        .filter(|e| *e == AppEvent::ReplayRestarted)
        .count();
    assert_eq!(told, 1);
}

#[test]
fn the_ready_clip_follows_the_setting() {
    let mut rig = rig_in(AppMode::Creator);
    rig.advance(A_TICK);
    clip(&mut rig);
    assert_eq!(rig.replay.lock().unwrap().ready_clip, Some(true));
    rig.core
        .apply(Action::Settings(SettingsAction::SetReadyClip(false)));
    clip(&mut rig);
    assert_eq!(rig.replay.lock().unwrap().ready_clip, Some(false));
}

#[test]
fn a_take_is_named_for_when_its_footage_begins() {
    let mut rig = rig_in(AppMode::Creator);
    rig.advance(A_TICK);
    rig.core.apply(Action::ToggleRecord);
    rig.advance(A_TICK);
    {
        let world = rig.replay.lock().unwrap();
        assert!(!world.take_from_replay);
        assert_eq!(world.take_folders_ago, [Duration::ZERO]);
    }

    let mut rig = rig_in(AppMode::Creator);
    rig.advance(A_TICK);
    rig.core
        .apply(Action::Settings(SettingsAction::SetRecordFromReplay(true)));
    rig.core.apply(Action::ToggleRecord);
    rig.advance(A_TICK);
    let world = rig.replay.lock().unwrap();
    assert!(world.take_from_replay);
    // The fake buffer holds 12.5 s.
    assert_eq!(world.take_folders_ago, [Duration::from_millis(12_500)]);
}
