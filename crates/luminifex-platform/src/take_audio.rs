//! The sounds of a take, each in a WAV of its own: the game's and the
//! microphone's. Each is written as far as its own sound has arrived, so it
//! goes on while there is no picture and neither waits for the other.

use std::path::{Path, PathBuf};

use luminifex_domain::audio_sync::SAMPLE_RATE;
use luminifex_domain::pcm::{ticks_to_frames, PcmRing};
use luminifex_domain::take::{GAME_AUDIO, MIC_AUDIO};

use crate::wav::{WavWriter, WAV_MAX_FRAMES};

/// Frames written at a time while the take runs.
const BLOCK_FRAMES: u64 = 1024;
/// The most blocks written in one go (about 5 s), so a take that begins in the
/// past catches up without holding up the recorder. Far faster than the sound
/// arrives, so it is soon level with it.
const BLOCKS_PER_PUMP: u32 = 256;
/// 100 ns units per second.
const TICKS_PER_SECOND: i64 = 10_000_000;

/// The shortest time, in 100 ns units, that holds `frames`. Rounding up makes
/// the frame count come back exact.
fn ticks_holding(frames: u64) -> i64 {
    let rate = i64::from(SAMPLE_RATE);
    (frames as i64 * TICKS_PER_SECOND + rate - 1) / rate
}

/// Whole frames between `origin` and `until`.
fn frames_between(origin: i64, until: i64) -> u64 {
    ticks_to_frames((until - origin).max(0)) as u64
}

fn millis(frames: u64) -> u64 {
    frames * 1000 / u64::from(SAMPLE_RATE)
}

/// One sound: its file, and whether anything was heard on it. Where it is
/// writing is the file's own frame count, so nothing drifts.
struct Track {
    path: PathBuf,
    wav: WavWriter,
    heard: bool,
}

impl Track {
    fn create(path: PathBuf) -> Result<Self, String> {
        let wav = WavWriter::create(&path)?;
        Ok(Self {
            path,
            wav,
            heard: false,
        })
    }

    /// Notes whether `ring` holds sound of the take, and says where it ends.
    fn listen(&mut self, ring: &PcmRing, origin: i64) -> Option<i64> {
        let end = ring.end_ts().filter(|&end| end > origin)?;
        self.heard = true;
        Some(end)
    }

    /// Writes the next `frames` from `ring`; where it holds nothing, silence.
    fn append(&mut self, ring: &PcmRing, origin: i64, frames: u64) -> Result<(), String> {
        let from = origin + ticks_holding(self.wav.frames());
        self.wav
            .write(&ring.extract(from, from + ticks_holding(frames)))
    }

    /// How long the file lasts so far, if it has had sound.
    fn written_ms(&self) -> Option<u64> {
        self.heard.then(|| millis(self.wav.frames()))
    }

    /// Writes the whole blocks that have arrived.
    fn pump(&mut self, ring: &PcmRing, origin: i64) -> Result<(), String> {
        let Some(end) = self.listen(ring, origin) else {
            return Ok(());
        };
        let arrived = frames_between(origin, end);
        for _ in 0..BLOCKS_PER_PUMP {
            if arrived < self.wav.frames() + BLOCK_FRAMES || self.wav.is_full() {
                break;
            }
            self.append(ring, origin, BLOCK_FRAMES)?;
        }
        Ok(())
    }

    /// Closes the file at `total` frames and returns how long it lasts, or
    /// removes it if it never had sound.
    fn finish(mut self, ring: &PcmRing, origin: i64, total: u64) -> Result<Option<u64>, String> {
        if let Some(end) = self.listen(ring, origin) {
            self.pump(ring, origin)?;
            let arrived = frames_between(origin, end).min(total);
            if arrived > self.wav.frames() {
                self.append(ring, origin, arrived - self.wav.frames())?;
            }
        }
        if !self.heard {
            drop(self.wav);
            std::fs::remove_file(&self.path)
                .map_err(|e| format!("could not remove the empty sound: {e}"))?;
            return Ok(None);
        }
        let total = total.min(WAV_MAX_FRAMES);
        self.wav.finish(total)?;
        Ok(Some(millis(total)))
    }
}

/// Which sounds a finished take has, and how long each lasts, in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TakeAudioEnd {
    pub game_ms: Option<u64>,
    pub mic_ms: Option<u64>,
}

pub struct TakeAudio {
    origin: i64,
    game: Track,
    mic: Track,
}

impl TakeAudio {
    /// Opens the sounds of the take in `folder`; `origin` is its first instant.
    pub fn begin(folder: &Path, origin: i64) -> Result<Self, String> {
        Ok(Self {
            origin,
            game: Track::create(folder.join(GAME_AUDIO))?,
            mic: Track::create(folder.join(MIC_AUDIO))?,
        })
    }

    /// Writes what has arrived of each sound.
    pub fn pump(&mut self, game: &PcmRing, mic: &PcmRing) -> Result<(), String> {
        self.game.pump(game, self.origin)?;
        self.mic.pump(mic, self.origin)
    }

    /// The sounds heard so far, and how long each has been written.
    pub fn written(&self) -> TakeAudioEnd {
        TakeAudioEnd {
            game_ms: self.game.written_ms(),
            mic_ms: self.mic.written_ms(),
        }
    }

