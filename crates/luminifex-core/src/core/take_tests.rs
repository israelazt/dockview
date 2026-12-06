//! Takes, on fakes: what Record asks for in each mode (R8, R12, D9).

use std::time::Duration;

use luminifex_domain::events::AppEvent;
use luminifex_domain::navigation::AppMode;
use luminifex_domain::ports::Loopback;
use luminifex_domain::recording::{RecorderStatus, RecordingInfo, RecordingState};
use luminifex_domain::sources::{MonitorInfo, WindowInfo};
use luminifex_domain::take::RecordTarget;
use luminifex_domain::view::Action;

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

// -- The sound of a screen (D11) ----------------------------------------------

/// A rig in `mode` with a monitor and a window to capture.
fn with_screens(mode: AppMode) -> Rig {
    let mut rig = rig_in(mode);
    {
        let mut sources = rig.sources.lock().unwrap();
        sources.monitors = vec![MonitorInfo {
            handle: 7,
            device_name: r"\\.\DISPLAY1".into(),
            width: 1920,
            height: 1080,
            primary: true,
        }];
        sources.windows = vec![WindowInfo {
            handle: 9,
            title: "A game".into(),
            process_id: 4242,
        }];
    }
    rig.core.refresh_sources();
    rig
}

/// What is being listened to right now.
fn listening(rig: &Rig) -> Vec<Loopback> {
    let sources = rig.sources.lock().unwrap();
    sources
        .loopbacks
        .iter()
        .map(|l| l.lock().unwrap())
        .filter(|l| l.alive)
        .map(|l| l.source)
        .collect()
}

#[test]
fn the_creator_never_listens_to_the_whole_pc() {
    // Chosen before entering.
    let mut rig = with_screens(AppMode::Studio);
    rig.core.apply(Action::SelectMonitor(0));
    assert_eq!(listening(&rig), [Loopback::System]);
    go(&mut rig, AppMode::Creator);
    assert_eq!(listening(&rig), []);

    // Chosen inside.
    let mut rig = with_screens(AppMode::Creator);
    rig.core.apply(Action::SelectMonitor(0));
    assert_eq!(listening(&rig), []);

    // Chosen halfway through a take.
    let mut rig = with_screens(AppMode::Creator);
    rig.core.apply(Action::SelectWindow(0));
    record(&mut rig);
    says(&mut rig, RecordingState::Recording);
    rig.core.apply(Action::SelectMonitor(0));
    assert_eq!(listening(&rig), []);
}

#[test]
fn a_window_keeps_its_own_sound_in_the_creator() {
    let mut rig = with_screens(AppMode::Creator);
    rig.core.apply(Action::SelectWindow(0));
    assert_eq!(listening(&rig), [Loopback::Process(4242)]);
}

#[test]
fn leaving_the_creator_brings_the_sound_of_the_pc_back() {
    let mut rig = with_screens(AppMode::Creator);
    rig.core.apply(Action::SelectMonitor(0));
    go(&mut rig, AppMode::Studio);
    assert_eq!(listening(&rig), [Loopback::System]);
}

#[test]
fn a_stream_of_a_monitor_keeps_its_sound_when_the_creator_is_entered() {
    let mut rig = with_screens(AppMode::Studio);
    rig.core.apply(Action::SelectMonitor(0));
    set_up_a_stream(&mut rig);
    rig.core.apply(Action::ToggleStream);
    go(&mut rig, AppMode::Creator);
    assert_eq!(listening(&rig), [Loopback::System]);
}

#[test]
fn a_take_of_a_monitor_says_it_has_no_game_sound() {
    for (action, told) in [
        (Action::SelectMonitor(0), true),
        (Action::SelectWindow(0), false),
    ] {
        let mut rig = with_screens(AppMode::Creator);
        rig.core.apply(action);
        rig.core.take_events();
        record(&mut rig);
        let events = rig.core.take_events();
        assert_eq!(events.contains(&AppEvent::TakeWithoutGameSound), told);
    }
}

// -- What the Creator shows ----------------------------------------------------

#[test]
fn the_game_meter_follows_the_sound_and_falls() {
    let mut rig = rig_in(AppMode::Creator);
    let tap = rig
        .replay
        .lock()
        .unwrap()
        .game_tap
        .clone()
        .expect("a buffer");
    tap.offer(std::time::Instant::now(), &[0.8, -0.8]);
    rig.advance(A_TICK);
    let take = rig.core.model().take;
    assert!((take.game_level - 0.8).abs() < 0.01, "{}", take.game_level);
    assert!(take.game_sound);
    assert!(take.minutes_left.is_some_and(|m| m > 60));
    std::thread::sleep(Duration::from_millis(120));
    rig.advance(A_TICK);
    let after = rig.core.model().take.game_level;
    assert!(after < 0.7, "{after}");
}
