//! The ones that run the real `dictifex.exe` skip themselves unless
//! `LUMINIFEX_DICTIFEX` says where it is (🎙 in `docs/DICTIFEX_PLAN.md`). They
//! only touch folders they make in the temporary directory.

use super::*;
use crate::scratch::Scratch;
use crate::wav::WavWriter;
use luminifex_domain::take::{TakeTrack, TrackKind, MIC_AUDIO};
use luminifex_domain::voice_clean::parse_report as parse;

/// The real program, if the test was asked to use it.
fn real() -> Option<Dictifex> {
    let exe = PathBuf::from(std::env::var_os(VARIABLE)?);
    assert!(exe.is_file(), "{VARIABLE} is not a file: {}", exe.display());
    Some(Dictifex { exe: Some(exe) })
}

fn manifest() -> TakeManifest {
    TakeManifest {
        format: luminifex_domain::take::FORMAT.into(),
        version: luminifex_domain::take::VERSION,
        app_version: "0.0.0".into(),
        started: "2026-12-08T10:00:00".into(),
        closed: true,
        duration_ms: 3000,
        tracks: vec![TakeTrack {
            kind: TrackKind::MicAudio,
            file: MIC_AUDIO.into(),
            start_ms: 0,
            duration_ms: 3000,
            offset_ms: 0,
            width: None,
            height: None,
            fps: None,
            bitrate_mbps: None,
            sample_rate: Some(48_000),
            channels: Some(2),
            made_with: None,
        }],
    }
}

/// A take with `seconds` of microphone: a quiet second, then a tone.
fn take(root: &Path, name: &str, seconds: usize) -> PathBuf {
    let folder = root.join(name);
    std::fs::create_dir_all(&folder).unwrap();
    let mut wav = WavWriter::create(&folder.join(MIC_AUDIO)).unwrap();
    let samples: Vec<i16> = (0..seconds * 48_000)
        .flat_map(|i| {
            let noise = (i * 7919 % 61) as i16 - 30;
            let tone = if i > 48_000 {
                ((i as f32 * 0.03).sin() * 6000.0) as i16
            } else {
                0
            };
            [noise + tone, noise + tone]
        })
        .collect();
    wav.write(&samples).unwrap();
    wav.finish((seconds * 48_000) as u64).unwrap();
    write_manifest(&folder, &manifest()).unwrap();
    folder
}

fn wait(job: &mut Box<dyn CleanJob>) -> Result<CleanReport, String> {
    let started = Instant::now();
    loop {
        if let Some(result) = job.poll() {
            return result;
        }
        assert!(started.elapsed() < Duration::from_secs(60), "no answer");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn the_fexarium_path_is_inside_local_app_data() {
    let path = exe_path(None, Some(PathBuf::from(r"C:\local"))).unwrap();
    assert_eq!(
        path,
        PathBuf::from(r"C:\local\Fexarium\apps\dictifex\current\dictifex.exe")
    );
    assert_eq!(exe_path(None, None), None);
}

#[test]
fn the_variable_wins_over_fexarium() {
    let path = exe_path(Some(r"D:\dev\dictifex.exe".into()), Some("C:/local".into()));
    assert_eq!(path, Some(PathBuf::from(r"D:\dev\dictifex.exe")));
}

#[test]
fn a_missing_exe_is_missing() {
    let nowhere = Dictifex {
        exe: Some(PathBuf::from(r"C:\nowhere\dictifex.exe")),
    };
    assert_eq!(nowhere.readiness(), Readiness::Missing);
    let mut later = nowhere.readiness_later();
    let started = Instant::now();
    let found = loop {
        if let Some(found) = later.poll() {
            break found;
        }
        assert!(started.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(found, Readiness::Missing);
    assert!(nowhere
        .start(Path::new("x"), &CleanOptions::default())
        .is_err());
}

#[test]
fn only_the_half_written_voice_is_discarded() {
    let scratch = Scratch::new("dictifex-part");
    let folder = scratch.path();
    for name in ["audio-mic-limpio.wav.part", "audio-mic.wav", "otro.part"] {
        std::fs::write(folder.join(name), b"x").unwrap();
    }
    Dictifex::new().discard_part(folder);
    assert!(!folder.join("audio-mic-limpio.wav.part").exists());
    assert!(folder.join("audio-mic.wav").exists() && folder.join("otro.part").exists());
    Dictifex::new().discard_part(folder);
}

#[test]
fn the_clean_track_is_added_to_the_manifest_on_disk() {
    let scratch = Scratch::new("dictifex-manifest");
    let folder = take(scratch.path(), "toma", 1);
    let report = parse(include_str!(
        "../../luminifex-domain/tests/data/dictifex-process.json"
    ))
    .unwrap();
    Dictifex::new().finish(&folder, &report).unwrap();
    let text = std::fs::read_to_string(folder.join(MANIFEST)).unwrap();
    let read = TakeManifest::from_json(&text).unwrap();
    assert_eq!(read.tracks.len(), 2);
    assert_eq!(read.tracks[1].kind, TrackKind::MicClean);
    assert!(!folder.join("toma.json.tmp").exists());
}

#[test]
fn a_real_take_is_cleaned_and_its_manifest_has_the_clean_track() {
    let Some(dictifex) = real() else { return };
    assert!(
        dictifex.readiness().is_ready(),
        "{:?}",
        dictifex.readiness()
    );
    let scratch = Scratch::new("dictifex-real");
    let folder = take(scratch.path(), "Toma número 1", 3);
    let original = std::fs::read(folder.join(MIC_AUDIO)).unwrap();
    let mut job = dictifex.start(&folder, &CleanOptions::default()).unwrap();
    let report = wait(&mut job).unwrap();
    dictifex.finish(&folder, &report).unwrap();
    assert_eq!(std::fs::read(folder.join(MIC_AUDIO)).unwrap(), original);
    // 24 bits, mono: three bytes a sample after hound's header of 68.
    let clean = std::fs::metadata(folder.join(MIC_CLEAN_AUDIO)).unwrap();
    assert_eq!(clean.len(), 68 + 3 * 48_000 * 3);
    let text = std::fs::read_to_string(folder.join(MANIFEST)).unwrap();
    assert!(text.contains("mic_clean") && text.contains("dictifex 0.2.0"));
    // Asked again, it does not write over what is there.
    let mut again = dictifex.start(&folder, &CleanOptions::default()).unwrap();
    assert!(wait(&mut again).unwrap_err().contains("--replace"));
}

#[test]
fn closing_luminifex_kills_dictifex_and_leaves_no_part() {
    let Some(dictifex) = real() else { return };
    let scratch = Scratch::new("dictifex-cancel");
    let folder = take(scratch.path(), "toma", 600);
    let mut job = dictifex.start(&folder, &CleanOptions::default()).unwrap();
    std::thread::sleep(Duration::from_millis(500));
    assert!(job.poll().is_none(), "ten minutes were cleaned already");
    job.cancel();
    dictifex.discard_part(&folder);
    assert!(matches!(job.poll(), Some(Err(_))), "it is not running");
    assert!(!folder.join(MIC_CLEAN_AUDIO).exists());
    assert!(!folder.join("audio-mic-limpio.wav.part").exists());
}
