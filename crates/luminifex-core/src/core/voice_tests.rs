//! The voice of the Creator's takes and clips, from the button to Dictifex.

use std::path::PathBuf;
use std::time::Duration;

use luminifex_domain::events::AppEvent;
use luminifex_domain::navigation::AppMode;
use luminifex_domain::recording::{EndReason, RecordingOutcome, SavedClip};
use luminifex_domain::view::Action;
use luminifex_domain::voice_clean::{MicChoice, Readiness, Strength, Version};

use crate::testing::rig::Rig;
use crate::testing::voice::report;

/// A Creator with the microphone choice made.
fn creator(choice: MicChoice) -> Rig {
    let mut rig = Rig::new();
    rig.core.apply(Action::GoTo(AppMode::Creator));
    rig.core.apply(Action::SetMicChoice(choice));
    rig.advance(Duration::from_millis(100));
    rig.core.take_events();
    rig
}

/// What a recorder says when a take ends well, with or without microphone.
fn take_ended(rig: &Rig, mic: bool) {
    let mut world = rig.replay.lock().unwrap();
    let video = world.started.last().expect("a recording").clone();
    world.outcomes.push_back(RecordingOutcome {
        result: Ok(SavedClip {
            path: video,
            mic,
            ..SavedClip::default()
        }),
        reason: EndReason::Stopped,
        continues: false,
    });
}

/// Records a take, from the button to its end.
fn record_a_take(rig: &mut Rig, mic: bool) {
    rig.core.apply(Action::ToggleRecord);
    rig.advance(Duration::from_millis(100));
    take_ended(rig, mic);
    rig.advance(Duration::from_millis(100));
}

/// Lets the pause before a cleaning go by.
fn wait(rig: &mut Rig) {
    rig.advance(Duration::from_secs(3));
    rig.advance(Duration::from_secs(3));
}

fn started(rig: &Rig) -> Vec<PathBuf> {
    let voice = rig.voice.lock().unwrap();
    voice.started.iter().map(|(f, _)| f.clone()).collect()
}

#[test]
fn with_direct_nothing_is_cleaned_and_nothing_is_asked() {
    let mut rig = creator(MicChoice::Direct);
    let looked = rig.voice.lock().unwrap().looked;
    record_a_take(&mut rig, true);
    wait(&mut rig);
    let voice = rig.voice.lock().unwrap();
    assert!(voice.started.is_empty() && voice.finished.is_empty());
    assert_eq!((voice.asked, voice.looked), (0, looked));
}

#[test]
fn a_take_with_dictifex_is_cleaned_when_it_closes() {
    let mut rig = creator(MicChoice::Dictifex);
    rig.core.apply(Action::ToggleRecord);
    wait(&mut rig);
    assert!(started(&rig).is_empty(), "not while it records");
    take_ended(&rig, true);
    rig.advance(Duration::from_millis(100));
    wait(&mut rig);
    let folder = rig.replay.lock().unwrap().targets[0].video_path();
    assert_eq!(started(&rig), vec![folder.parent().unwrap().to_owned()]);
    assert_eq!(rig.core.model().voice.progress, Some((1, 1)));
    rig.voice.lock().unwrap().result = Some(Ok(report()));
    rig.advance(Duration::from_millis(100));
    assert!(rig.core.take_events().contains(&AppEvent::VoiceCleaned));
    assert_eq!(rig.core.model().voice.progress, None);
}

#[test]
fn a_clip_by_parts_with_dictifex_is_cleaned_when_it_is_saved() {
    let mut rig = creator(MicChoice::Dictifex);
    rig.core.apply(Action::SaveReplay);
    let folder = rig.replay.lock().unwrap().clip_folders[0].1.clone();
    *rig.replay.lock().unwrap().save_result.lock().unwrap() = Some(Ok(SavedClip {
        path: folder.join("juego.mp4"),
        mic: true,
        ..SavedClip::default()
    }));
    rig.advance(Duration::from_millis(100));
    wait(&mut rig);
    assert_eq!(started(&rig), vec![folder]);
}

#[test]
fn changing_the_choice_while_recording_affects_the_next_take() {
    let mut rig = creator(MicChoice::Dictifex);
    rig.core.apply(Action::ToggleRecord);
    rig.advance(Duration::from_millis(100));
    rig.core.apply(Action::SetMicChoice(MicChoice::Direct));
    take_ended(&rig, true);
    rig.advance(Duration::from_millis(100));
    wait(&mut rig);
    assert_eq!(started(&rig).len(), 1, "this one was asked with Dictifex");
    rig.voice.lock().unwrap().result = Some(Ok(report()));
    rig.advance(Duration::from_millis(100));
    record_a_take(&mut rig, true);
    wait(&mut rig);
    assert_eq!(started(&rig).len(), 1, "the next one was not");
}

