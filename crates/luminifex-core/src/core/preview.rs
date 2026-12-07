//! States to show in the interface preview (`--ui-preview --demo STATE`), so
//! every screen can be photographed the same way each time. Only the model
//! handed to the interface changes; no service is touched.

use luminifex_domain::broadcast::StreamState;
use luminifex_domain::take_trouble::TakeTroubles;
use luminifex_domain::view::{Model, RecState, RecView, StatusKind};

/// A state to show over the mock-up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Demo {
    /// The capture card gives no picture.
    NoSignal,
    /// A take is being recorded.
    Recording,
    /// A take is being recorded and the microphone is gone.
    MicFault,
    /// Full screen.
    Fullscreen,
    /// The layer editor is on (the same as `--edit-layers`).
    MoveLayers,
    /// The stream is live.
    Live,
}

impl Demo {
    /// Parses the name given on the command line.
    pub fn parse(text: &str) -> Result<Self, String> {
        Ok(match text.to_lowercase().as_str() {
            "no-signal" => Self::NoSignal,
            "recording" => Self::Recording,
            "mic-fault" => Self::MicFault,
            "fullscreen" => Self::Fullscreen,
            "move-layers" => Self::MoveLayers,
            "live" => Self::Live,
            other => {
                return Err(format!(
                    "unknown demo '{other}' (no-signal, recording, mic-fault, fullscreen, move-layers, live)"
                ))
            }
        })
    }
}

/// Sets in `model` what `demo` shows.
pub(crate) fn apply_demo(model: &mut Model, demo: Demo) {
    let recording = RecView {
        state: RecState::Recording,
        seconds: 573.0,
    };
    match demo {
        Demo::NoSignal => {
            model.status = StatusKind::Problem;
            model.resolution.clear();
        }
        Demo::Recording => model.rec = recording,
        Demo::MicFault => {
            model.rec = recording;
            model.take.troubles = TakeTroubles {
                mic: true,
                ..TakeTroubles::default()
            };
        }
        Demo::Fullscreen => model.fullscreen = true,
        Demo::MoveLayers => {}
        Demo::Live => {
            model.stream.state = StreamState::Live;
            model.nav.stream = StreamState::Live;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_demo_name_is_known() {
        for name in [
            "no-signal",
            "recording",
            "mic-fault",
            "fullscreen",
            "move-layers",
            "live",
        ] {
            assert!(Demo::parse(name).is_ok(), "{name}");
        }
        assert!(Demo::parse("other").is_err());
    }
}
