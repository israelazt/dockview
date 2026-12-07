//! Command-line options.
//!
//! ```text
//! luminifex.exe [--test-pattern] [--ui-preview] [--theme auto|dark|light]
//!              [--lang auto|en|es] [--scale N] [--open-studio]
//!              [--stats] [--mode viewer|creator|studio|settings]
//!              [--window-size WxH] [--demo STATE]
//!              [--log-stats FILE.csv] [--video NAME]
//!              [--screenshot FILE.png] [--pip SOURCE] [--pip-size N]
//! ```
//!
//! `--pip` draws a second source in the bottom-right corner of the picture
//! (a scene of two layers): `video:NAME`, `monitor:N` or `window:TEXT`.

use std::path::PathBuf;

use luminifex_domain::i18n::LangMode;
use luminifex_domain::navigation::AppMode;
use luminifex_domain::snap::{SnapJob, SnapTarget, MAX_DELAY_SECS};
use luminifex_domain::theme::ThemeMode;

use crate::core::Demo;

/// A source to draw in the corner of the picture.
#[derive(Debug, Clone, PartialEq)]
pub enum PipSpec {
    /// The capture device whose name contains this text.
    Video(String),
    /// The monitor at this position (0 is the primary).
    Monitor(usize),
    /// The first window whose title contains this text.
    Window(String),
}

