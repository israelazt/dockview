//! A WAV file written as the sound arrives: 16-bit PCM, 48 kHz, stereo. The
//! sizes in its header are brought up to date on every [`WavWriter::sync`], so
//! a program that closes halfway leaves a file that plays.

use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::Path;

use luminifex_domain::audio_sync::{CHANNELS, SAMPLE_RATE};

/// The header: RIFF, the format chunk and the start of the data chunk.
const HEADER_BYTES: u64 = 44;
/// Bytes of one frame (a 16-bit sample per channel).
const FRAME_BYTES: u64 = CHANNELS as u64 * 2;
/// Data at which a file is full (about 5.8 hours): its header counts in 32
/// bits.
pub const WAV_MAX_BYTES: u64 = 4_000_000_000;
/// The most frames a file is padded to.
pub const WAV_MAX_FRAMES: u64 = WAV_MAX_BYTES / FRAME_BYTES;

fn text(e: std::io::Error) -> String {
    format!("could not write the sound: {e}")
}

/// The header of a file with `data` bytes of sound.
fn header(data: u64) -> [u8; HEADER_BYTES as usize] {
    let data = u32::try_from(data).unwrap_or(u32::MAX - HEADER_BYTES as u32);
    let block = FRAME_BYTES as u16;
    let per_second = SAMPLE_RATE * u32::from(block);
    let mut out = [0u8; HEADER_BYTES as usize];
    let fields: [&[u8]; 13] = [
        b"RIFF",
        &(data + HEADER_BYTES as u32 - 8).to_le_bytes(),
        b"WAVE",
        b"fmt ",
        &16u32.to_le_bytes(),
        &1u16.to_le_bytes(), // PCM
        &(CHANNELS as u16).to_le_bytes(),
        &SAMPLE_RATE.to_le_bytes(),
        &per_second.to_le_bytes(),
        &block.to_le_bytes(),
        &16u16.to_le_bytes(), // bits per sample
        b"data",
        &data.to_le_bytes(),
    ];
    let mut at = 0;
    for field in fields {
        out[at..at + field.len()].copy_from_slice(field);
        at += field.len();
    }
    out
}

pub struct WavWriter {
    file: BufWriter<File>,
    data_bytes: u64,
}

impl WavWriter {
    pub fn create(path: &Path) -> Result<Self, String> {
        let mut file = BufWriter::new(File::create(path).map_err(text)?);
        file.write_all(&header(0)).map_err(text)?;
        Ok(Self {
            file,
            data_bytes: 0,
        })
    }

    /// Appends interleaved stereo samples.
    pub fn write(&mut self, samples: &[i16]) -> Result<(), String> {
        let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        self.file.write_all(&bytes).map_err(text)?;
        self.data_bytes += bytes.len() as u64;
        Ok(())
    }

    /// Frames written so far.
    pub fn frames(&self) -> u64 {
        self.data_bytes / FRAME_BYTES
    }

    pub fn is_full(&self) -> bool {
        self.data_bytes >= WAV_MAX_BYTES
    }

    /// Brings the header up to date with what has been written.
    pub fn sync(&mut self) -> Result<(), String> {
        self.file.flush().map_err(text)?;
        rewrite_header(self.file.get_mut(), self.data_bytes)?;
        self.file
            .seek(SeekFrom::Start(HEADER_BYTES + self.data_bytes))
            .map_err(text)?;
        Ok(())
    }

    /// Closes the file at exactly `total_frames`, adding silence or cutting.
    pub fn finish(mut self, total_frames: u64) -> Result<(), String> {
        self.file.flush().map_err(text)?;
        let data = total_frames.min(WAV_MAX_FRAMES) * FRAME_BYTES;
        let file = self.file.get_mut();
        file.set_len(HEADER_BYTES + data).map_err(text)?;
        rewrite_header(file, data)
    }
}

fn rewrite_header(file: &mut File, data: u64) -> Result<(), String> {
    file.seek(SeekFrom::Start(0)).map_err(text)?;
    file.write_all(&header(data)).map_err(text)?;
    file.flush().map_err(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;

    fn u32_at(bytes: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
    }

    /// Checks the header against the file and returns the frames it declares.
    fn declared_frames(path: &Path) -> u64 {
        let bytes = std::fs::read(path).unwrap();
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..16], b"WAVEfmt ");
        assert_eq!(&bytes[36..40], b"data");
        assert_eq!(u32_at(&bytes, 24), 48_000);
        assert_eq!(u32_at(&bytes, 28), 192_000);
        assert_eq!(u32_at(&bytes, 4) as usize, bytes.len() - 8);
        assert_eq!(u32_at(&bytes, 40) as usize, bytes.len() - 44);
        u64::from(u32_at(&bytes, 40)) / 4
    }

    #[test]
    fn a_wav_has_a_valid_header_after_every_sync() {
        let dir = Scratch::new("wav-sync");
        let path = dir.path().join("a.wav");
        let mut wav = WavWriter::create(&path).unwrap();
        for round in 1..=3 {
            wav.write(&[7i16; 2000]).unwrap();
            wav.sync().unwrap();
            assert_eq!(declared_frames(&path), round * 1000);
        }
        assert_eq!(wav.frames(), 3000);
        assert!(!wav.is_full());
    }

    #[test]
    fn finishing_pads_or_cuts_to_the_length_asked() {
        let dir = Scratch::new("wav-finish");
        for (name, asked) in [("longer.wav", 1500), ("shorter.wav", 400)] {
            let path = dir.path().join(name);
            let mut wav = WavWriter::create(&path).unwrap();
            wav.write(&[7i16; 2000]).unwrap();
            wav.finish(asked).unwrap();
            assert_eq!(declared_frames(&path), asked);
            let data = std::fs::read(&path).unwrap().split_off(44);
            assert_eq!(data[0], 7);
            let last = data[data.len() - 2];
            assert_eq!(last, if asked > 1000 { 0 } else { 7 });
        }
    }
}