#[test]
fn a_take_without_microphone_is_not_cleaned() {
    let mut rig = creator(MicChoice::Dictifex);
    record_a_take(&mut rig, false);
    wait(&mut rig);
    assert!(started(&rig).is_empty());
    assert!(!rig.core.take_events().contains(&AppEvent::VoiceCleanFailed));
}

#[test]
fn a_movie_in_the_studio_is_never_cleaned() {
    let mut rig = creator(MicChoice::Dictifex);
    rig.core.apply(Action::GoTo(AppMode::Studio));
    record_a_take(&mut rig, true);
    rig.core.apply(Action::SaveReplay);
    *rig.replay.lock().unwrap().save_result.lock().unwrap() = Some(Ok(SavedClip {
        path: "clips/clip.mp4".into(),
        mic: true,
        ..SavedClip::default()
    }));
    wait(&mut rig);
    assert!(started(&rig).is_empty());
}

#[test]
fn a_take_that_failed_is_not_cleaned() {
    let mut rig = creator(MicChoice::Dictifex);
    rig.core.apply(Action::ToggleRecord);
    rig.advance(Duration::from_millis(100));
    rig.replay
        .lock()
        .unwrap()
        .outcomes
        .push_back(RecordingOutcome {
            result: Err("disk".into()),
            reason: EndReason::Failed,
            continues: false,
        });
    rig.advance(Duration::from_millis(100));
    wait(&mut rig);
    assert!(started(&rig).is_empty());
}

#[test]
fn the_options_chosen_in_settings_reach_dictifex() {
    let mut rig = creator(MicChoice::Dictifex);
    let mut options = rig.core.model().settings.clean;
    options.noise = Strength::Strong;
    rig.core.apply(Action::Settings(
        luminifex_domain::settings_view::SettingsAction::SetCleanOptions(options),
    ));
    record_a_take(&mut rig, true);
    wait(&mut rig);
    assert_eq!(rig.voice.lock().unwrap().started[0].1, options);
    assert_eq!(rig.saved_soon().unwrap().voice.clean, options);
}

#[test]
fn dictifex_cannot_be_chosen_when_it_is_missing() {
    let mut rig = Rig::new();
    rig.voice.lock().unwrap().readiness = Readiness::Missing;
    rig.core.apply(Action::SetMicChoice(MicChoice::Dictifex));
    assert_eq!(rig.core.model().voice.mic, MicChoice::Direct);
    assert_eq!(rig.core.model().voice.readiness, Some(Readiness::Missing));
    assert!(rig.core.take_events().contains(&AppEvent::DictifexMissing));
}

#[test]
fn an_old_dictifex_says_how_to_update() {
    let mut rig = Rig::new();
    let old = Readiness::Old(Version(0, 1, 0));
    rig.voice.lock().unwrap().readiness = old;
    rig.core.apply(Action::SetMicChoice(MicChoice::Dictifex));
    assert_eq!(rig.core.model().voice.mic, MicChoice::Direct);
    assert_eq!(rig.core.model().settings.dictifex, Some(old));
    assert!(rig.core.take_events().contains(&AppEvent::DictifexOld));
}

#[test]
fn the_choice_is_saved_in_the_settings() {
    let mut rig = creator(MicChoice::Dictifex);
    assert_eq!(rig.saved_soon().unwrap().voice.mic, MicChoice::Dictifex);
}

#[test]
fn a_dictifex_that_is_gone_leaves_the_direct_microphone_and_keeps_the_choice() {
    let mut settings = luminifex_domain::settings::AppSettings::default();
    settings.voice.mic = MicChoice::Dictifex;
    let mut rig = Rig::builder().settings(settings).build();
    rig.voice.lock().unwrap().readiness = Readiness::Missing;
    rig.core.apply(Action::SetMicChoice(MicChoice::Dictifex));
    assert_eq!(rig.core.model().voice.mic, MicChoice::Direct);
    // Installed again, it is back without choosing it again.
    assert_eq!(rig.saved_soon().unwrap().voice.mic, MicChoice::Dictifex);
}
