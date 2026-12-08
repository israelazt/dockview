//! Cleaning the voice of a take with Dictifex, another program of the family:
//! what can be chosen, the command that is run and the line it answers. Running
//! it is the platform's job (see [`crate::ports_voice`]); the two programs
//! share no code, only this contract (`docs/DICTIFEX_PLAN.md`).

use std::ffi::OsString;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::take::MIC_CLEAN_AUDIO;

/// How the answer says what it is, and the newest version that is understood.
const FORMAT: &str = "dictifex-process";
const VERSION: u32 = 1;

/// Which microphone a take keeps: the one recorded, or also a cleaned copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MicChoice {
    #[default]
    Direct,
    Dictifex,
}

/// How much noise, or echo of the room, is taken away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Strength {
    #[serde(rename = "no")]
    Off,
    #[serde(rename = "suave")]
    Soft,
    #[serde(rename = "medio")]
    Medium,
    #[serde(rename = "fuerte")]
    Strong,
}

/// The tone the voice is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum VoiceTone {
    #[default]
    #[serde(rename = "natural")]
    Natural,
    #[serde(rename = "calida")]
    Warm,
    #[serde(rename = "radio")]
    Radio,
}

/// The loudness the clean voice is left at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LoudnessTarget {
    /// −16 LUFS.
    #[serde(rename = "voz")]
    VoiceOver,
    /// −14 LUFS: a clip of the Creator ends up in a video.
    #[default]
    #[serde(rename = "video")]
    Video,
    /// −23 LUFS.
    #[serde(rename = "emision")]
    Broadcast,
}

impl Strength {
    pub const ALL: [Self; 4] = [Self::Off, Self::Soft, Self::Medium, Self::Strong];

    /// How Dictifex's command line writes it.
    pub fn word(self) -> &'static str {
        match self {
            Self::Off => "no",
            Self::Soft => "suave",
            Self::Medium => "medio",
            Self::Strong => "fuerte",
        }
    }
}

impl VoiceTone {
    pub const ALL: [Self; 3] = [Self::Natural, Self::Warm, Self::Radio];

    pub fn word(self) -> &'static str {
        match self {
            Self::Natural => "natural",
            Self::Warm => "calida",
            Self::Radio => "radio",
        }
    }
}

impl LoudnessTarget {
    pub const ALL: [Self; 3] = [Self::VoiceOver, Self::Video, Self::Broadcast];

    pub fn word(self) -> &'static str {
        match self {
            Self::VoiceOver => "voz",
            Self::Video => "video",
            Self::Broadcast => "emision",
        }
    }
}

/// What Dictifex is asked to do to a voice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CleanOptions {
    pub noise: Strength,
    pub echo: Strength,
    pub voice: VoiceTone,
    pub target: LoudnessTarget,
}

impl Default for CleanOptions {
    fn default() -> Self {
        Self {
            noise: Strength::Medium,
            echo: Strength::Off,
            voice: VoiceTone::Natural,
            target: LoudnessTarget::Video,
        }
    }
}

/// The arguments that clean the microphone of the take in `folder`.
pub fn args(folder: &Path, options: &CleanOptions) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec!["process".into(), folder.as_os_str().to_owned()];
    for (name, value) in [
        ("--noise", options.noise.word()),
        ("--echo", options.echo.word()),
        ("--voice", options.voice.word()),
        ("--target", options.target.word()),
    ] {
        args.push(name.into());
        args.push(value.into());
    }
    args.push("--json".into());
    args
}

/// What Dictifex says it did.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CleanReport {
    /// The version that did it.
    pub dictifex: String,
    /// The clean file, inside the take's folder.
    pub output: String,
    pub sample_rate: u32,
    pub channels: u16,
    /// What was applied, in the words of its command line.
    pub noise: String,
    pub echo: String,
    pub voice: String,
    pub target: String,
    /// The voice did not reach the volume asked for.
    #[serde(default)]
    pub below_target: bool,
    /// There was no silence to learn the noise from.
    #[serde(default)]
    pub no_silence: bool,
}

/// The first fields of any answer, read before the rest.
#[derive(Deserialize)]
struct Envelope {
    format: String,
    version: u32,
    error: Option<String>,
}

/// Reads what Dictifex wrote on its standard output. The reason of a failure
/// (its own or ours) is the error.
pub fn parse_report(output: &str) -> Result<CleanReport, String> {
    let line = output
        .lines()
        .rev()
        .find(|line| line.trim_start().starts_with('{'))
        .ok_or("Dictifex did not answer")?;
    let unreadable = |e: serde_json::Error| format!("Dictifex answered something unreadable: {e}");
    let envelope: Envelope = serde_json::from_str(line).map_err(unreadable)?;
    if envelope.format != FORMAT {
        return Err(format!("unknown answer format: {}", envelope.format));
    }
    if envelope.version > VERSION {
        return Err(format!(
            "answer version {}: this program understands up to {VERSION}",
            envelope.version
        ));
    }
    if let Some(error) = envelope.error {
        return Err(error);
    }
    let report: CleanReport = serde_json::from_str(line).map_err(unreadable)?;
    if report.output != MIC_CLEAN_AUDIO {
        return Err(format!(
            "Dictifex wrote {}, not {MIC_CLEAN_AUDIO}",
            report.output
        ));
    }
    Ok(report)
}

/// How the manifest says what made the clean track.
pub fn made_with(report: &CleanReport) -> String {
    format!(
        "dictifex {} noise={} echo={} voice={} target={}",
        report.dictifex, report.noise, report.echo, report.voice, report.target
    )
}

/// A version of a program: major, minor, patch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u32, pub u32, pub u32);

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// The first Dictifex that answers in JSON.
pub const MIN_DICTIFEX: Version = Version(0, 2, 0);

