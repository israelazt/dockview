//! UI strings in American English and Latin American Spanish.

/// Languages the interface is available in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    Es,
}

pub use crate::settings::LangMode;

/// Resolving the stored preference against the detected system language.
pub trait LangModeExt {
    fn resolve(self, system: Lang) -> Lang;
}

impl LangModeExt for LangMode {
    /// Resolves the preference given the detected system language.
    fn resolve(self, system: Lang) -> Lang {
        match self {
            Self::Auto => system,
            Self::En => Lang::En,
            Self::Es => Lang::Es,
        }
    }
}

impl Lang {
    /// Maps a Windows LANGID to a supported language. Any Spanish variant
    /// maps to Spanish; everything else falls back to English.
    pub fn from_langid(langid: u16) -> Self {
        const LANG_SPANISH: u16 = 0x0A;
        if langid & 0x03FF == LANG_SPANISH {
            Self::Es
        } else {
            Self::En
        }
    }
}

/// Declares every translatable string once, with both texts, and builds from
/// that the [`Key`] enum, [`ALL_KEYS`] and the two lookups. A key cannot exist
/// without both translations, and the list cannot fall out of step with the
/// enum, because there is nothing to keep in step.
macro_rules! strings {
    ($($key:ident => $en:literal, $es:literal;)*) => {
        /// Every translatable string.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Key {
            $($key),*
        }

        /// All keys, for completeness tests.
        pub const ALL_KEYS: [Key; [$(Key::$key),*].len()] = [$(Key::$key),*];

        fn en(key: Key) -> &'static str {
            match key {
                $(Key::$key => $en),*
            }
        }

        fn es(key: Key) -> &'static str {
            match key {
                $(Key::$key => $es),*
            }
        }
    };
}

// The table of texts is a file of its own: it only grows.
include!("strings.rs");

/// A length of time as people say it: `45 s`, `2 min`, `1 min 30 s`.
pub fn duration_label(seconds: u32) -> String {
    match (seconds / 60, seconds % 60) {
        (0, s) => format!("{s} s"),
        (m, 0) => format!("{m} min"),
        (m, s) => format!("{m} min {s} s"),
    }
}

/// A memory size for people: `640 MB`, `1.5 GB`.
pub fn size_label(bytes: u64) -> String {
    let mb = bytes as f64 / 1e6;
    if mb < 1000.0 {
        format!("{:.0} MB", (mb / 10.0).round() * 10.0)
    } else {
        format!("{:.1} GB", mb / 1000.0)
    }
}

/// Looks up `key` in `lang`.
pub fn tr(lang: Lang, key: Key) -> &'static str {
    match lang {
        Lang::En => en(key),
        Lang::Es => es(key),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_has_a_non_empty_string_in_both_languages() {
        for key in ALL_KEYS {
            for lang in [Lang::En, Lang::Es] {
                assert!(!tr(lang, key).is_empty(), "{key:?} in {lang:?}");
            }
        }
    }

    #[test]
    fn all_keys_list_has_no_duplicates() {
        for (i, a) in ALL_KEYS.iter().enumerate() {
            assert!(!ALL_KEYS[i + 1..].contains(a), "{a:?} listed twice");
        }
    }

    #[test]
    fn spanish_and_english_actually_differ_where_expected() {
        assert_eq!(tr(Lang::En, Key::Settings), "Settings");
        assert_eq!(tr(Lang::Es, Key::Settings), "Ajustes");
    }

    #[test]
    fn durations_read_naturally() {
        assert_eq!(duration_label(5), "5 s");
        assert_eq!(duration_label(45), "45 s");
        assert_eq!(duration_label(60), "1 min");
        assert_eq!(duration_label(90), "1 min 30 s");
        assert_eq!(duration_label(600), "10 min");
        assert_eq!(duration_label(0), "0 s");
    }

    #[test]
    fn the_replay_hint_keeps_its_placeholder_in_both_languages() {
        for lang in [Lang::En, Lang::Es] {
            assert!(tr(lang, Key::ReplayHint).contains("{hotkey}"), "{lang:?}");
            assert!(tr(lang, Key::ReplayMemory).contains("{size}"), "{lang:?}");
            assert!(tr(lang, Key::QualityHint).contains("{size}"), "{lang:?}");
            assert!(
                tr(lang, Key::ReplayMemoryLimit).contains("{size}"),
                "{lang:?}"
            );
        }
    }

    #[test]
    fn any_spanish_langid_maps_to_spanish() {
        assert_eq!(Lang::from_langid(0x0C0A), Lang::Es); // es-ES (modern)
        assert_eq!(Lang::from_langid(0x080A), Lang::Es); // es-MX
        assert_eq!(Lang::from_langid(0x540A), Lang::Es); // es-US
        assert_eq!(Lang::from_langid(0x0409), Lang::En); // en-US
        assert_eq!(Lang::from_langid(0x0416), Lang::En); // pt-BR falls back
    }

    #[test]
    fn auto_follows_the_system_and_manual_overrides_it() {
        assert_eq!(LangMode::Auto.resolve(Lang::Es), Lang::Es);
        assert_eq!(LangMode::Auto.resolve(Lang::En), Lang::En);
        assert_eq!(LangMode::En.resolve(Lang::Es), Lang::En);
        assert_eq!(LangMode::Es.resolve(Lang::En), Lang::Es);
    }

    #[test]
    fn every_key_is_listed_once_and_in_order() {
        // `ALL_KEYS` is built from the same declaration as the enum, so the
        // first key is the first one declared and the count matches.
        assert_eq!(ALL_KEYS[0], Key::Live);
        assert_eq!(ALL_KEYS.last(), Some(&Key::ToastSaving));
        assert!(ALL_KEYS.len() > 100);
    }
}
