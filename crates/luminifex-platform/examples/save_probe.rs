//! What saving a 3 minute clip by parts costs while the buffer keeps running
//! (task 0.2 of `docs/CAZA_PLAN.md`). It opens no capture card: noise pictures
//! (so the encoder really spends its bitrate) and a tone feed the recorder in
//! real time, then the clip is saved three times and its files are removed.
//!
//! Run with: `cargo run --release -p luminifex-platform --example save_probe
//! -- <folder> [seconds] [ready|take]` (with `ready`, each clip also gets its
//! `clip.mp4`; with `take`, it measures instead a take that begins with the
//! whole buffer, and with `take-now` an ordinary one to compare).

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use luminifex_domain::camera::CameraFeed;
use luminifex_domain::frame::{Frame, FrameSlot};
use luminifex_domain::frame_feed::FrameFeed;
use luminifex_domain::recording::ReplaySettings;
use luminifex_platform::recorder::{ReplayRecorder, SaveHandleExt};
use luminifex_platform::testsrc::nv12_bars;

use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::Threading::GetCurrentProcess;

const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1080;
const GAME_FPS: u32 = 60;
const CAMERA_FPS: u32 = 30;
const PICTURES: usize = 12;

/// Private memory of this process, in megabytes.
fn private_mb() -> f64 {
    let mut counters = PROCESS_MEMORY_COUNTERS {
        cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    // SAFETY: a valid pointer to a structure of the size it declares.
    let read = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, counters.cb) };
    read.map_or(0.0, |()| counters.PagefileUsage as f64 / 1e6)
}

/// Bars with their brightness replaced by noise, a different one each time.
fn noise_pictures() -> Vec<Frame> {
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    (0..PICTURES)
        .map(|_| {
            let mut frame = nv12_bars(WIDTH, HEIGHT);
            for byte in frame.data.iter_mut().take((WIDTH * HEIGHT) as usize) {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                *byte = (seed >> 24) as u8;
            }
            frame
        })
        .collect()
}

/// Publishes pictures to `slot` at `fps` until told to stop.
fn publish(slot: &FrameSlot, pictures: &[Frame], fps: u32, stop: &AtomicBool) {
    let period = Duration::from_secs_f64(1.0 / f64::from(fps));
    let start = Instant::now();
    let mut i = 0u32;
    while !stop.load(Ordering::Relaxed) {
        let due = start + period.mul_f64(f64::from(i));
        if let Some(wait) = due.checked_duration_since(Instant::now()) {
            thread::sleep(wait);
        }
        slot.publish(pictures[i as usize % pictures.len()].clone());
        i += 1;
    }
}

/// What one save did.
struct Cost {
    call_ms: f64,
    worst_wait_ms: f64,
    peak_extra_mb: f64,
    done_s: f64,
    dropped: u64,
    megabytes: f64,
    camera: bool,
}

/// Saves the last `seconds` into `folder` while watching the memory and how
/// long others wait for the buffer.
fn measure(recorder: &ReplayRecorder, seconds: f64, folder: PathBuf) -> Result<Cost, String> {
    let done = AtomicBool::new(false);
    let before = private_mb();
    let dropped = recorder.dropped_frames();
    thread::scope(|scope| {
        // Asking how much is held takes the buffer's lock.
        let waits = scope.spawn(|| {
            let mut worst = Duration::ZERO;
            while !done.load(Ordering::Relaxed) {
                let asked = Instant::now();
                let _ = recorder.buffered_seconds();
                worst = worst.max(asked.elapsed());
                thread::sleep(Duration::from_micros(500));
            }
            worst
        });
        let memory = scope.spawn(|| {
            let mut peak = before;
            while !done.load(Ordering::Relaxed) {
                peak = peak.max(private_mb());
                thread::sleep(Duration::from_millis(2));
            }
            peak
        });
        thread::sleep(Duration::from_millis(50));
        let asked = Instant::now();
        let handle = recorder.save_take(seconds, folder.clone());
        let call_ms = asked.elapsed().as_secs_f64() * 1000.0;
        let saved = handle.wait(Duration::from_secs(120));
        let done_s = asked.elapsed().as_secs_f64();
        done.store(true, Ordering::Relaxed);
        let saved = saved.ok_or("the save did not finish")??;
        let cost = Cost {
            call_ms,
            worst_wait_ms: waits.join().map_err(|_| "no waits")?.as_secs_f64() * 1000.0,
            peak_extra_mb: memory.join().map_err(|_| "no memory")? - before,
            done_s,
            dropped: recorder.dropped_frames() - dropped,
            megabytes: saved.bytes as f64 / 1e6,
            camera: folder.join("camara.mp4").exists(),
        };
        let _ = std::fs::remove_dir_all(&folder);
        Ok(cost)
    })
}

