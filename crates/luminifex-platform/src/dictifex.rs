//! The [`VoiceCleaner`] of the real machine: finds the `dictifex.exe` that
//! Fexarium installed, runs it without a window and at low priority, and writes
//! what it made in the take's manifest. Dictifex lives in a job object, so it
//! never outlives Luminifex.

use std::ffi::OsString;
use std::io::Read;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
    SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
use windows::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW};
use windows::Win32::UI::Shell::FOLDERID_LocalAppData;

use luminifex_domain::ports::{CleanJob, ReadinessCheck, VoiceCleaner};
use luminifex_domain::take::{TakeManifest, MANIFEST, MIC_CLEAN_AUDIO};
use luminifex_domain::voice_clean::{
    args, parse_report, readiness, CleanOptions, CleanReport, Readiness,
};

use crate::clips::known_folder;
use crate::recorder::write_manifest;

/// Points at a `dictifex.exe` of one's own, for tests and development.
const VARIABLE: &str = "LUMINIFEX_DICTIFEX";
/// How long `--version` may take.
const VERSION_WAIT: Duration = Duration::from_secs(3);
/// A cleaning that lasts longer than this is stuck: an hour of voice takes
/// about half a minute.
const CLEAN_WAIT: Duration = Duration::from_secs(15 * 60);
/// The most that is read of what it writes: its answer is one line.
const ANSWER_LIMIT: u64 = 64 * 1024;

/// Where Dictifex is: the variable's exact path, or else where Fexarium puts
/// the active version. It is not looked for on the `Path`.
fn exe_path(variable: Option<OsString>, local_app_data: Option<PathBuf>) -> Option<PathBuf> {
    if let Some(path) = variable.filter(|v| !v.is_empty()) {
        return Some(path.into());
    }
    let apps = local_app_data?.join("Fexarium").join("apps");
    Some(apps.join("dictifex").join("current").join("dictifex.exe"))
}

fn installed_exe() -> Option<PathBuf> {
    exe_path(
        std::env::var_os(VARIABLE),
        known_folder(&FOLDERID_LocalAppData),
    )
}

/// A job object that ends the processes in it when it is closed, which also
/// happens if Luminifex dies.
struct Job(HANDLE);

// SAFETY: a job handle is a kernel object handle, usable from any thread; it is
// closed once, by `Drop`.
unsafe impl Send for Job {}

impl Job {
    fn holding(child: &Child) -> Result<Self, String> {
        // SAFETY: plain creation of an unnamed job; the handle is owned by `Job`.
        let job = Self(
            unsafe { CreateJobObjectW(None, None) }.map_err(|e| format!("no job object: {e}"))?,
        );
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: `limits` is the structure this information class asks for, and
        // its size is the one given.
        unsafe {
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                std::ptr::from_ref(&limits).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        }
        .map_err(|e| format!("could not limit the job object: {e}"))?;
        // SAFETY: the child's handle is open while `child` is borrowed.
        unsafe { AssignProcessToJobObject(job.0, HANDLE(child.as_raw_handle())) }
            .map_err(|e| format!("could not put Dictifex in the job object: {e}"))?;
        Ok(job)
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: the handle is open and this is its only owner.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

/// A run of Dictifex: no window, below normal priority, its output read as it
/// comes so it never blocks on a full pipe.
struct Run {
    child: Child,
    /// Kept to end the process with this run.
    _job: Job,
    reader: Option<JoinHandle<String>>,
    started: Instant,
    limit: Duration,
}

impl Run {
    fn spawn(exe: &Path, args: &[OsString], limit: Duration) -> Result<Self, String> {
        let mut child = Command::new(exe)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW.0 | BELOW_NORMAL_PRIORITY_CLASS.0)
            .spawn()
            .map_err(|e| format!("could not run Dictifex: {e}"))?;
        let job = match Job::holding(&child) {
            Ok(job) => job,
            Err(why) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(why);
            }
        };
        let reader = child.stdout.take().map(|out| {
            std::thread::spawn(move || {
                let mut text = Vec::new();
                // What could not be read is simply an answer that is missing.
                let _ = out.take(ANSWER_LIMIT).read_to_end(&mut text);
                String::from_utf8_lossy(&text).into_owned()
            })
        });
        Ok(Self {
            child,
            _job: job,
            reader,
            started: Instant::now(),
            limit,
        })
    }

