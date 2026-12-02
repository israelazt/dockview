//! Takes, on fakes: what Record asks for in each mode (R8, R12, D9).

use std::time::Duration;

use dockview_domain::events::AppEvent;
use dockview_domain::navigation::AppMode;
use dockview_domain::recording::{RecorderStatus, RecordingInfo, RecordingState};
use dockview_domain::take::RecordTarget;
use dockview_domain::view::Action;

use crate::testing::replay::idle_info;
use crate::testing::rig::Rig;

const A_TICK: Duration = Duration::from_millis(100);

fn rig_in(mode: AppMode) -> Rig {
    let mut rig = Rig::new();
    go(&mut rig, mode);
    rig
}

fn go(rig: &mut Rig, mode: AppMode) {
    rig.core.apply(Action::GoTo(mode));
}

fn record(rig: &mut Rig) {
    rig.core.apply(Action::ToggleRecord);
    rig.advance(A_TICK);
}

/// The fake recorder says a file is being written, or not.
fn says(rig: &mut Rig, state: RecordingState) {
    rig.replay.lock().unwrap().info = Some(RecordingInfo {
        state,
        ..idle_info()
    });
    rig.advance(A_TICK);
}

fn targets(rig: &Rig) -> Vec<RecordTarget> {
    rig.replay.lock().unwrap().targets.clone()
}

fn takes(rig: &Rig) -> Vec<bool> {
    targets(rig).iter().map(RecordTarget::is_take).collect()
}

fn set_up_a_stream(rig: &mut Rig) {
    rig.core
        .apply(Action::SetStreamUrl("rtmp://live.example/app".into()));
    rig.core.apply(Action::SetStreamKey("k".into()));
}

#[test]
fn recording_in_the_creator_makes_a_take_and_in_the_studio_a_movie() {
    let mut rig = rig_in(AppMode::Creator);
    record(&mut rig);
    go(&mut rig, AppMode::Studio);
    record(&mut rig);
    assert_eq!(takes(&rig), [true, false]);
}

#[test]
fn a_take_asked_for_stays_a_take_when_the_mode_changes_before_it_starts() {
    let mut rig = rig_in(AppMode::Creator);
    rig.replay.lock().unwrap().status = Some(RecorderStatus::Starting);
    record(&mut rig);
    go(&mut rig, AppMode::Studio);
    assert!(targets(&rig).is_empty(), "still waiting");
    rig.replay.lock().unwrap().status = Some(RecorderStatus::Recording);
    rig.advance(A_TICK);
    assert_eq!(takes(&rig), [true]);
}

#[test]
fn a_take_goes_on_in_the_studio_and_stops_from_there() {
    let mut rig = rig_in(AppMode::Creator);
    record(&mut rig);
    says(&mut rig, RecordingState::Recording);
    go(&mut rig, AppMode::Studio);
    record(&mut rig);
    assert_eq!(rig.replay.lock().unwrap().stops, 1);
    assert_eq!(takes(&rig), [true], "nothing else was started");
}

#[test]
fn a_take_without_microphone_starts_and_says_so() {
    let mut rig = rig_in(AppMode::Creator);
    rig.core.take_events();
    record(&mut rig);
    assert!(rig.core.take_events().contains(&AppEvent::TakeWithoutMic));
    assert_eq!(takes(&rig), [true]);

    let mut rig = rig_in(AppMode::Creator);
    rig.core.apply(Action::ToggleMic);
    rig.core.take_events();
    record(&mut rig);
    assert!(!rig.core.take_events().contains(&AppEvent::TakeWithoutMic));
}

#[test]
fn going_live_waits_for_the_take_to_end() {
    let mut rig = rig_in(AppMode::Creator);
    set_up_a_stream(&mut rig);
    rig.replay.lock().unwrap().status = Some(RecorderStatus::Starting);
    record(&mut rig);
    rig.core.take_events();
    rig.core.apply(Action::ToggleStream);
    assert!(rig.core.take_events().contains(&AppEvent::FinishTakeFirst));
    assert!(!rig.core.stream.is_active(), "waiting for its first frame");

    rig.replay.lock().unwrap().status = Some(RecorderStatus::Recording);
    rig.advance(A_TICK);
    says(&mut rig, RecordingState::Recording);
    go(&mut rig, AppMode::Studio);
    rig.core.apply(Action::ToggleStream);
    assert!(!rig.core.stream.is_active(), "recording");

    says(&mut rig, RecordingState::Idle);
    rig.core.apply(Action::ToggleStream);
    assert!(rig.core.stream.is_active());
}

#[test]
fn a_take_started_while_a_clip_is_saved_reads_the_clean_source() {
    let mut rig = rig_in(AppMode::Studio);
    rig.core.apply(Action::SaveReplay);
    go(&mut rig, AppMode::Creator);
    assert_eq!(rig.replay.lock().unwrap().feeds, [false], "the clip first");
    record(&mut rig);
    assert_eq!(rig.replay.lock().unwrap().feeds, [false, true]);
    assert_eq!(takes(&rig), [true]);
}
