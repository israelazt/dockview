//! Keeping the settings between runs: the port and its in-memory version.

use super::AppSettings;

/// Where settings are kept between runs. The real one writes a file
/// (`luminifex-platform`); tests use [`MemoryStore`].
pub trait SettingsStore {
    /// The saved settings, or the defaults when there are none. Never fails.
    fn load(&self) -> AppSettings;
    /// Saves the settings. A failure is not fatal (they reset on the next run)
    /// but the caller should tell the user.
    fn save(&self, settings: &AppSettings) -> Result<(), String>;
}

/// A store that keeps the settings in memory, for tests and previews.
#[derive(Debug, Default)]
pub struct MemoryStore {
    saved: std::sync::Mutex<Option<AppSettings>>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// How the settings were last saved, if they were.
    pub fn last_saved(&self) -> Option<AppSettings> {
        self.saved.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

impl SettingsStore for MemoryStore {
    fn load(&self) -> AppSettings {
        self.last_saved().unwrap_or_default()
    }

    fn save(&self, settings: &AppSettings) -> Result<(), String> {
        *self.saved.lock().unwrap_or_else(|e| e.into_inner()) = Some(settings.clone());
        Ok(())
    }
}
