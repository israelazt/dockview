//! The saved choices about the voice: which microphone a take keeps and how
//! Dictifex cleans it.

use serde::{Deserialize, Serialize};

use crate::voice_clean::{CleanOptions, MicChoice};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct VoiceSettings {
    pub mic: MicChoice,
    pub clean: CleanOptions,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::AppSettings;
    use crate::voice_clean::{LoudnessTarget, Strength, VoiceTone};

    #[test]
    fn old_settings_start_with_the_direct_microphone() {
        let old: AppSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(old.voice, VoiceSettings::default());
        assert_eq!(old.voice.mic, MicChoice::Direct);
        assert_eq!(old.voice.clean, CleanOptions::default());
    }

    #[test]
    fn the_voice_settings_survive_a_round_trip() {
        let settings = AppSettings {
            voice: VoiceSettings {
                mic: MicChoice::Dictifex,
                clean: CleanOptions {
                    noise: Strength::Strong,
                    echo: Strength::Soft,
                    voice: VoiceTone::Radio,
                    target: LoudnessTarget::Broadcast,
                },
            },
            ..AppSettings::default()
        };
        let text = serde_json::to_string(&settings).unwrap();
        let back: AppSettings = serde_json::from_str(&text).unwrap();
        assert_eq!(back.voice, settings.voice);
    }
}
