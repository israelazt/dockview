//! Loads the hardware H.264 encoder with synthetic pictures in real time, to
//! measure how much it takes besides what the app is doing (task 0-2 of
//! `docs/CREATOR_PLAN.md`). It opens no capture card and writes no file: what
//! comes out of the encoder is thrown away.
//!
//! Run with: `cargo run --release -p luminifex-platform --example load_encoders
//! -- <seconds> <width>x<height>@<fps>:<mbps> [more...]`

use std::sync::{Arc, Barrier};
use std::thread;
use std::time::{Duration, Instant};

use luminifex_platform::encode::{frame_duration_100ns, EncodeSettings, H264Encoder};
use luminifex_platform::mf::MfSession;
use luminifex_platform::testsrc::{nv12_bars, overlay_stripe};

const USAGE: &str = "usage: load_encoders <seconds> <width>x<height>@<fps>:<mbps> [more...]";

/// One encoder to load, as written on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Spec {
    width: u32,
    height: u32,
    fps: u32,
    mbps: u32,
}

impl Spec {
    /// Reads `1920x1080@50:12`.
    fn parse(text: &str) -> Result<Self, String> {
        let wrong = || format!("'{text}' is not <width>x<height>@<fps>:<mbps>");
        let (size, rest) = text.split_once('@').ok_or_else(wrong)?;
        let (width, height) = size.split_once('x').ok_or_else(wrong)?;
        let (fps, mbps) = rest.split_once(':').ok_or_else(wrong)?;
        let number = |part: &str| part.parse::<u32>().ok().filter(|n| *n > 0);
        let spec = Self {
            width: number(width).ok_or_else(wrong)?,
            height: number(height).ok_or_else(wrong)?,
            fps: number(fps).ok_or_else(wrong)?,
            mbps: number(mbps).ok_or_else(wrong)?,
        };
        if !spec.width.is_multiple_of(2) || !spec.height.is_multiple_of(2) {
            return Err(format!("'{text}': NV12 needs even sizes"));
        }
        Ok(spec)
    }

    fn settings(self) -> EncodeSettings {
        EncodeSettings {
            width: self.width,
            height: self.height,
            fps: self.fps,
            bitrate_bps: self.mbps.saturating_mul(1_000_000),
        }
    }

    fn name(self) -> String {
        let Self {
            width,
            height,
            fps,
            mbps,
        } = self;
        format!("{width}x{height}@{fps}:{mbps}")
    }
}

fn parse_args(args: &[String]) -> Result<(u32, Vec<Spec>), String> {
    let (seconds, specs) = args.split_first().ok_or(USAGE)?;
    let seconds = seconds
        .parse::<u32>()
        .ok()
        .filter(|s| *s > 0)
        .ok_or(USAGE)?;
    if specs.is_empty() {
        return Err(USAGE.into());
    }
    let specs = specs
        .iter()
        .map(|s| Spec::parse(s))
        .collect::<Result<_, _>>()?;
    Ok((seconds, specs))
}

/// What one encoder did.
#[derive(Debug, Default)]
struct Run {
    sent: u32,
    skipped: u32,
    /// How long each call to `encode` took, in milliseconds.
    encode_ms: Vec<f64>,
}

/// The value below which `share` of them fall; 0 for none.
fn percentile(values: &mut [f64], share: f64) -> f64 {
    values.sort_by(f64::total_cmp);
    let last = values.len().saturating_sub(1);
    let index = (share * last as f64).round() as usize;
    values.get(index).copied().unwrap_or(0.0)
}

fn report(spec: Spec, run: &mut Run) -> String {
    let total = (run.sent + run.skipped).max(1);
    format!(
        "{}: {} sent, {} skipped, {:.2} % delivered, encode ms median {:.2} p95 {:.2}",
        spec.name(),
        run.sent,
        run.skipped,
        100.0 * f64::from(run.sent) / f64::from(total),
        percentile(&mut run.encode_ms, 0.5),
        percentile(&mut run.encode_ms, 0.95),
    )
}