/// Whether there is a Dictifex that can be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Readiness {
    Ready(Version),
    /// Older than [`MIN_DICTIFEX`].
    Old(Version),
    Missing,
}

impl Readiness {
    pub fn is_ready(self) -> bool {
        matches!(self, Self::Ready(_))
    }
}

/// Reads what `dictifex --version` wrote (`None`: it could not be run).
pub fn readiness(version_output: Option<&str>) -> Readiness {
    let number = version_output
        .and_then(|text| text.trim().strip_prefix("dictifex "))
        .and_then(parse_version);
    match number {
        Some(version) if version >= MIN_DICTIFEX => Readiness::Ready(version),
        Some(version) => Readiness::Old(version),
        None => Readiness::Missing,
    }
}

/// «1.2.3», ignoring what follows a `-` or a `+`.
fn parse_version(text: &str) -> Option<Version> {
    let text = text.split(['-', '+', ' ']).next()?;
    let mut parts = text.split('.').map(|part| part.parse::<u32>().ok());
    let version = Version(parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(version)
}

/// The microphone in force: the saved choice, unless it is Dictifex and there
/// is known to be none to use. While it is not known yet, the choice stands.
pub fn effective_mic(saved: MicChoice, readiness: Option<Readiness>) -> MicChoice {
    match readiness {
        Some(found) if !found.is_ready() => MicChoice::Direct,
        _ => saved,
    }
}

/// What the interface shows about the voice cleaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VoiceView {
    /// The microphone in force (see [`effective_mic`]).
    pub mic: MicChoice,
    /// `None` until Dictifex has been looked for.
    pub readiness: Option<Readiness>,
    /// While there are cleanings: which one is being done and out of how many.
    pub progress: Option<(usize, usize)>,
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../tests/data/dictifex-process.json");

    #[test]
    fn the_contract_example_is_read() {
        let report = parse_report(EXAMPLE).unwrap();
        assert_eq!(report.output, MIC_CLEAN_AUDIO);
        assert_eq!((report.sample_rate, report.channels), (48_000, 1));
        assert!(!report.below_target && !report.no_silence);
        assert_eq!(
            made_with(&report),
            "dictifex 0.2.0 noise=medio echo=no voice=natural target=video"
        );
    }

    #[test]
    fn a_newer_report_is_a_failure() {
        let newer = EXAMPLE.replace("\"version\":1", "\"version\":2");
        assert!(parse_report(&newer).unwrap_err().contains("version 2"));
        let other = EXAMPLE.replace("dictifex-process", "other");
        assert!(parse_report(&other).unwrap_err().contains("other"));
    }

    #[test]
    fn a_failure_gives_dictifex_its_reason_and_silence_is_a_failure_too() {
        let line = r#"{"format":"dictifex-process","version":1,"error":"No se pudo leer"}"#;
        assert_eq!(parse_report(line), Err("No se pudo leer".to_string()));
        assert!(parse_report("").unwrap_err().contains("did not answer"));
        assert!(parse_report("{nonsense")
            .unwrap_err()
            .contains("unreadable"));
        let elsewhere = EXAMPLE.replace("audio-mic-limpio.wav", "x.wav");
        assert!(parse_report(&elsewhere).is_err());
    }

    #[test]
    fn a_folder_with_spaces_and_accents_is_one_argument() {
        let folder = Path::new("C:/Vídeos/Toma número 1");
        let got = args(folder, &CleanOptions::default());
        assert_eq!(got[1], folder.as_os_str());
        let words: Vec<_> = got.iter().skip(2).map(|a| a.to_str().unwrap()).collect();
        assert_eq!(
            words.join(" "),
            "--noise medio --echo no --voice natural --target video --json"
        );
    }

    #[test]
    fn each_option_is_saved_with_the_word_of_the_command_line() {
        let saved = |v: String| v.trim_matches('"').to_string();
        for s in Strength::ALL {
            assert_eq!(saved(serde_json::to_string(&s).unwrap()), s.word());
        }
        for v in VoiceTone::ALL {
            assert_eq!(saved(serde_json::to_string(&v).unwrap()), v.word());
        }
        for t in LoudnessTarget::ALL {
            assert_eq!(saved(serde_json::to_string(&t).unwrap()), t.word());
        }
    }

    #[test]
    fn version_0_1_0_is_old() {
        assert_eq!(
            readiness(Some("dictifex 0.1.0\n")),
            Readiness::Old(Version(0, 1, 0))
        );
        assert_eq!(
            readiness(Some("dictifex 0.2.0\r\n")),
            Readiness::Ready(Version(0, 2, 0))
        );
        assert_eq!(
            readiness(Some("dictifex 1.0.0-dev")),
            Readiness::Ready(Version(1, 0, 0))
        );
    }

    #[test]
    fn no_answer_means_missing() {
        assert_eq!(readiness(None), Readiness::Missing);
        assert_eq!(readiness(Some("")), Readiness::Missing);
        assert_eq!(readiness(Some("other 9.9.9")), Readiness::Missing);
        assert_eq!(readiness(Some("dictifex two")), Readiness::Missing);
    }

    #[test]
    fn dictifex_is_in_force_only_while_it_can_be_used() {
        let ready = Some(Readiness::Ready(MIN_DICTIFEX));
        let (direct, dictifex) = (MicChoice::Direct, MicChoice::Dictifex);
        assert_eq!(effective_mic(dictifex, ready), dictifex);
        assert_eq!(effective_mic(dictifex, None), dictifex);
        assert_eq!(effective_mic(dictifex, Some(Readiness::Missing)), direct);
        assert_eq!(effective_mic(direct, ready), direct);
    }
}