/// Starts a take with everything held, lets it run half a minute and stops it.
fn measure_take(
    recorder: &ReplayRecorder,
    folder: PathBuf,
    from_replay: bool,
) -> Result<(), String> {
    let before = private_mb();
    let dropped = recorder.dropped_frames();
    recorder.set_take_from_replay(from_replay);
    recorder.start_take(folder.clone())?;
    let mut peak = before;
    let began = Instant::now();
    let mut seen = dropped;
    while began.elapsed() < Duration::from_secs(30) {
        if recorder.dropped_frames() != seen {
            seen = recorder.dropped_frames();
            println!(
                "  {:.2} s: {} dropped so far",
                began.elapsed().as_secs_f64(),
                seen - dropped
            );
        }
        peak = peak.max(private_mb());
        thread::sleep(Duration::from_millis(5));
    }
    let running = recorder.dropped_frames() - dropped;
    let seconds = recorder.recording().seconds;
    let stopping = Instant::now();
    recorder.stop_recording();
    let outcome = loop {
        if let Some(outcome) = recorder.take_recording_result() {
            break outcome;
        }
        if stopping.elapsed() > Duration::from_secs(60) {
            return Err("the take did not end".into());
        }
        thread::sleep(Duration::from_millis(5));
    };
    let saved = outcome.result?;
    println!(
        "take (from the replay: {from_replay}): {seconds:.1} s after 30 s, peak +{:.0} MB, dropped {running} while running, closed in {:.1} s, {:.0} MB on disk",
        peak - before,
        stopping.elapsed().as_secs_f64(),
        saved.bytes as f64 / 1e6
    );
    let _ = std::fs::remove_dir_all(&folder);
    Ok(())
}

fn run(folder: PathBuf, seconds: u32, mode: &str) -> Result<(), String> {
    let (game, camera) = (
        Arc::new(FrameSlot::default()),
        Arc::new(FrameSlot::default()),
    );
    let recorder = ReplayRecorder::start_on(
        FrameFeed::Clean(Arc::clone(&game)),
        ReplaySettings {
            keep_seconds: f64::from(seconds) + 2.0,
            bitrate_mbps: 40,
            fps: GAME_FPS,
        },
    );
    recorder.set_ready_clip(mode == "ready");
    recorder.set_camera(Some(CameraFeed {
        slot: Arc::clone(&camera),
        fps: CAMERA_FPS,
        bitrate_mbps: 20,
    }));
    let pictures = noise_pictures();
    let stop = AtomicBool::new(false);
    let taps = [recorder.audio_tap(), recorder.mic_tap()];
    thread::scope(|scope| {
        scope.spawn(|| publish(&game, &pictures, GAME_FPS, &stop));
        scope.spawn(|| publish(&camera, &pictures, CAMERA_FPS, &stop));
        scope.spawn(|| {
            let block = vec![0.2f32; 480 * 2];
            while !stop.load(Ordering::Relaxed) {
                for tap in &taps {
                    tap.offer(Instant::now(), &block);
                }
                thread::sleep(Duration::from_millis(10));
            }
        });
        println!("filling the buffer with {seconds} s...");
        thread::sleep(Duration::from_secs(u64::from(seconds) + 5));
        println!(
            "held {:.1} s, {:.0} MB; private memory {:.0} MB; dropped so far {}",
            recorder.buffered_seconds(),
            recorder.buffered_bytes() as f64 / 1e6,
            private_mb(),
            recorder.dropped_frames()
        );
        if mode.starts_with("take") {
            let result = measure_take(&recorder, folder.join("take"), mode == "take");
            stop.store(true, Ordering::Relaxed);
            return result;
        }
        let result = (1..=3).try_for_each(|n| {
            let cost = measure(&recorder, f64::from(seconds), folder.join(format!("{n}")))?;
            println!(
                "save {n}: call {:.1} ms, worst wait for the buffer {:.2} ms, peak +{:.0} MB, \
                 written {:.1} s, dropped {}, {:.0} MB on disk, camera {}",
                cost.call_ms,
                cost.worst_wait_ms,
                cost.peak_extra_mb,
                cost.done_s,
                cost.dropped,
                cost.megabytes,
                cost.camera
            );
            thread::sleep(Duration::from_secs(5));
            Ok::<(), String>(())
        });
        stop.store(true, Ordering::Relaxed);
        result
    })
}

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(folder) = args.next().map(PathBuf::from) else {
        eprintln!("usage: save_probe <folder> [seconds] [ready|take]");
        std::process::exit(2);
    };
    let seconds = args.next().and_then(|s| s.parse().ok()).unwrap_or(180);
    let mode = args.next().unwrap_or_default();
    if let Err(e) = run(folder, seconds, &mode) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
