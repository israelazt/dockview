//! Where the app keeps its own files: `%APPDATA%\Fexarium\Luminifex`. The first time it is
//! asked for, whatever the app kept as Dockview in `%APPDATA%\Dockview` is copied into it
//! (the old folder is not touched, so going back to an old build still finds its settings).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The family folder and the app's folder inside it.
const FAMILY: &str = "Fexarium";
const APP: &str = "Luminifex";
/// What the app was called before, and the files of it that are not worth carrying over.
const OLD_APP: &str = "Dockview";
const OLD_LOG: &str = "dockview.log";

/// The data folder, with the old one copied into it the first time.
pub fn data_dir() -> Option<PathBuf> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| {
        let roaming = PathBuf::from(std::env::var_os("APPDATA")?);
        let dir = roaming.join(FAMILY).join(APP);
        migrate(&roaming.join(OLD_APP), &dir);
        Some(dir)
    })
    .clone()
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
                "the data of {OLD_APP} could not be copied to {}: {error}",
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
        if name.to_string_lossy().starts_with(OLD_LOG) {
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
        std::fs::write(old.join(OLD_LOG), "old log").unwrap();
        std::fs::write(old.join(format!("{OLD_LOG}.old")), "older log").unwrap();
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
        assert!(!new.join(OLD_LOG).exists() && !new.join(format!("{OLD_LOG}.old")).exists());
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
    fn with_nothing_old_nothing_is_created() {
        let root = scratch("none");
        let new = root.join(FAMILY).join(APP);
        assert!(!migrate(&root.join(OLD_APP), &new));
        assert!(!new.exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
