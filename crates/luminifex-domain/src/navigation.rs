//! The navigation row under the title bar: the four tabs and the status on its
//! right. Plain data and the words for it; what draws it is `luminifex-ui`.

use crate::broadcast::StreamState;
use crate::i18n::Key;

/// The four modes of the app, which are also the tabs, left to right: only
/// one is on at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppMode {
    /// The picture, with the controls over it (the Studio panel closed).
    #[default]
    Viewer,
    /// Playing while recording the pieces to edit later (see `CREATOR_PLAN`).
    Creator,
    Studio,
    Settings,
}

impl AppMode {
    pub const ALL: [AppMode; 4] = [Self::Viewer, Self::Creator, Self::Studio, Self::Settings];

    /// The words on the tab.
    pub fn title(self) -> Key {
        match self {
            Self::Viewer => Key::NavViewer,
            Self::Creator => Key::NavCreator,
            Self::Studio => Key::NavStudio,
            Self::Settings => Key::NavSettings,
        }
    }

    /// Whether the mode shows the Studio panel: only the Studio does.
    pub fn shows_panel(self) -> bool {
        self == Self::Studio
    }

    /// Whether it is a mode to play in: the viewer or the Creator. They share
    /// the controls, the readouts, the list of sources and full screen.
    pub fn is_player(self) -> bool {
        matches!(self, Self::Viewer | Self::Creator)
    }
}

/// What the video encoder is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EncoderState {
    /// Not known yet (it is being asked): nothing is shown.
    #[default]
    Unknown,
    /// There is no hardware encoder on this PC.
    Unavailable,
    /// There is one and nothing is using it.
    Ready,
    /// The replay, a recording or the stream is encoding.
    Active,
}

/// What the machine says about its hardware video encoder.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum EncoderInfo {
    /// Still being looked for.
    #[default]
    Checking,
    /// There is none.
    Missing,
    /// There is one, under this name (as Windows lists it).
    Found(String),
}

/// What the status on the right of the row shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NavView {
    pub encoder: EncoderState,
    /// The short name of the encoder (see [`encoder_badge`]); empty when unknown.
    pub encoder_name: String,
    /// Pictures the viewer lost per second, over the last second measured.
    pub drops_per_sec: f32,
    pub stream: StreamState,
}

/// Below this many lost pictures per second the figure reads as zero.
const DROPS_SHOWN_FROM: f32 = 0.05;

impl NavView {
    /// Pictures are being lost right now.
    pub fn is_dropping(&self) -> bool {
        self.drops_per_sec >= DROPS_SHOWN_FROM
    }

    /// The rate as written in the interface: `0`, `0.5` or `0,5`, `12`.
    pub fn drops_text(&self, lang: crate::i18n::Lang) -> String {
        let r = self.drops_per_sec;
        let text = if r < DROPS_SHOWN_FROM {
            "0".to_string()
        } else if r < 10.0 {
            format!("{r:.1}")
        } else {
            format!("{r:.0}")
        };
        match lang {
            crate::i18n::Lang::Es => text.replace('.', ","),
            _ => text,
        }
    }
}

/// The short name of a hardware encoder, from the name Windows gives it, in
/// the way people say it: `NVENC`, `QSV`, `AMF`. Anything else is `H.264`.
pub fn encoder_badge(friendly_name: &str) -> &'static str {
    let name = friendly_name.to_ascii_lowercase();
    if name.contains("nvidia") || name.contains("nvenc") {
        "NVENC"
    } else if name.contains("intel") || name.contains("quick sync") || name.contains("qsv") {
        "QSV"
    } else if name.contains("amd") || name.contains("advanced micro") || name.contains("amf") {
        "AMF"
    } else {
        "H.264"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tabs_are_in_order_and_only_the_viewer_has_no_panel() {
        assert_eq!(AppMode::ALL[0], AppMode::Viewer);
        assert!(!AppMode::Viewer.shows_panel());
        assert!(!AppMode::Creator.shows_panel());
        assert!(AppMode::Studio.shows_panel());
        assert!(!AppMode::Settings.shows_panel(), "it has a view of its own");
        assert_eq!(AppMode::default(), AppMode::Viewer);
    }

    #[test]
    fn the_viewer_and_the_creator_are_the_modes_to_play_in() {
        assert_eq!(
            AppMode::ALL,
            [
                AppMode::Viewer,
                AppMode::Creator,
                AppMode::Studio,
                AppMode::Settings
            ]
        );
        let players: Vec<AppMode> = AppMode::ALL.into_iter().filter(|m| m.is_player()).collect();
        assert_eq!(players, [AppMode::Viewer, AppMode::Creator]);
    }

    #[test]
    fn encoders_get_the_name_people_use() {
        assert_eq!(encoder_badge("NVIDIA H.264 Encoder MFT"), "NVENC");
        assert_eq!(
            encoder_badge("Intel® Quick Sync Video H.264 Encoder MFT"),
            "QSV"
        );
        assert_eq!(encoder_badge("AMDh264Encoder"), "AMF");
        assert_eq!(encoder_badge("AMD Radeon H264 Encoder"), "AMF");
        assert_eq!(encoder_badge("Some Other Encoder"), "H.264");
        assert_eq!(encoder_badge(""), "H.264");
    }
}

#[cfg(test)]
mod drops_tests {
    use super::*;
    use crate::i18n::Lang;

    fn nav(rate: f32) -> NavView {
        NavView {
            drops_per_sec: rate,
            ..NavView::default()
        }
    }

    #[test]
    fn the_rate_is_written_the_way_the_language_does() {
        assert_eq!(nav(0.0).drops_text(Lang::En), "0");
        assert_eq!(nav(0.04).drops_text(Lang::En), "0", "too small to show");
        assert_eq!(nav(0.5).drops_text(Lang::En), "0.5");
        assert_eq!(nav(0.5).drops_text(Lang::Es), "0,5");
        assert_eq!(nav(12.4).drops_text(Lang::En), "12");
    }

    #[test]
    fn only_a_rate_that_shows_counts_as_dropping() {
        assert!(!nav(0.0).is_dropping() && !nav(0.04).is_dropping());
        assert!(nav(0.05).is_dropping() && nav(30.0).is_dropping());
    }
}
