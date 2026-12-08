//! The camera's pictures compressed, once: into the footage the buffer keeps
//! and, during a take, into `camara.mp4` on the same zero of time as the
//! game's video. A change of size starts over: new footage and, in a take,
//! another file.

use std::sync::Arc;
use std::time::Instant;

use luminifex_domain::camera::CameraFeed;
use luminifex_domain::encoded::EncodedFrame;
use luminifex_domain::frame::{Frame, FrameTap, PixelFormat};
use luminifex_domain::pcm::PcmRing;
use luminifex_domain::recording::part_path;
use luminifex_domain::take::CAMERA_VIDEO;

use super::camera_feed::CameraControls;
use super::take_camera::{camera_track, CameraLink};
use crate::encode::{sequence_header, tight_nv12, EncodeSettings, H264Encoder};
use crate::mf::MfSession;
use crate::recording::{ActiveRecording, CATCH_UP};

/// 100 ns units per millisecond.
const MILLISECOND: i64 = 10_000;

fn millis(ticks: i64) -> u64 {
    (ticks.max(0) / MILLISECOND) as u64
}

/// The camera's encoder and where what it gives goes.
pub(super) struct CameraVideo {
    controls: Arc<CameraControls>,
    /// The zero of the shared timeline.
    epoch: Instant,
    feed: CameraFeed,
    encoder: Option<H264Encoder>,
    /// The take being recorded, if any.
    take: Option<TakeFile>,
    /// The newest timestamp given to an encoder.
    last: i64,
    scratch: Vec<u8>,
    /// Dropped last, after the encoder and the file.
    session: MfSession,
}

impl CameraVideo {
    pub(super) fn new(
        controls: &Arc<CameraControls>,
        epoch: Instant,
        feed: CameraFeed,
    ) -> Result<Self, String> {
        Ok(Self {
            controls: Arc::clone(controls),
            epoch,
            feed,
            encoder: None,
            take: None,
            last: i64::MIN,
            scratch: Vec::new(),
            session: MfSession::start().map_err(|e| e.message())?,
        })
    }

    /// Takes up a take that is waiting, and once it has begun asks for a
    /// keyframe so its file can start soon.
    pub(super) fn take_up(&mut self) {
        if self.take.is_none() {
            self.take = self.controls.waiting_take().map(TakeFile::new);
        }
        let Some(take) = self.take.as_mut() else {
            return;
        };
        if !take.asked && take.link.origin().is_some() {
            take.asked = true;
            if let Some(Err(e)) = self.encoder.as_mut().map(H264Encoder::request_keyframe) {
                // There is a keyframe every half second anyway.
                luminifex_domain::log_warn!("no keyframe for the camera: {}", e.message());
            }
        }
    }

    pub(super) fn take_is_over(&self) -> bool {
        self.take.as_ref().is_some_and(|t| t.link.is_over())
    }

    /// Compresses `frame`. One that is not later than the last is left out.
    pub(super) fn push(&mut self, frame: &Frame) -> Result<(), String> {
        let at = (frame
            .arrived
            .saturating_duration_since(self.epoch)
            .as_nanos()
            / 100) as i64;
        if at <= self.last {
            return Ok(());
        }
        // A picture from after the take ended goes only to the footage.
        if self
            .take
            .as_ref()
            .is_some_and(|t| !t.link.wants(frame.arrived))
        {
            self.finish_take()?;
        }
        if frame.format != PixelFormat::Nv12 {
            return Err("only NV12 video can be recorded".into());
        }
        let wanted = EncodeSettings {
            width: frame.width,
            height: frame.height,
            fps: self.feed.fps,
            bitrate_bps: self.feed.bitrate_mbps.saturating_mul(1_000_000),
        };
        self.prepare(wanted)?;
        let Some(encoder) = self.encoder.as_mut() else {
            return Ok(());
        };
        let encoded = encoder
            .encode(tight_nv12(frame, &mut self.scratch), at)
            .map_err(|e| e.message())?;
        self.last = at;
        self.keep(&encoded);
        Ok(())
    }

    /// Makes sure there is an encoder for `wanted`. Footage of another size is
    /// forgotten, once the take has had the last of it.
    fn prepare(&mut self, wanted: EncodeSettings) -> Result<(), String> {
        let resized = self
            .controls
            .footage()
            .settings
            .is_some_and(|s| s != wanted);
        if resized {
            self.flush()?;
            if let Some(Err(e)) = self.take.as_mut().map(TakeFile::next_part) {
                self.drop_take(&e);
            }
            self.controls.footage().ring.clear();
        }
        if self.encoder.is_none() {
            // A keyframe every half second: a take or a clip can begin there.
            let gop = (wanted.fps / 2).max(1);
            let encoder =
                H264Encoder::with_gop(&self.session, &wanted, gop).map_err(|e| e.message())?;
            self.encoder = Some(encoder);
            self.controls.footage().settings = Some(wanted);
        }
        Ok(())
    }