/// Sends frame `i` at `start + i / fps`; one that is more than a frame late
/// is skipped.
fn feed(encoder: &mut H264Encoder, spec: Spec, seconds: u32) -> Result<Run, String> {
    let base = nv12_bars(spec.width, spec.height);
    let mut frame = base.clone();
    let period = Duration::from_secs_f64(1.0 / f64::from(spec.fps));
    let start = Instant::now();
    let mut run = Run::default();
    for i in 0..seconds.saturating_mul(spec.fps) {
        let due = start + period.mul_f64(f64::from(i));
        if let Some(wait) = due.checked_duration_since(Instant::now()) {
            thread::sleep(wait);
        }
        if Instant::now().duration_since(due) > period {
            run.skipped += 1;
            continue;
        }
        frame.data.copy_from_slice(&base.data);
        overlay_stripe(&mut frame, u64::from(i));
        let timestamp = i64::from(i) * frame_duration_100ns(spec.fps);
        let before = Instant::now();
        encoder
            .encode(&frame.data, timestamp)
            .map_err(|e| format!("encoding failed at frame {i}: {e}"))?;
        run.encode_ms.push(before.elapsed().as_secs_f64() * 1000.0);
        run.sent += 1;
    }
    Ok(run)
}

/// One encoder on a thread of its own. They all start once every one has
/// tried to open.
fn load(spec: Spec, seconds: u32, ready: &Barrier) -> Result<Run, String> {
    let opened = MfSession::start()
        .and_then(|session| {
            H264Encoder::new(&session, &spec.settings()).map(|encoder| (session, encoder))
        })
        .map_err(|e| format!("the encoder did not open: {e}"));
    ready.wait();
    // The session first: what is bound last is dropped first, and the encoder
    // has to go before its session.
    let (_session, mut encoder) = opened?;
    feed(&mut encoder, spec, seconds)
}

/// Runs them all at once and prints one line for each; `false` if any failed.
fn run_all(seconds: u32, specs: &[Spec]) -> bool {
    let ready = Arc::new(Barrier::new(specs.len()));
    let threads: Vec<_> = specs
        .iter()
        .map(|&spec| {
            let ready = Arc::clone(&ready);
            (spec, thread::spawn(move || load(spec, seconds, &ready)))
        })
        .collect();
    let mut all_well = true;
    for (spec, thread) in threads {
        let result = thread
            .join()
            .unwrap_or_else(|_| Err("its thread stopped".into()));
        match result {
            Ok(mut run) => println!("{}", report(spec, &mut run)),
            Err(e) => {
                println!("{}: {e}", spec.name());
                all_well = false;
            }
        }
    }
    all_well
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (seconds, specs) = match parse_args(&args) {
        Ok(parsed) => parsed,
        Err(e) => {
            println!("{e}");
            std::process::exit(2);
        }
    };
    if !run_all(seconds, &specs) {
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(args: &[&str]) -> Vec<String> {
        args.iter().map(|a| a.to_string()).collect()
    }

    #[test]
    fn an_encoder_is_written_as_size_rate_and_megabits() {
        let spec = Spec::parse("1920x1080@50:12").unwrap();
        assert_eq!(
            spec,
            Spec {
                width: 1920,
                height: 1080,
                fps: 50,
                mbps: 12
            }
        );
        assert_eq!(spec.name(), "1920x1080@50:12");
        assert_eq!(spec.settings().bitrate_bps, 12_000_000);
    }

    #[test]
    fn what_is_not_an_encoder_is_refused() {
        for wrong in [
            "",
            "1920x1080",
            "1920x1080@50",
            "1920@50:12",
            "1920x1080:12@50",
            "1920x1080@fifty:12",
            "1920x1080@0:12",
            "1920x1080@50:0",
            "1921x1080@50:12",
        ] {
            assert!(Spec::parse(wrong).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn it_needs_a_duration_and_at_least_one_encoder() {
        let (seconds, specs) =
            parse_args(&words(&["60", "1920x1080@50:12", "1280x720@60:6"])).unwrap();
        assert_eq!((seconds, specs.len()), (60, 2));
        for wrong in [
            &[][..],
            &["60"],
            &["0", "1920x1080@50:12"],
            &["1920x1080@50:12"],
        ] {
            assert!(parse_args(&words(wrong)).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn the_report_says_what_share_was_delivered() {
        let mut run = Run {
            sent: 99,
            skipped: 1,
            encode_ms: vec![3.0, 1.0, 2.0],
        };
        assert_eq!(
            report(Spec::parse("1920x1080@50:12").unwrap(), &mut run),
            "1920x1080@50:12: 99 sent, 1 skipped, 99.00 % delivered, encode ms median 2.00 p95 3.00"
        );
    }
}
