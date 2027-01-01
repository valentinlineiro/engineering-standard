//! The staged files, outside the repository, and the configuration of Clippy.

use crate::checks::domain::shared::{ReadError, unreadable};
use crate::checks::infrastructure::out::persistence::git::Git;
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

/// The methods of `Result` that drop the error.
const METHODS: &str = include_str!("../../../../../../../adapters/rust/discarding-methods");

pub(super) struct Copy {
    folder: PathBuf,
    /// Locked while the copy lives: two runs on one repository take turns.
    _lock: File,
}

impl Copy {
    /// The same folder for the same repository, so that Cargo builds it once.
    pub fn of(root: &Path) -> Result<Self, ReadError> {
        let mut hasher = DefaultHasher::new();
        root.hash(&mut hasher);
        let name = format!("gate-clippy-{:x}", hasher.finish());
        let folder = std::env::temp_dir().join(name);
        let lock = File::create(folder.with_extension("lock"))?;
        lock.lock()?;
        let copy = Self {
            folder,
            _lock: lock,
        };
        if copy.folder.exists() {
            copy.removed()?;
        }
        fs::create_dir_all(copy.config())?;
        fs::write(copy.config().join("clippy.toml"), configured())?;
        let prefix = format!("--prefix={}/", copy.tree().display());
        Git(root).output(&["checkout-index", "--all", &prefix])?;
        Ok(copy)
    }

    pub fn tree(&self) -> PathBuf {
        self.folder.join("tree")
    }

    pub fn config(&self) -> PathBuf {
        self.folder.join("config")
    }

    pub fn removed(&self) -> Result<(), ReadError> {
        fs::remove_dir_all(&self.folder).map_err(|error| unreadable(error.to_string()))
    }
}

fn configured() -> String {
    let lines = METHODS.lines().filter(|line| !line.starts_with('#'));
    let methods: String = lines.map(|line| format!("\"{line}\",")).collect();
    format!("disallowed-methods = [{methods}]\n")
}