    /// Gets what the encoder still holds and lets it go; the next picture gets
    /// a new one.
    fn flush(&mut self) -> Result<(), String> {
        let Some(encoder) = self.encoder.as_mut() else {
            return Ok(());
        };
        let left = encoder.flush().map_err(|e| e.message());
        if let Ok(frames) = &left {
            self.keep(frames);
        }
        self.encoder = None;
        left.map(drop)
    }

    /// Keeps compressed pictures, and gives them to the take.
    fn keep(&mut self, encoded: &[EncodedFrame]) {
        let header = self
            .encoder
            .as_ref()
            .filter(|_| encoded.iter().any(|e| e.keyframe))
            .and_then(|e| e.output_type().ok())
            .and_then(|t| sequence_header(&t));
        {
            let mut footage = self.controls.footage();
            if header.is_some() {
                footage.header = header;
            }
            for frame in encoded {
                footage.ring.push(frame.clone());
            }
        }
        let written = match self.take.as_mut() {
            Some(take) => take.write(&self.session, &self.controls, encoded),
            None => Ok(()),
        };
        if let Err(e) = written {
            self.drop_take(&e);
        }
    }

    /// Ends the take's video with the pictures already waiting, and says it is
    /// done. The camera goes on.
    pub(super) fn end_take(&mut self, tap: &FrameTap) -> Result<(), String> {
        if self.take.is_none() {
            return Ok(());
        }
        let queued = (0..tap.pending()).try_for_each(|_| {
            let Some(frame) = tap.take(std::time::Duration::ZERO) else {
                return Ok(());
            };
            let pushed = self.push(&frame);
            tap.recycle(frame);
            pushed
        });
        let finished = self.finish_take();
        queued.and(finished)
    }

    /// Closes the take's video with what the encoder still holds.
    fn finish_take(&mut self) -> Result<(), String> {
        if self.take.is_none() {
            return Ok(());
        }
        let flushed = self.flush();
        // The take may have begun with pictures that were already kept.
        self.keep(&[]);
        if let Some(mut take) = self.take.take() {
            if let Err(e) = take.close() {
                self.controls.fail(&e);
            }
            take.link.close();
        }
        flushed
    }

    /// Gives up the take's video after a disk error; what was written stays.
    fn drop_take(&mut self, why: &str) {
        if let Some(mut take) = self.take.take() {
            self.controls.fail(why);
            let _ = take.close();
            take.link.close();
        }
    }
}

/// The camera's files of one take.
struct TakeFile {
    link: Arc<CameraLink>,
    file: Option<ActiveRecording>,
    /// Which video of the camera comes next (1 is the first).
    part: u32,
    /// Whether a keyframe has been asked for.
    asked: bool,
}

impl TakeFile {
    fn new(link: Arc<CameraLink>) -> Self {
        Self {
            link,
            file: None,
            part: 1,
            asked: false,
        }
    }

    /// Writes the new pictures, opening a file for them if there is none.
    fn write(
        &mut self,
        session: &MfSession,
        controls: &CameraControls,
        new: &[EncodedFrame],
    ) -> Result<(), String> {
        let Some(origin) = self.link.origin() else {
            return Ok(());
        };
        match self.file.as_mut() {
            Some(file) => new.iter().try_for_each(|f| file.write_frame(f))?,
            None => self.begin(session, controls, origin, new)?,
        }
        if let Some(file) = self.file.as_mut() {
            file.catch_up(CATCH_UP)?;
            self.link.lasts_until(millis(file.video_end() - origin));
        }
        Ok(())
    }

    /// Opens a file at a keyframe. The first one of the take begins at the
    /// first keyframe since the take did, which may be among those already
    /// kept; a later one waits for a new keyframe.
    fn begin(
        &mut self,
        session: &MfSession,
        controls: &CameraControls,
        origin: i64,
        new: &[EncodedFrame],
    ) -> Result<(), String> {
        // Taken out, so the footage is not held while the file is written.
        let (kept, header, settings) = {
            let footage = controls.footage();
            let kept = (self.part == 1).then(|| footage.ring.window(origin, i64::MAX));
            (kept, footage.header.clone(), footage.settings)
        };
        let frames = kept.unwrap_or_else(|| {
            let from_a_keyframe = new.iter().skip_while(|f| !f.keyframe);
            from_a_keyframe.cloned().map(Arc::new).collect()
        });
        let (Some((first, rest)), Some(settings)) = (frames.split_first(), settings) else {
            return Ok(());
        };
        let path = part_path(&self.link.folder().join(CAMERA_VIDEO), self.part);
        let mut file =
            ActiveRecording::begin(session, &path, &settings, header.as_deref(), 0, first)?;
        let start = millis(first.timestamp - origin);
        self.link.add(camera_track(&path, start, &settings));
        file.write_later(rest.iter().cloned());
        self.file = Some(file);
        Ok(())
    }

    /// Closes the file being written, if any.
    fn close(&mut self) -> Result<(), String> {
        let Some(file) = self.file.take() else {
            return Ok(());
        };
        let silence = PcmRing::new(0.0);
        file.finish(&silence, &silence).map(drop)
    }

    /// Closes the file; what comes next goes to another.
    fn next_part(&mut self) -> Result<(), String> {
        if self.file.is_some() {
            self.part += 1;
        }
        self.close()
    }
}