impl PipSpec {
    /// Parses `kind:value`.
    pub fn parse(text: &str) -> Result<Self, String> {
        let (kind, value) = text
            .split_once(':')
            .ok_or_else(|| format!("--pip needs kind:value, e.g. monitor:1 (got '{text}')"))?;
        if value.is_empty() {
            return Err(format!("--pip {kind}: needs a value"));
        }
        match kind {
            "video" => Ok(Self::Video(value.to_owned())),
            "window" => Ok(Self::Window(value.to_owned())),
            "monitor" => value
                .parse()
                .map(Self::Monitor)
                .map_err(|_| format!("--pip monitor: '{value}' is not a number")),
            other => Err(format!(
                "--pip: unknown kind '{other}' (use video, monitor or window)"
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Cli {
    /// Show the synthetic colour bars instead of a capture device.
    pub test_pattern: bool,
    /// Show the interface mock-up over the test pattern; no devices are used.
    pub ui_preview: bool,
    /// Forces a theme for this run without changing the saved preference.
    pub theme: Option<ThemeMode>,
    /// Forces a language for this run without changing the saved preference.
    pub lang: Option<LangMode>,
    /// Overrides the Windows display scale for the interface and window size.
    pub scale: Option<f32>,
    /// Start with the Studio side panel open.
    pub open_studio: bool,
    /// A screenshot to take instead of opening the window (`--snap`).
    pub snap: Option<SnapJob>,
    /// Start with the window hidden, in the tray (`--tray`).
    pub tray: bool,
    /// Print the version and leave (`--version`).
    pub version: bool,
    /// Start with the layer editor on, the second layer chosen (for the
    /// interface preview and tests).
    pub edit_layers: bool,
    /// Start with this section of the Studio panel unfolded (`sources`,
    /// `scenes`, `audio`, `recording`, `settings` or `stats`).
    pub studio_section: Option<String>,
    /// Start with the microphone on (for tests and screenshots; it is off by default).
    pub mic: bool,
    /// Start recording right away (for tests and screenshots).
    pub record: bool,
    /// Start by capturing this monitor (0 is the primary) instead of the card.
    pub screen: Option<usize>,
    /// Start by capturing the first window whose title contains this text.
    pub capture_window: Option<String>,
    /// Start with the statistics panel open.
    pub show_stats: bool,
    /// Preview only: show sample problems in the diagnosis.
    pub demo_findings: bool,
    /// Append one line of measurements per second to this CSV file.
    pub log_stats: Option<PathBuf>,
    /// Open the first video device whose name contains this text.
    pub video: Option<String>,
    /// Render a few frames, save the window as a PNG and exit.
    pub screenshot: Option<PathBuf>,
    /// A second source drawn in the bottom-right corner (a two-layer scene).
    pub pip: Option<PipSpec>,
    /// Width of that corner picture as a fraction of the whole (default 0.28).
    pub pip_size: Option<f32>,
    /// Preview only: the mode to open on (`--mode`).
    pub mode: Option<AppMode>,
    /// Preview only: the inner size of the window, in logical pixels.
    pub window_size: Option<(u32, u32)>,
    /// Preview only: a state to show over the mock-up (`--demo`).
    pub demo: Option<Demo>,
}

impl Cli {
    /// Parses the arguments after the program name.
    pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Self, String> {
        let mut cli = Self::default();
        let (mut snap_target, mut snap_out) = (None, None);
        let (mut snap_cursor, mut snap_copy) = (false, false);
        let mut snap_delay = 0u32;
        let mut args = args.into_iter();

        while let Some(arg) = args.next() {
            let (flag, inline) = match arg.split_once('=') {
                Some((flag, value)) => (flag.to_owned(), Some(value.to_owned())),
                None => (arg, None),
            };
            let mut value = |name: &str| {
                inline
                    .clone()
                    .or_else(|| args.next())
                    .ok_or_else(|| format!("{name} needs a value"))
            };

            match flag.as_str() {
                "--test-pattern" => cli.test_pattern = true,
                "--ui-preview" => {
                    cli.ui_preview = true;
                    cli.test_pattern = true;
                }
                "--theme" => {
                    cli.theme = match value("--theme")?.to_lowercase().as_str() {
                        "auto" => Some(ThemeMode::Auto),
                        "dark" => Some(ThemeMode::Dark),
                        "light" => Some(ThemeMode::Light),
                        other => {
                            return Err(format!("unknown theme '{other}' (auto, dark, light)"))
                        }
                    }
                }
                "--lang" => {
                    cli.lang = match value("--lang")?.to_lowercase().as_str() {
                        "auto" => Some(LangMode::Auto),
                        "en" => Some(LangMode::En),
                        "es" => Some(LangMode::Es),
                        other => return Err(format!("unknown language '{other}' (auto, en, es)")),
                    }
                }
                "--scale" => {
                    let text = value("--scale")?;
                    let scale: f32 = text
                        .parse()
                        .map_err(|_| format!("invalid scale '{text}'"))?;
                    if !(0.5..=4.0).contains(&scale) {
                        return Err(format!("scale {scale} is outside 0.5–4.0"));
                    }
                    cli.scale = Some(scale);
                }
                "--open-studio" => cli.open_studio = true,
                "--edit-layers" => cli.edit_layers = true,
                "--version" | "-V" => cli.version = true,
                "--tray" => cli.tray = true,
                "--snap" => snap_target = Some(SnapTarget::parse(&value("--snap")?)?),
                "--snap-out" => snap_out = Some(PathBuf::from(value("--snap-out")?)),
                "--snap-cursor" => snap_cursor = true,
                "--snap-delay" => {
                    let text = value("--snap-delay")?;
                    snap_delay = text
                        .parse::<u32>()
                        .ok()
                        .filter(|s| *s <= MAX_DELAY_SECS)
                        .ok_or_else(|| {
                            format!("--snap-delay needs seconds from 0 to {MAX_DELAY_SECS}, got '{text}'")
                        })?;
                }
                "--snap-copy" => snap_copy = true,
                "--studio-section" => {
                    cli.studio_section = Some(value("--studio-section")?);
                    cli.open_studio = true;
                }
                "--mic" => cli.mic = true,
                "--record" => cli.record = true,
                "--screen" => {
                    cli.screen = Some(
                        value("--screen")?
                            .parse()
                            .map_err(|_| "--screen needs a number".to_string())?,
                    )
                }
                "--window" => cli.capture_window = Some(value("--window")?),
                "--stats" => {
                    // The measurements are shown in the Studio's statistics.
                    cli.show_stats = true;
                    cli.open_studio = true;
                    cli.studio_section
                        .get_or_insert_with(|| "stats".to_string());
                }
                "--video" => cli.video = Some(value("--video")?),
                "--log-stats" => cli.log_stats = Some(PathBuf::from(value("--log-stats")?)),
                "--demo-findings" => cli.demo_findings = true,
                "--screenshot" => cli.screenshot = Some(PathBuf::from(value("--screenshot")?)),
                "--pip" => cli.pip = Some(PipSpec::parse(&value("--pip")?)?),
                "--pip-size" => {
                    let text = value("--pip-size")?;
                    cli.pip_size = Some(
                        text.parse::<f32>()
                            .ok()
                            .filter(|v| (0.1..=0.6).contains(v))
                            .ok_or_else(|| {
                                format!("--pip-size needs a number from 0.1 to 0.6, got '{text}'")
                            })?,
                    );
                }
                "--mode" => {
                    cli.mode = Some(match value("--mode")?.to_lowercase().as_str() {
                        "viewer" => AppMode::Viewer,
                        "creator" => AppMode::Creator,
                        "studio" => AppMode::Studio,
                        "settings" => AppMode::Settings,
                        other => {
                            return Err(format!(
                                "unknown mode '{other}' (viewer, creator, studio, settings)"
                            ))
                        }
                    })
                }
                "--window-size" => {
                    let text = value("--window-size")?;
                    let size = text
                        .split_once(['x', 'X'])
                        .and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)))
                        .filter(|(w, h)| (320..=8192).contains(w) && (240..=8192).contains(h))
                        .ok_or_else(|| {
                            format!("--window-size needs WxH, e.g. 1440x810, got '{text}'")
                        })?;
                    cli.window_size = Some(size);
                }
                "--demo" => cli.demo = Some(Demo::parse(&value("--demo")?)?),
                other => return Err(format!("unknown option '{other}'")),
            }
        }
        if !cli.ui_preview && (cli.demo.is_some() || cli.mode.is_some()) {
            return Err("--mode and --demo only work with --ui-preview".into());
        }
        cli.snap = match snap_target {
            Some(target) if snap_out.is_none() && !snap_copy => {
                let _ = target;
                return Err("--snap needs --snap-out FILE or --snap-copy".into());
            }
            Some(target) => Some(SnapJob {
                target,
                out: snap_out,
                cursor: snap_cursor,
                copy: snap_copy,
                delay_secs: snap_delay,
            }),
            None if snap_out.is_some() || snap_copy || snap_cursor || snap_delay > 0 => {
                return Err(
                    "--snap-out, --snap-copy, --snap-cursor and --snap-delay need --snap TARGET"
                        .into(),
                )
            }
            None => None,
        };
        Ok(cli)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Cli, String> {
        Cli::parse(args.iter().map(|s| s.to_string()))
    }

    #[test]
    fn pip_takes_a_kind_and_a_value() {
        assert_eq!(
            parse(&["--pip", "video:C7"]).unwrap().pip,
            Some(PipSpec::Video("C7".into()))
        );
        assert_eq!(
            parse(&["--pip=monitor:1"]).unwrap().pip,
            Some(PipSpec::Monitor(1))
        );
        assert_eq!(
            parse(&["--pip", "window:Mi juego"]).unwrap().pip,
            Some(PipSpec::Window("Mi juego".into()))
        );
        assert!(parse(&["--pip", "monitor"]).is_err());
        assert!(parse(&["--pip", "monitor:x"]).is_err());
        assert!(parse(&["--pip", "cosa:1"]).is_err());
        assert!(parse(&["--pip", "video:"]).is_err());
        assert!(parse(&["--pip"]).is_err());
    }

    #[test]
    fn pip_size_must_be_a_sensible_fraction() {
        assert_eq!(parse(&["--pip-size", "0.3"]).unwrap().pip_size, Some(0.3));
        assert!(parse(&["--pip-size", "0.05"]).is_err());
        assert!(parse(&["--pip-size", "2"]).is_err());
        assert!(parse(&["--pip-size", "big"]).is_err());
    }

    #[test]
    fn the_preview_can_pick_a_mode_a_size_and_a_state() {
        let cli = parse(&[
            "--ui-preview",
            "--mode",
            "creator",
            "--window-size",
            "1440x810",
            "--demo",
            "mic-fault",
        ])
        .unwrap();
        assert_eq!(cli.mode, Some(AppMode::Creator));
        assert_eq!(cli.window_size, Some((1440, 810)));
        assert_eq!(cli.demo, Some(Demo::MicFault));
        assert!(parse(&["--window-size", "big"]).is_err());
        assert!(parse(&["--ui-preview", "--mode", "nope"]).is_err());
    }

    #[test]
    fn mode_and_demo_need_the_preview() {
        assert!(parse(&["--demo", "recording"]).is_err());
        assert!(parse(&["--mode", "studio"]).is_err());
    }

    #[test]
    fn no_arguments_gives_defaults() {
        assert_eq!(parse(&[]).unwrap(), Cli::default());
    }

    #[test]
    fn ui_preview_implies_the_test_pattern() {
        let cli = parse(&["--ui-preview"]).unwrap();
        assert!(cli.ui_preview && cli.test_pattern);
    }

    #[test]
    fn values_can_be_separate_or_inline() {
        let a = parse(&["--theme", "light", "--lang", "es", "--scale", "1.5"]).unwrap();
        let b = parse(&["--theme=light", "--lang=es", "--scale=1.5"]).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.theme, Some(ThemeMode::Light));
        assert_eq!(a.lang, Some(LangMode::Es));
        assert_eq!(a.scale, Some(1.5));
    }

    #[test]
    fn a_snap_needs_a_target_and_somewhere_to_put_it() {
        let cli = parse(&[
            "--snap",
            "monitor:1",
            "--snap-out",
            "a.png",
            "--snap-cursor",
        ])
        .unwrap();
        let job = cli.snap.unwrap();
        assert_eq!(job.target, SnapTarget::Monitor(1));
        assert_eq!(job.out, Some(PathBuf::from("a.png")));
        assert!(job.cursor && !job.copy);
        assert!(
            parse(&["--snap", "full", "--snap-copy"])
                .unwrap()
                .snap
                .unwrap()
                .copy
        );
        assert!(
            parse(&["--snap", "full"]).is_err(),
            "no file and no clipboard"
        );
        assert!(parse(&["--snap-out", "a.png"]).is_err(), "no target");
        assert!(parse(&["--snap", "cosa:1", "--snap-copy"]).is_err());
        assert!(parse(&[]).unwrap().snap.is_none());
        let waits = parse(&["--snap", "select", "--snap-copy", "--snap-delay", "5"]).unwrap();
        assert_eq!(waits.snap.unwrap().delay_secs, 5);
        assert!(parse(&["--snap", "full", "--snap-copy", "--snap-delay", "61"]).is_err());
        assert!(parse(&["--snap", "full", "--snap-copy", "--snap-delay", "x"]).is_err());
        assert!(parse(&["--snap-delay", "3"]).is_err());
    }

    #[test]
    fn tray_is_a_flag() {
        assert!(parse(&["--tray"]).unwrap().tray);
        assert!(!parse(&[]).unwrap().tray);
    }

    #[test]
    fn version_is_a_flag() {
        assert!(parse(&["--version"]).unwrap().version);
        assert!(parse(&["-V"]).unwrap().version);
        assert!(!parse(&[]).unwrap().version);
    }

    #[test]
    fn edit_layers_is_a_flag() {
        assert!(parse(&["--edit-layers"]).unwrap().edit_layers);
        assert!(!parse(&[]).unwrap().edit_layers);
    }

    #[test]
    fn open_studio_is_a_flag() {
        assert!(parse(&["--open-studio"]).unwrap().open_studio);
        assert!(!parse(&[]).unwrap().open_studio);
    }

    #[test]
    fn a_studio_section_opens_the_panel_too_and_needs_a_name() {
        let cli = parse(&["--studio-section", "audio"]).unwrap();
        assert_eq!(cli.studio_section.as_deref(), Some("audio"));
        assert!(cli.open_studio);
        assert!(parse(&["--studio-section"]).is_err());
        assert_eq!(parse(&[]).unwrap().studio_section, None);
    }

    #[test]
    fn stats_is_a_flag_that_opens_the_studio_on_the_statistics() {
        let cli = parse(&["--stats"]).unwrap();
        assert!(cli.show_stats && cli.open_studio);
        assert_eq!(cli.studio_section.as_deref(), Some("stats"));
        assert!(!parse(&[]).unwrap().show_stats);
        let other = parse(&["--stats", "--studio-section", "audio"]).unwrap();
        assert_eq!(
            other.studio_section.as_deref(),
            Some("audio"),
            "an explicit one wins"
        );
    }

    #[test]
    fn video_takes_a_name_fragment() {
        assert_eq!(
            parse(&["--video", "ugreen"]).unwrap().video.as_deref(),
            Some("ugreen")
        );
        assert!(parse(&["--video"]).is_err());
    }

    #[test]
    fn log_stats_takes_a_path() {
        let cli = parse(&["--log-stats", "run.csv"]).unwrap();
        assert_eq!(cli.log_stats, Some(PathBuf::from("run.csv")));
        assert!(parse(&["--log-stats"]).is_err());
    }

    #[test]
    fn screenshot_takes_a_path() {
        let cli = parse(&["--screenshot", "out/shot.png"]).unwrap();
        assert_eq!(cli.screenshot, Some(PathBuf::from("out/shot.png")));
    }

    #[test]
    fn bad_input_is_reported() {
        assert!(parse(&["--theme", "purple"]).is_err());
        assert!(parse(&["--lang", "fr"]).is_err());
        assert!(parse(&["--scale", "abc"]).is_err());
        assert!(parse(&["--scale", "9"]).is_err());
        assert!(parse(&["--theme"]).is_err());
        assert!(parse(&["--bogus"]).is_err());
    }
}
