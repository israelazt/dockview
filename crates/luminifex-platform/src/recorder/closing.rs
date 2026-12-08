//! Stopping the recorder without holding up whoever drops it.

use super::*;

impl Drop for ReplayRecorder {
    fn drop(&mut self) {
        // No more frames for the threads. This is done here and not by them:
        // a buffer started right after reads the same sources.
        self.feed.lock().unwrap_or_else(|e| e.into_inner()).detach();
        let camera = self
            .camera
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
            .and_then(CameraWorker::retire);
        // In this order, so a take is closed before the camera stops.
        let threads = (self.worker.take(), camera);
        let idle = self.recording().state == RecordingState::Idle;
        if !idle {
            // A file is being written, perhaps as the program closes: wait.
            drop(threads);
            return;
        }
        // With nothing to save, the wait (up to a poll of each thread and the
        // closing of the encoders) happens aside. If no thread can be started,
        // the closure is dropped here, which waits as before.
        let _ = thread::Builder::new()
            .name("replay-closing".into())
            .spawn(move || drop(threads));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropping_a_buffer_that_records_nothing_does_not_wait_for_it() {
        let slot = Arc::new(FrameSlot::new());
        let recorder = ReplayRecorder::start(
            slot,
            ReplaySettings {
                keep_seconds: 5.0,
                bitrate_mbps: 8,
                fps: 60,
            },
        );
        // Long enough for the thread to be waiting for its next picture.
        thread::sleep(Duration::from_millis(500));
        let started = Instant::now();
        drop(recorder);
        let took = started.elapsed();
        assert!(took < Duration::from_millis(20), "{took:?}");
    }
}
