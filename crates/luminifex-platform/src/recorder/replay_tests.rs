//! The buffer across a signal that goes away: kept when the picture comes back
//! the same, started over when it is another.

use super::tests::video_samples;
use super::*;
use crate::scratch::Scratch;
use crate::test_support::hardware_or_skip;
use crate::testsrc::TestSource;

/// A buffer of 20 s over a slot that a test source can come and go from.
fn buffer() -> Option<(ReplayRecorder, Arc<FrameSlot>, TestSource)> {
    if !hardware_or_skip("a hardware H.264 encoder") {
        return None;
    }
    let slot = Arc::new(FrameSlot::new());
    let source = TestSource::start(Arc::clone(&slot), 640, 360, 30);
    let recorder = ReplayRecorder::start(
        Arc::clone(&slot),
        ReplaySettings {
            keep_seconds: 20.0,
            bitrate_mbps: 4,
            fps: 30,
        },
    );
    thread::sleep(Duration::from_secs(3));
    if let RecorderStatus::Unsupported(why) = recorder.status() {
        luminifex_domain::log_warn!("skipped: {why}");
        return None;
    }
    Some((recorder, slot, source))
}

#[test]
fn a_signal_that_comes_back_the_same_keeps_the_buffer() {
    let Some((recorder, slot, source)) = buffer() else {
        return;
    };
    drop(source);
    thread::sleep(Duration::from_secs(3));
    let _back = TestSource::start(slot, 640, 360, 30);
    thread::sleep(Duration::from_secs(2));
    assert!(!recorder.take_restarted());
    let held = recorder.buffered_seconds();
    assert!(held > 7.0, "{held}");
}

#[test]
fn a_new_format_empties_the_buffer_and_says_so() {
    let Some((recorder, slot, source)) = buffer() else {
        return;
    };
    assert!(!recorder.take_restarted(), "starting is not starting over");
    drop(source);
    let _other = TestSource::start(slot, 320, 240, 30);
    thread::sleep(Duration::from_secs(2));
    assert!(recorder.take_restarted());
    assert!(!recorder.take_restarted(), "said once");
    let held = recorder.buffered_seconds();
    assert!(held < 3.0, "{held}");
}

#[test]
fn a_clip_across_a_gap_lasts_what_the_clock_says() {
    let Some((recorder, slot, source)) = buffer() else {
        return;
    };
    drop(source);
    thread::sleep(Duration::from_secs(3));
    let _back = TestSource::start(slot, 640, 360, 30);
    thread::sleep(Duration::from_secs(2));
    let dir = Scratch::new("clip-gap");
    let path = dir.path().join("gap.mp4");
    let saved = recorder
        .save(7.0, path.clone())
        .wait(Duration::from_secs(20))
        .expect("finished")
        .expect("saved");
    assert!(saved.seconds >= 7.0, "{saved:?}");
    let (_, played) = video_samples(&path).expect("the video opens");
    assert!(
        (played - saved.seconds).abs() <= 0.1,
        "{played} {}",
        saved.seconds
    );
}
