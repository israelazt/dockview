//! A take: a recording kept in separate files (the game's video, each sound)
//! inside a folder of its own, with a manifest that says what they are and how
//! they line up. The manifest is the contract with the editor (Motifex). The
//! files themselves are written by `luminifex-platform`.

use crate::take_trouble::TakeTroubles;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::recording::DISK_STOP_BYTES;

/// The video of the game, without sound.
pub const GAME_VIDEO: &str = "juego.mp4";
/// The sound of the game.
pub const GAME_AUDIO: &str = "audio-juego.wav";
/// The video of the camera, without sound.
pub const CAMERA_VIDEO: &str = "camara.mp4";
/// The microphone.
pub const MIC_AUDIO: &str = "audio-mic.wav";
/// What the files are and how they line up.
pub const MANIFEST: &str = "toma.json";
/// How a manifest says it is one.
pub const FORMAT: &str = "luminifex-take";
/// The version of the manifest this program writes.
pub const VERSION: u32 = 1;

/// How far (1.1 s, in 100 ns units) a video's first picture may be moved back
/// to begin at the same instant as the others.
pub const OPENING_GAP: i64 = 11_000_000;

/// The time written for the first picture of a video that should begin at
/// `from` and whose first picture is of `first`: `from` when it is close after
/// it, its own otherwise.
pub fn opening(from: i64, first: i64) -> i64 {
    if (0..=OPENING_GAP).contains(&first.saturating_sub(from)) {
        from
    } else {
        first
    }
}

/// The movie ready to share that a clip by parts may also have: the game's
/// video with the sounds in it. The manifest does not name it: it is not a
/// track, only a convenience.
pub const READY_VIDEO: &str = "clip.mp4";

/// Each sound of a take: 48 kHz, stereo, 16 bits.
const WAV_BYTES_PER_SECOND: u64 = 48_000 * 4;
/// The sounds a take may write: the game's and the microphone's.
const WAV_TRACKS: u64 = 2;

/// Where a recording goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordTarget {
    /// One file with picture and sound.
    Movie(PathBuf),
    /// A folder with a take.
    Take(PathBuf),
}

impl RecordTarget {
    /// The file the video is written to.
    pub fn video_path(&self) -> PathBuf {
        match self {
            Self::Movie(file) => file.clone(),
            Self::Take(folder) => folder.join(GAME_VIDEO),
        }
    }

    pub fn is_take(&self) -> bool {
        matches!(self, Self::Take(_))
    }
}

/// What is asked for, before there is a path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordKind {
    Movie,
    Take,
}

/// What a file of a take holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrackKind {
    GameVideo,
    CameraVideo,
    GameAudio,
    MicAudio,
}

/// One file of a take. Times are milliseconds from the start of the take.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TakeTrack {
    pub kind: TrackKind,
    /// Its name inside the take's folder.
    pub file: String,
    pub start_ms: u64,
    pub duration_ms: u64,
    /// The adjustment the editor must apply: it places each file at
    /// `start_ms + offset_ms`, so a negative one brings it forward.
    pub offset_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bitrate_mbps: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_rate: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channels: Option<u16>,
}

/// The manifest of a take.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TakeManifest {
    pub format: String,
    pub version: u32,
    pub app_version: String,
    /// Local time at which the take began.
    pub started: String,
    /// `false` while recording: if it stays so, the program closed halfway.
    pub closed: bool,
    pub duration_ms: u64,
    pub tracks: Vec<TakeTrack>,
}

impl TakeManifest {
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|e| e.to_string())
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| e.to_string())
    }
}

/// What the Creator shows about the take that is, or would be, recorded.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TakeView {
    /// How loud the game is right now, 0.0 to 1.0.
    pub game_level: f32,
    /// Whether the take gets the game's sound.
    pub game_sound: bool,
    /// How long still fits on the disk, once it is known.
    pub minutes_left: Option<u64>,
    /// What the take being recorded is missing (D21).
    pub troubles: TakeTroubles,
}

/// How many media files a take writes: the game's video (always), its sound
/// when the source gives it, the camera when one is chosen and the microphone
/// when it is on. The manifest is not counted.
pub fn media_files(game_sound: bool, camera: bool, mic: bool) -> u8 {
    1 + u8::from(game_sound) + u8::from(camera) + u8::from(mic)
}

