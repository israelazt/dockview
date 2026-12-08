//! A fake Dictifex: it notes what it was asked and answers what the test says.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use luminifex_domain::ports::{CleanJob, ReadinessCheck, VoiceCleaner};
use luminifex_domain::voice_clean::{CleanOptions, CleanReport, Readiness, MIN_DICTIFEX};

pub struct VoiceWorld {
    pub readiness: Readiness,
    /// How many times it was asked while the user waited.
    pub asked: u32,
    /// How many times it was looked for in the background.
    pub looked: u32,
    pub started: Vec<(PathBuf, CleanOptions)>,
    /// What the cleaning that runs answers, once the test says.
    pub result: Option<Result<CleanReport, String>>,
    pub finished: Vec<PathBuf>,
    pub discarded: Vec<PathBuf>,
    pub cancelled: u32,
    pub start_error: Option<String>,
    pub finish_error: Option<String>,
}

impl Default for VoiceWorld {
    fn default() -> Self {
        Self {
            readiness: Readiness::Ready(MIN_DICTIFEX),
            asked: 0,
            looked: 0,
            started: Vec::new(),
            result: None,
            finished: Vec::new(),
            discarded: Vec::new(),
            cancelled: 0,
            start_error: None,
            finish_error: None,
        }
    }
}

pub type SharedVoice = Arc<Mutex<VoiceWorld>>;

/// A cleaning that went well.
pub fn report() -> CleanReport {
    CleanReport {
        dictifex: "0.2.0".into(),
        output: "audio-mic-limpio.wav".into(),
        sample_rate: 48_000,
        channels: 1,
        noise: "medio".into(),
        echo: "no".into(),
        voice: "natural".into(),
        target: "video".into(),
        below_target: false,
        no_silence: false,
    }
}

pub struct FakeVoice(pub SharedVoice);

struct FakeCheck(Readiness);

impl ReadinessCheck for FakeCheck {
    fn poll(&mut self) -> Option<Readiness> {
        Some(self.0)
    }
}

struct FakeJob(SharedVoice);

impl CleanJob for FakeJob {
    fn poll(&mut self) -> Option<Result<CleanReport, String>> {
        self.0.lock().unwrap().result.take()
    }

    fn cancel(&mut self) {
        self.0.lock().unwrap().cancelled += 1;
    }
}

impl VoiceCleaner for FakeVoice {
    fn readiness(&self) -> Readiness {
        let mut world = self.0.lock().unwrap();
        world.asked += 1;
        world.readiness
    }

    fn readiness_later(&self) -> Box<dyn ReadinessCheck> {
        let mut world = self.0.lock().unwrap();
        world.looked += 1;
        Box::new(FakeCheck(world.readiness))
    }

    fn start(&self, folder: &Path, options: &CleanOptions) -> Result<Box<dyn CleanJob>, String> {
        let mut world = self.0.lock().unwrap();
        if let Some(why) = world.start_error.clone() {
            return Err(why);
        }
        world.started.push((folder.to_owned(), *options));
        Ok(Box::new(FakeJob(Arc::clone(&self.0))))
    }

    fn finish(&self, folder: &Path, _: &CleanReport) -> Result<(), String> {
        let mut world = self.0.lock().unwrap();
        if let Some(why) = world.finish_error.clone() {
            return Err(why);
        }
        world.finished.push(folder.to_owned());
        Ok(())
    }

    fn discard_part(&self, folder: &Path) {
        self.0.lock().unwrap().discarded.push(folder.to_owned());
    }
}
