//! The movie ready to share of a clip by parts: the same pictures, not encoded
//! again, with the mix, the game and the microphone as sound tracks, like a
//! clip of the Studio. The parts are the clip; this is a convenience, so
//! failing to make it loses nothing else.

use luminifex_domain::take::READY_VIDEO;

use super::clip::{audio_tracks, write_clip};
use super::clip_take::ClipParts;
use super::*;

/// What writes the movie.
pub(super) trait ReadyWriter:
    Fn(&[Arc<EncodedFrame>], &[Vec<i16>], Option<&[u8]>, EncodeSettings, &Path) -> Result<(), String>
{
}

impl<W> ReadyWriter for W where
    W: Fn(
        &[Arc<EncodedFrame>],
        &[Vec<i16>],
        Option<&[u8]>,
        EncodeSettings,
        &Path,
    ) -> Result<(), String>
{
}

/// The real writer.
pub(super) fn write_ready(
    frames: &[Arc<EncodedFrame>],
    tracks: &[Vec<i16>],
    header: Option<&[u8]>,
    stream: EncodeSettings,
    path: &Path,
) -> Result<(), String> {
    write_clip(frames, tracks, header, Some(stream), path).map(drop)
}

/// Adds the movie to the clip already saved in `folder`.
pub(super) fn add_ready(
    parts: ClipParts,
    folder: &Path,
    saved: SavedClip,
    write: impl ReadyWriter,
) -> SavedClip {
    let Some(stream) = parts.stream else {
        return saved;
    };
    let path = folder.join(READY_VIDEO);
    let tracks = audio_tracks(parts.game, parts.mic);
    match write(
        &parts.frames,
        &tracks,
        parts.header.as_deref(),
        stream,
        &path,
    ) {
        Ok(()) => SavedClip {
            bytes: saved.bytes + std::fs::metadata(&path).map_or(0, |m| m.len()),
            ..saved
        },
        Err(why) => {
            luminifex_domain::log_warn!("no {READY_VIDEO} for the clip: {why}");
            let _ = std::fs::remove_file(&path);
            SavedClip {
                ready_failed: true,
                ..saved
            }
        }
    }
}