    /// How it ended and what it wrote, once it has.
    fn poll(&mut self) -> Option<Result<(ExitStatus, String), String>> {
        match self.child.try_wait() {
            Ok(None) if self.started.elapsed() < self.limit => None,
            Ok(None) => {
                self.stop();
                Some(Err("Dictifex took too long".into()))
            }
            Ok(Some(status)) => {
                let text = self.reader.take().and_then(|r| r.join().ok());
                Some(Ok((status, text.unwrap_or_default())))
            }
            Err(e) => Some(Err(format!("could not wait for Dictifex: {e}"))),
        }
    }

    /// Ends it and waits until it is gone, so its files are free.
    fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            self.stop();
        }
    }
}

/// What the `dictifex.exe` at `exe` says it is.
fn ask_version(exe: Option<&Path>) -> Readiness {
    let answer = exe.filter(|path| path.is_file()).and_then(|path| {
        let mut run = Run::spawn(path, &["--version".into()], VERSION_WAIT).ok()?;
        loop {
            match run.poll() {
                Some(Ok((status, text))) => return status.success().then_some(text),
                Some(Err(why)) => {
                    luminifex_domain::log_warn!("dictifex --version: {why}");
                    return None;
                }
                None => std::thread::sleep(Duration::from_millis(5)),
            }
        }
    });
    readiness(answer.as_deref())
}

struct Check(Receiver<Readiness>);

impl ReadinessCheck for Check {
    fn poll(&mut self) -> Option<Readiness> {
        match self.0.try_recv() {
            Ok(found) => Some(found),
            Err(std::sync::mpsc::TryRecvError::Empty) => None,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => Some(Readiness::Missing),
        }
    }
}

struct Cleaning(Run);

impl CleanJob for Cleaning {
    fn poll(&mut self) -> Option<Result<CleanReport, String>> {
        Some(self.0.poll()?.and_then(|(status, text)| {
            let report = parse_report(&text);
            match report {
                Ok(_) if !status.success() => Err(format!("Dictifex ended with {status}")),
                Err(why) if !status.success() => Err(format!("{why} ({status})")),
                other => other,
            }
        }))
    }

    fn cancel(&mut self) {
        self.0.stop();
    }
}

/// Dictifex as installed on this PC.
#[derive(Default)]
pub struct Dictifex {
    /// A fixed place instead of the installed one (tests).
    exe: Option<PathBuf>,
}

impl Dictifex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Looked for again each time: Fexarium may install or update it while
    /// Luminifex runs.
    fn exe(&self) -> Option<PathBuf> {
        self.exe.clone().or_else(installed_exe)
    }
}

impl VoiceCleaner for Dictifex {
    fn readiness(&self) -> Readiness {
        ask_version(self.exe().as_deref())
    }

    fn readiness_later(&self) -> Box<dyn ReadinessCheck> {
        let (sender, receiver) = channel();
        let exe = self.exe();
        std::thread::spawn(move || {
            // Nobody waits for the answer if the program is closing.
            let _ = sender.send(ask_version(exe.as_deref()));
        });
        Box::new(Check(receiver))
    }

    fn start(&self, folder: &Path, options: &CleanOptions) -> Result<Box<dyn CleanJob>, String> {
        let exe = self.exe().ok_or("Dictifex is not installed")?;
        let run = Run::spawn(&exe, &args(folder, options), CLEAN_WAIT)?;
        Ok(Box::new(Cleaning(run)))
    }

    fn finish(&self, folder: &Path, report: &CleanReport) -> Result<(), String> {
        let text = std::fs::read_to_string(folder.join(MANIFEST))
            .map_err(|e| format!("could not read the take's manifest: {e}"))?;
        let manifest = TakeManifest::from_json(&text)?.with_clean_mic(report)?;
        write_manifest(folder, &manifest)
    }

    fn discard_part(&self, folder: &Path) {
        // Only this name: the half-written file of the cleaning that was run.
        let part = folder.join(format!("{MIC_CLEAN_AUDIO}.part"));
        match std::fs::remove_file(&part) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                luminifex_domain::log_warn!("could not remove a half-written voice: {e}");
            }
            _ => {}
        }
    }
}

#[cfg(test)]
#[path = "dictifex_tests.rs"]
mod tests;
