//! The takes whose voice Dictifex cleans: a queue, one at a time, and what is
//! known about the Dictifex there is. It works against the [`VoiceCleaner`]
//! port and reports with [`AppEvent`]s.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use luminifex_domain::events::AppEvent;
use luminifex_domain::ports::{CleanJob, ReadinessCheck, VoiceCleaner};
use luminifex_domain::voice_clean::{CleanOptions, CleanReport, Readiness};

/// How long a cleaning waits before it starts: a notice replaces the one on
/// screen, and "saved" has to be read before "cleaning".
const PAUSE: Duration = Duration::from_millis(2600);

struct Request {
    folder: PathBuf,
    options: CleanOptions,
}

struct Running {
    folder: PathBuf,
    job: Box<dyn CleanJob>,
}

pub struct VoiceService {
    cleaner: Box<dyn VoiceCleaner>,
    waiting: VecDeque<Request>,
    running: Option<Running>,
    /// When the next one starts.
    start_at: Option<Instant>,
    /// How many of the cleanings asked for since the queue was last empty are
    /// over, and how many there were.
    done: usize,
    total: usize,
    readiness: Option<Readiness>,
    checking: Option<Box<dyn ReadinessCheck>>,
    events: Vec<AppEvent>,
}

/// What a take is called in the log: its folder's name, never where it is.
fn name(folder: &Path) -> String {
    folder
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}

impl VoiceService {
    pub fn new(cleaner: Box<dyn VoiceCleaner>) -> Self {
        Self {
            cleaner,
            waiting: VecDeque::new(),
            running: None,
            start_at: None,
            done: 0,
            total: 0,
            readiness: None,
            checking: None,
            events: Vec::new(),
        }
    }

    /// What happened since the last call.
    pub fn take_events(&mut self) -> Vec<AppEvent> {
        std::mem::take(&mut self.events)
    }

    /// The Dictifex there is, once it has been looked for.
    pub fn readiness(&self) -> Option<Readiness> {
        self.readiness
    }

    /// Looks for Dictifex in the background.
    pub fn refresh(&mut self) {
        self.checking = Some(self.cleaner.readiness_later());
    }

    /// Looks for Dictifex while the user waits.
    pub fn check_now(&mut self) -> Readiness {
        let found = self.cleaner.readiness();
        self.checking = None;
        self.readiness = Some(found);
        found
    }

    /// Cleans the take in `folder` when its turn comes.
    pub fn enqueue(&mut self, folder: PathBuf, options: CleanOptions) {
        self.waiting.push_back(Request { folder, options });
        self.total += 1;
    }

    /// While there are cleanings: which one is on and out of how many.
    pub fn progress(&self) -> Option<(usize, usize)> {
        (self.total > 0).then(|| (self.done + 1, self.total))
    }

    pub fn tick(&mut self, now: Instant) {
        if let Some(found) = self.checking.as_mut().and_then(|c| c.poll()) {
            self.readiness = Some(found);
            self.checking = None;
        }
        if let Some(running) = &mut self.running {
            let Some(result) = running.job.poll() else {
                return;
            };
            let folder = std::mem::take(&mut running.folder);
            self.running = None;
            self.close(&folder, result);
        } else if !self.waiting.is_empty() && now >= *self.start_at.get_or_insert(now + PAUSE) {
            self.start_next();
        }
    }

    fn start_next(&mut self) {
        self.start_at = None;
        let Some(request) = self.waiting.pop_front() else {
            return;
        };
        match self.cleaner.start(&request.folder, &request.options) {
            Ok(job) => {
                self.events.push(AppEvent::VoiceCleaning);
                self.running = Some(Running {
                    folder: request.folder,
                    job,
                });
            }
            Err(why) => self.close(&request.folder, Err(why)),
        }
    }

    /// One cleaning is over, well or not.
    fn close(&mut self, folder: &Path, result: Result<CleanReport, String>) {
        let written = result.and_then(|report| {
            self.cleaner.finish(folder, &report)?;
            Ok(report)
        });
        let event = match written {
            Ok(report) => {
                if report.no_silence {
                    luminifex_domain::log_info!(
                        "voice of {}: no silence to learn the noise from",
                        name(folder)
                    );
                }
                if report.below_target {
                    AppEvent::VoiceCleanedLow
                } else {
                    AppEvent::VoiceCleaned
                }
            }
            Err(why) => {
                luminifex_domain::log_warn!("voice of {} not cleaned: {why}", name(folder));
                self.cleaner.discard_part(folder);
                // It may have been removed or replaced since it was looked for.
                self.refresh();
                AppEvent::VoiceCleanFailed
            }
        };
        self.events.push(event);
        self.done += 1;
        if self.waiting.is_empty() {
            (self.done, self.total) = (0, 0);
        }
    }

    /// The program is closing: the cleaning that runs is stopped and leaves
    /// nothing half written; the ones that wait are dropped. Their takes keep
    /// the original microphone.
    pub fn shutdown(&mut self) {
        if let Some(mut running) = self.running.take() {
            running.job.cancel();
            self.cleaner.discard_part(&running.folder);
            luminifex_domain::log_info!("closing: voice of {} not cleaned", name(&running.folder));
        }
        for request in self.waiting.drain(..) {
            luminifex_domain::log_info!("closing: voice of {} not cleaned", name(&request.folder));
        }
        (self.done, self.total) = (0, 0);
    }
}

