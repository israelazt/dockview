//! Where the app keeps its own files: `%LOCALAPPDATA%\Fexarium\Luminifex`, as the
//! Fexarium install contract asks. The first time it is asked for, whatever the app kept
//! before under `%APPDATA%` (as Luminifex, or else as Dockview) is copied into it. The old
//! folder is not touched, so going back to an old build still finds its settings.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The family folder and the app's folder inside it.
const FAMILY: &str = "Fexarium";
const APP: &str = "Luminifex";
/// What the app was called before.
const OLD_APP: &str = "Dockview";
/// The logs, which are not worth carrying over.
const OLD_LOGS: [&str; 2] = ["dockview.log", "luminifex.log"];

/// The data folder, with the old one copied into it the first time.
pub fn data_dir() -> Option<PathBuf> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| {
        let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
        let dir = local.join(FAMILY).join(APP);
        if let Some(roaming) = std::env::var_os("APPDATA") {
            bring_over(Path::new(&roaming), &dir);
        }
        Some(dir)
    })
    .clone()
}

/// Brings into `dir` the newest data there is under `roaming`.
fn bring_over(roaming: &Path, dir: &Path) {
    if !migrate(&roaming.join(FAMILY).join(APP), dir) {
        migrate(&roaming.join(OLD_APP), dir);
    }
}

/// Copies `old` into `new` when `new` does not exist yet. A folder that is already there is
/// never overwritten, and a failure leaves the app to start with defaults, as on a first run.
pub fn migrate(old: &Path, new: &Path) -> bool {
    if new.exists() || !old.is_dir() {
        return false;
    }
    match copy_folder(old, new) {
        Ok(()) => true,
        Err(error) => {
            // The half copy would look like a finished one next time.
            let _ = std::fs::remove_dir_all(new);
            luminifex_domain::log_warn!(
                "the data in {} could not be copied to {}: {error}",
                old.display(),
                new.display()
            );
            false
        }
    }
}

fn copy_folder(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        let text = name.to_string_lossy();
        if OLD_LOGS.iter().any(|log| text.starts_with(log)) {
            continue;
        }
        let target = to.join(&name);
        if entry.file_type()?.is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("luminifex-data-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn old_folder(root: &Path) -> PathBuf {
        let old = root.join(OLD_APP);
        std::fs::create_dir_all(old.join("secrets")).unwrap();
        std::fs::write(old.join("settings.json"), "{\"lang\":\"es\"}").unwrap();
        std::fs::write(old.join("secrets").join("twitch"), [1u8, 2, 3]).unwrap();
        std::fs::write(old.join(OLD_LOGS[0]), "old log").unwrap();
        std::fs::write(old.join(format!("{}.old", OLD_LOGS[0])), "older log").unwrap();
        old
    }

    #[test]
    fn the_settings_and_the_secrets_come_along_and_the_old_log_does_not() {
        let root = scratch("copy");
        let old = old_folder(&root);
        let new = root.join(FAMILY).join(APP);
        assert!(migrate(&old, &new));
        assert_eq!(
            std::fs::read_to_string(new.join("settings.json")).unwrap(),
            "{\"lang\":\"es\"}"
        );
        assert_eq!(
            std::fs::read(new.join("secrets").join("twitch")).unwrap(),
            [1, 2, 3]
        );
        assert!(!new.join(OLD_LOGS[0]).exists());
        assert!(!new.join(format!("{}.old", OLD_LOGS[0])).exists());
        assert!(
            old.join("settings.json").exists(),
            "the old folder stays as it was"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_folder_that_already_exists_is_never_overwritten() {
        let root = scratch("keep");
        let old = old_folder(&root);
        let new = root.join(FAMILY).join(APP);
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(new.join("settings.json"), "mine").unwrap();
        assert!(!migrate(&old, &new));
        assert_eq!(
            std::fs::read_to_string(new.join("settings.json")).unwrap(),
            "mine"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_roaming_data_of_luminifex_wins_over_the_one_of_dockview() {
        let root = scratch("newest");
        old_folder(&root);
        let roaming = root.join(FAMILY).join(APP);
        std::fs::create_dir_all(&roaming).unwrap();
        std::fs::write(roaming.join("settings.json"), "newest").unwrap();
        std::fs::write(roaming.join(OLD_LOGS[1]), "log").unwrap();
        let new = root.join("local");
        bring_over(&root, &new);
        let settings = std::fs::read_to_string(new.join("settings.json")).unwrap();
        assert_eq!(settings, "newest");
        assert!(!new.join(OLD_LOGS[1]).exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn with_nothing_old_nothing_is_created() {
        let root = scratch("none");
        let new = root.join(FAMILY).join(APP);
        assert!(!migrate(&root.join(OLD_APP), &new));
        assert!(!new.exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