    pub fn sync(&mut self) -> Result<(), String> {
        self.game.wav.sync()?;
        self.mic.wav.sync()
    }

    /// Whether a file cannot take more.
    pub fn is_full(&self) -> bool {
        self.game.wav.is_full() || self.mic.wav.is_full()
    }

    /// Closes both sounds at the same length, ending at `end`.
    pub fn finish(self, end: i64, game: &PcmRing, mic: &PcmRing) -> Result<TakeAudioEnd, String> {
        let total = frames_between(self.origin, end);
        // Both are closed even if the first fails.
        let game_ms = self.game.finish(game, self.origin, total);
        let mic_ms = self.mic.finish(mic, self.origin, total);
        Ok(TakeAudioEnd {
            game_ms: game_ms?,
            mic_ms: mic_ms?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;
    use luminifex_domain::pcm::frames_to_ticks;

    const SECOND: i64 = TICKS_PER_SECOND;
    /// The take starts a while after the timeline's zero.
    const ORIGIN: i64 = 7 * SECOND + 1234;

    /// A ring with `frames` of sound from `start`.
    fn sound(start: i64, frames: usize) -> PcmRing {
        let mut ring = PcmRing::new(600.0);
        ring.push(start, &vec![0.5; frames * 2]);
        ring
    }

    fn silence() -> PcmRing {
        PcmRing::new(600.0)
    }

    /// The left sample of every frame of a take's file.
    fn samples(folder: &Path, file: &str) -> Vec<i16> {
        let bytes = std::fs::read(folder.join(file)).unwrap();
        bytes[44..]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|f| i16::from_le_bytes([f[0], f[1]]))
            .collect()
    }

    #[test]
    fn both_tracks_end_at_the_same_frame() {
        let dir = Scratch::new("take-same-end");
        let (game, mic) = (sound(ORIGIN, 48_000), sound(ORIGIN, 20_000));
        let mut take = TakeAudio::begin(dir.path(), ORIGIN).unwrap();
        take.pump(&game, &mic).unwrap();
        let end = take.finish(ORIGIN + SECOND, &game, &mic).unwrap();
        assert_eq!((end.game_ms, end.mic_ms), (Some(1000), Some(1000)));
        assert_eq!(samples(dir.path(), GAME_AUDIO).len(), 48_000);
        let mic = samples(dir.path(), MIC_AUDIO);
        assert_eq!(mic.len(), 48_000);
        assert!(mic[19_000] != 0 && mic[21_000] == 0);
    }

    #[test]
    fn a_microphone_turned_on_halfway_keeps_its_place() {
        let dir = Scratch::new("take-late-mic");
        let game = sound(ORIGIN, 48_000);
        let mic = sound(ORIGIN + SECOND / 2, 24_000);
        let mut take = TakeAudio::begin(dir.path(), ORIGIN).unwrap();
        take.pump(&game, &silence()).unwrap();
        take.pump(&game, &mic).unwrap();
        take.finish(ORIGIN + SECOND, &game, &mic).unwrap();
        let mic = samples(dir.path(), MIC_AUDIO);
        let first = mic.iter().position(|&s| s != 0).unwrap();
        assert!(first.abs_diff(24_000) <= 1, "{first}");
    }

    #[test]
    fn the_sound_goes_on_while_there_is_no_video() {
        let dir = Scratch::new("take-no-video");
        let mut game = sound(ORIGIN, 48_000);
        let mut take = TakeAudio::begin(dir.path(), ORIGIN).unwrap();
        take.pump(&game, &silence()).unwrap();
        // Nothing here says where the picture is: only the sound moves it on.
        game.push(ORIGIN + SECOND, &vec![0.5; 96_000]);
        take.pump(&game, &silence()).unwrap();
        take.sync().unwrap();
        let written = samples(dir.path(), GAME_AUDIO).len() as u64;
        assert!(written > 96_000 - BLOCK_FRAMES && written <= 96_000);
    }

    #[test]
    fn a_track_that_never_sounded_leaves_no_file() {
        let dir = Scratch::new("take-no-mic");
        let game = sound(ORIGIN, 48_000);
        // Sound from before the take does not count.
        let before = sound(ORIGIN - 2 * SECOND, 48_000);
        let take = TakeAudio::begin(dir.path(), ORIGIN).unwrap();
        let end = take.finish(ORIGIN + SECOND, &game, &before).unwrap();
        assert_eq!((end.game_ms, end.mic_ms), (Some(1000), None));
        assert!(dir.path().join(GAME_AUDIO).exists());
        assert!(!dir.path().join(MIC_AUDIO).exists());
    }

    #[test]
    fn an_hour_of_blocks_does_not_drift() {
        let blocks = 3600 * u64::from(SAMPLE_RATE) / BLOCK_FRAMES;
        for block in 0..=blocks {
            let written = block * BLOCK_FRAMES;
            let from = ORIGIN + ticks_holding(written);
            assert_eq!(frames_between(ORIGIN, from), written);
            let to = from + ticks_holding(BLOCK_FRAMES);
            assert_eq!(ticks_to_frames(to - from) as u64, BLOCK_FRAMES);
        }
        let last = ticks_holding(blocks * BLOCK_FRAMES);
        assert!(last.abs_diff(frames_to_ticks((blocks * BLOCK_FRAMES) as i64)) <= 1);
    }
}