impl Drop for VoiceService {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::voice::{report, FakeVoice, SharedVoice};

    struct Bench {
        service: VoiceService,
        voice: SharedVoice,
        now: Instant,
    }

    impl Bench {
        fn new() -> Self {
            let voice = SharedVoice::default();
            Self {
                service: VoiceService::new(Box::new(FakeVoice(voice.clone()))),
                voice,
                now: Instant::now(),
            }
        }

        fn enqueue(&mut self, folder: &str) {
            self.service.enqueue(folder.into(), CleanOptions::default());
        }

        /// A turn, and another once the pause is over.
        fn turn(&mut self) -> Vec<AppEvent> {
            self.service.tick(self.now);
            self.now += PAUSE;
            self.service.tick(self.now);
            self.service.take_events()
        }

        fn answer(&mut self, result: Result<CleanReport, String>) -> Vec<AppEvent> {
            self.voice.lock().unwrap().result = Some(result);
            self.service.tick(self.now);
            self.service.take_events()
        }
    }

    #[test]
    fn three_takes_are_cleaned_one_after_another_in_order() {
        let mut bench = Bench::new();
        for folder in ["a", "b", "c"] {
            bench.enqueue(folder);
        }
        for (at, folder) in ["a", "b", "c"].iter().enumerate() {
            assert_eq!(bench.turn(), vec![AppEvent::VoiceCleaning]);
            assert_eq!(bench.service.progress(), Some((at + 1, 3)));
            // One at a time: nothing else starts while this one runs.
            assert!(bench.turn().is_empty());
            assert_eq!(bench.voice.lock().unwrap().started.len(), at + 1);
            assert_eq!(
                bench.voice.lock().unwrap().started[at].0,
                PathBuf::from(folder)
            );
            assert_eq!(bench.answer(Ok(report())), vec![AppEvent::VoiceCleaned]);
        }
        assert_eq!(bench.service.progress(), None);
        assert_eq!(bench.voice.lock().unwrap().finished.len(), 3);
    }

    #[test]
    fn a_cleaning_waits_so_that_the_notice_before_it_can_be_read() {
        let mut bench = Bench::new();
        bench.enqueue("a");
        bench.service.tick(bench.now);
        bench
            .service
            .tick(bench.now + PAUSE - Duration::from_millis(1));
        assert!(bench.voice.lock().unwrap().started.is_empty());
        bench.service.tick(bench.now + PAUSE);
        assert_eq!(bench.voice.lock().unwrap().started.len(), 1);
    }

    #[test]
    fn a_failure_says_the_original_is_intact_and_the_next_one_goes_on() {
        let mut bench = Bench::new();
        bench.enqueue("a");
        bench.enqueue("b");
        bench.turn();
        let said = bench.answer(Err("disk full".into()));
        assert_eq!(said, vec![AppEvent::VoiceCleanFailed]);
        assert_eq!(bench.voice.lock().unwrap().discarded, [PathBuf::from("a")]);
        assert_eq!(bench.turn(), vec![AppEvent::VoiceCleaning]);
        assert_eq!(bench.service.progress(), Some((2, 2)));
    }

    #[test]
    fn a_cleaner_that_cannot_start_fails_that_take_and_goes_on() {
        let mut bench = Bench::new();
        bench.voice.lock().unwrap().start_error = Some("not there".into());
        bench.enqueue("a");
        assert_eq!(bench.turn(), vec![AppEvent::VoiceCleanFailed]);
        assert_eq!(bench.service.progress(), None);
    }

    #[test]
    fn a_quiet_take_says_it_did_not_reach_the_level() {
        let mut bench = Bench::new();
        bench.enqueue("a");
        bench.turn();
        let quiet = CleanReport {
            below_target: true,
            ..report()
        };
        assert_eq!(bench.answer(Ok(quiet)), vec![AppEvent::VoiceCleanedLow]);
    }

    #[test]
    fn closing_cancels_the_running_one_and_drops_the_rest() {
        let mut bench = Bench::new();
        bench.enqueue("a");
        bench.enqueue("b");
        bench.turn();
        bench.service.shutdown();
        {
            let voice = bench.voice.lock().unwrap();
            assert_eq!(voice.cancelled, 1);
            assert_eq!(voice.discarded, [PathBuf::from("a")]);
            assert!(voice.finished.is_empty());
        }
        assert_eq!(bench.service.progress(), None);
        assert!(bench.turn().is_empty());
        assert_eq!(bench.voice.lock().unwrap().started.len(), 1);
    }

    #[test]
    fn the_manifest_is_written_only_after_a_good_report() {
        let mut bench = Bench::new();
        bench.enqueue("a");
        bench.turn();
        assert!(bench.voice.lock().unwrap().finished.is_empty());
        bench.answer(Err("no".into()));
        assert!(bench.voice.lock().unwrap().finished.is_empty());
        bench.enqueue("b");
        bench.turn();
        bench.voice.lock().unwrap().finish_error = Some("read only".into());
        assert_eq!(bench.answer(Ok(report())), vec![AppEvent::VoiceCleanFailed]);
    }

    #[test]
    fn what_is_known_of_dictifex_arrives_by_itself() {
        let mut bench = Bench::new();
        assert_eq!(bench.service.readiness(), None);
        bench.voice.lock().unwrap().readiness = Readiness::Missing;
        bench.service.refresh();
        bench.service.tick(bench.now);
        assert_eq!(bench.service.readiness(), Some(Readiness::Missing));
    }
}
