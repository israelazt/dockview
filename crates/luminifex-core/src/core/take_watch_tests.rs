//! What a take is missing, on fakes (D21): what is said and what is shown.

use std::time::Duration;

use luminifex_domain::audio_status::AudioStatus;
use luminifex_domain::events::AppEvent;
use luminifex_domain::navigation::AppMode;
use luminifex_domain::recording::{RecordingInfo, RecordingState};
use luminifex_domain::sources::{CaptureStatus, MonitorInfo};
use luminifex_domain::take_trouble::TakeTroubles;
use luminifex_domain::view::Action;

use super::camera_tests::{go, rig, rig_in_a_take, A_TICK, CAMERA};
use crate::testing::replay::idle_info;
use crate::testing::rig::Rig;
use crate::testing::sources::running_capture;

const SECOND: Duration = Duration::from_secs(1);

/// Makes the capture of the card `link` opened last report `status`.
fn reports(rig: &Rig, link: &str, status: CaptureStatus) {
    let sources = rig.sources.lock().unwrap();
    let capture = sources
        .captures
        .iter()
        .rev()
        .find(|c| c.lock().unwrap().link == link)
        .expect("the card was opened");
    capture.lock().unwrap().status = status;
}

/// Lets more than the second a trouble needs to count go by.
fn a_while(rig: &mut Rig) {
    rig.advance(A_TICK);
    rig.advance(SECOND);
}

/// What was said since the last time, of what a take watch says.
fn said(rig: &mut Rig) -> Vec<AppEvent> {
    use AppEvent::*;
    rig.core
        .take_events()
        .into_iter()
        .filter(|e| {
            matches!(
                e,
                TakeGameLost | TakeGameBack | TakeCameraLost | TakeCameraBack
            )
        })
        .collect()
}

fn shown(rig: &Rig) -> TakeTroubles {
    rig.core.model().take.troubles
}

fn recorder_says(rig: &Rig, state: RecordingState) {
    rig.replay.lock().unwrap().info = Some(RecordingInfo {
        state,
        ..idle_info()
    });
}

/// The card of the main source of the usual rig.
const GAME: &str = "link:ugreen";

#[test]
fn a_game_that_drops_in_a_take_is_said_and_so_is_its_return() {
    let mut rig = rig_in_a_take();
    a_while(&mut rig);
    assert_eq!(said(&mut rig), []);
    reports(&rig, GAME, CaptureStatus::Starting);
    rig.advance(A_TICK);
    assert!(!shown(&rig).game, "not yet");
    rig.advance(SECOND);
    assert!(shown(&rig).game);
    assert_eq!(said(&mut rig), [AppEvent::TakeGameLost]);
    reports(&rig, GAME, running_capture());
    rig.advance(A_TICK);
    assert!(!shown(&rig).game);
    assert_eq!(said(&mut rig), [AppEvent::TakeGameBack]);
}

#[test]
fn a_camera_that_drops_in_a_take_is_said_and_so_is_its_return() {
    let mut rig = rig_in_a_take();
    a_while(&mut rig);
    reports(&rig, CAMERA, CaptureStatus::Starting);
    a_while(&mut rig);
    assert!(shown(&rig).camera);
    assert_eq!(said(&mut rig), [AppEvent::TakeCameraLost]);
    reports(&rig, CAMERA, running_capture());
    rig.advance(A_TICK);
    assert!(!shown(&rig).camera);
    assert_eq!(said(&mut rig), [AppEvent::TakeCameraBack]);
}

#[test]
fn a_take_started_without_the_camera_shows_it_without_saying_it_twice() {
    let mut rig = rig();
    go(&mut rig, AppMode::Creator);
    reports(&rig, CAMERA, CaptureStatus::Starting);
    rig.core.apply(Action::ToggleRecord);
    rig.advance(A_TICK);
    recorder_says(&rig, RecordingState::Recording);
    a_while(&mut rig);
    assert!(shown(&rig).camera);
    let events = rig.core.take_events();
    assert!(events.contains(&AppEvent::TakeWithoutCamera));
    assert!(!events.contains(&AppEvent::TakeCameraLost));
    // Once it has come, losing it is news.
    reports(&rig, CAMERA, running_capture());
    rig.advance(A_TICK);
    assert_eq!(said(&mut rig), [AppEvent::TakeCameraBack]);
    reports(&rig, CAMERA, CaptureStatus::Starting);
    a_while(&mut rig);
    assert_eq!(said(&mut rig), [AppEvent::TakeCameraLost]);
}

#[test]
fn a_microphone_turned_off_by_hand_is_not_a_trouble() {
    let mut rig = rig_in_a_take();
    rig.core.apply(Action::ToggleMic);
    a_while(&mut rig);
    rig.core.apply(Action::ToggleMic);
    a_while(&mut rig);
    assert!(!shown(&rig).mic);
}

#[test]
fn a_microphone_that_goes_away_is() {
    let mut rig = rig_in_a_take();
    rig.core.apply(Action::ToggleMic);
    rig.advance(A_TICK);
    rig.replay.lock().unwrap().mic_status = Some(AudioStatus::Disconnected("unplugged".into()));
    a_while(&mut rig);
    assert!(shown(&rig).mic);
    assert_eq!(said(&mut rig), [], "it has a notice of its own");
}

#[test]
fn a_monitor_without_game_sound_is_not_a_trouble() {
    let mut rig = rig();
    go(&mut rig, AppMode::Creator);
    rig.sources.lock().unwrap().monitors = vec![MonitorInfo {
        handle: 7,
        device_name: r"\\.\DISPLAY1".into(),
        width: 1920,
        height: 1080,
        primary: true,
    }];
    rig.core.refresh_sources();
    rig.core.apply(Action::SelectMonitor(0));
    rig.core.apply(Action::ToggleRecord);
    rig.advance(A_TICK);
    recorder_says(&rig, RecordingState::Recording);
    a_while(&mut rig);
    assert!(!rig.core.model().take.game_sound);
    assert!(!shown(&rig).game_sound);
}

#[test]
fn outside_a_take_nothing_is_watched() {
    let mut rig = rig();
    go(&mut rig, AppMode::Creator);
    reports(&rig, GAME, CaptureStatus::Starting);
    a_while(&mut rig);
    assert_eq!(shown(&rig), TakeTroubles::default());
    assert_eq!(said(&mut rig), []);
}

#[test]
fn a_movie_of_the_studio_is_not_watched() {
    let mut rig = rig();
    go(&mut rig, AppMode::Studio);
    rig.core.apply(Action::ToggleRecord);
    rig.advance(A_TICK);
    recorder_says(&rig, RecordingState::Recording);
    reports(&rig, GAME, CaptureStatus::Starting);
    a_while(&mut rig);
    assert_eq!(shown(&rig), TakeTroubles::default());
    assert_eq!(said(&mut rig), []);
}

#[test]
fn ending_a_take_clears_its_troubles() {
    let mut rig = rig_in_a_take();
    reports(&rig, GAME, CaptureStatus::Starting);
    a_while(&mut rig);
    assert!(shown(&rig).game);
    said(&mut rig);
    recorder_says(&rig, RecordingState::Idle);
    reports(&rig, GAME, running_capture());
    rig.advance(A_TICK);
    assert_eq!(shown(&rig), TakeTroubles::default());
    assert_eq!(said(&mut rig), []);
}