/// How many minutes of a take fit in `free_bytes`, keeping what a recording
/// needs to close its files.
pub fn minutes_left(free_bytes: u64, video_mbps: u32) -> u64 {
    let video = u64::from(video_mbps) * 1_000_000 / 8;
    let per_minute = (video + WAV_TRACKS * WAV_BYTES_PER_SECOND) * 60;
    free_bytes.saturating_sub(DISK_STOP_BYTES) / per_minute
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recording::part_path;

    #[test]
    fn the_files_are_counted_one_by_one() {
        assert_eq!(media_files(false, false, false), 1);
        assert_eq!(media_files(true, false, false), 2);
        assert_eq!(media_files(true, true, true), 4);
        assert_eq!(media_files(false, true, true), 3);
    }

    const CONTRACT: &str = include_str!("../tests/data/toma.json");

    fn track(kind: TrackKind, file: &str) -> TakeTrack {
        TakeTrack {
            kind,
            file: file.into(),
            start_ms: 0,
            duration_ms: 61_500,
            offset_ms: 0,
            width: None,
            height: None,
            fps: None,
            bitrate_mbps: None,
            sample_rate: None,
            channels: None,
        }
    }

    fn sound(kind: TrackKind, file: &str) -> TakeTrack {
        TakeTrack {
            sample_rate: Some(48_000),
            channels: Some(2),
            ..track(kind, file)
        }
    }

    fn manifest() -> TakeManifest {
        TakeManifest {
            format: FORMAT.into(),
            version: VERSION,
            app_version: "0.1.0".into(),
            started: "2026-12-05T14:30:12".into(),
            closed: true,
            duration_ms: 61_500,
            tracks: vec![
                TakeTrack {
                    width: Some(1920),
                    height: Some(1080),
                    fps: Some(60),
                    bitrate_mbps: Some(40),
                    ..track(TrackKind::GameVideo, GAME_VIDEO)
                },
                TakeTrack {
                    offset_ms: -120,
                    width: Some(1920),
                    height: Some(1080),
                    fps: Some(50),
                    bitrate_mbps: Some(20),
                    ..track(TrackKind::CameraVideo, CAMERA_VIDEO)
                },
                sound(TrackKind::GameAudio, GAME_AUDIO),
                sound(TrackKind::MicAudio, MIC_AUDIO),
            ],
        }
    }

    #[test]
    fn a_take_names_its_files_inside_its_folder() {
        let take = RecordTarget::Take("clips/a take".into());
        assert!(take.is_take());
        let video = take.video_path();
        assert_eq!(video, PathBuf::from("clips/a take").join("juego.mp4"));
        assert_eq!(
            part_path(&video, 2),
            PathBuf::from("clips/a take").join("juego (part 2).mp4")
        );
        let movie = RecordTarget::Movie("clips/a.mp4".into());
        assert!(!movie.is_take());
        assert_eq!(movie.video_path(), PathBuf::from("clips/a.mp4"));
    }

    #[test]
    fn the_manifest_is_written_as_the_contract_says() {
        let written: serde_json::Value =
            serde_json::from_str(&manifest().to_json().unwrap()).unwrap();
        let contract: serde_json::Value = serde_json::from_str(CONTRACT).unwrap();
        assert_eq!(written, contract);
    }

    #[test]
    fn a_manifest_is_read_back_the_same() {
        let read = TakeManifest::from_json(&manifest().to_json().unwrap()).unwrap();
        assert_eq!(read, manifest());
        assert_eq!(TakeManifest::from_json(CONTRACT).unwrap(), manifest());
        assert!(TakeManifest::from_json("not a manifest").is_err());
    }

    #[test]
    fn fields_that_are_unknown_are_ignored_on_reading() {
        let newer = CONTRACT
            .replace("\"closed\": true,", "\"closed\": true, \"camera\": 1,")
            .replace("\"offset_ms\": 0,", "\"offset_ms\": 0, \"loudness\": -14,");
        assert_ne!(newer, CONTRACT);
        assert_eq!(TakeManifest::from_json(&newer).unwrap(), manifest());
    }

    #[test]
    fn the_time_left_counts_video_and_both_sounds_and_never_goes_below_zero() {
        // 40 Mbps of video and two WAVs: 5 384 000 bytes a second.
        let minute = 5_384_000 * 60;
        assert_eq!(minutes_left(DISK_STOP_BYTES + 10 * minute, 40), 10);
        assert_eq!(minutes_left(DISK_STOP_BYTES + 10 * minute - 1, 40), 9);
        assert_eq!(minutes_left(DISK_STOP_BYTES, 40), 0);
        assert_eq!(minutes_left(0, 40), 0);
        assert!(minutes_left(100 << 30, 12) > minutes_left(100 << 30, 40));
    }
}
