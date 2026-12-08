//! The port to the program that cleans voices (Dictifex).

use std::path::Path;

use crate::voice_clean::{CleanOptions, CleanReport, Readiness};

/// Runs Dictifex on takes and writes what it made in their manifests.
pub trait VoiceCleaner: Send {
    /// Whether there is a Dictifex to use, asked now. It runs the program, so
    /// it is only for when the user is waiting for the answer.
    fn readiness(&self) -> Readiness;

    /// The same question, answered in the background.
    fn readiness_later(&self) -> Box<dyn ReadinessCheck>;

    /// Starts cleaning the microphone of the take in `folder`.
    fn start(&self, folder: &Path, options: &CleanOptions) -> Result<Box<dyn CleanJob>, String>;

    /// Adds the clean microphone to the manifest of the take.
    fn finish(&self, folder: &Path, report: &CleanReport) -> Result<(), String>;

    /// Removes the half-written clean file a cancelled cleaning left.
    fn discard_part(&self, folder: &Path);
}

pub trait ReadinessCheck: Send {
    /// The answer, once there is one.
    fn poll(&mut self) -> Option<Readiness>;
}

/// A cleaning in progress.
pub trait CleanJob: Send {
    /// How it ended, once it has.
    fn poll(&mut self) -> Option<Result<CleanReport, String>>;

    /// Stops it, and returns once nothing of it is running.
    fn cancel(&mut self);
}
