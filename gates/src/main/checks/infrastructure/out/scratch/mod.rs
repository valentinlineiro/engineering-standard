//! A folder outside the repository for one purpose, of one run at a time.

use crate::checks::domain::shared::{ReadError, unreadable};
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

pub(super) struct Scratch {
    folder: PathBuf,
    /// Locked while the folder lives: two runs on one repository take turns.
    _lock: File,
}

pub(super) struct Named<'held> {
    pub purpose: &'held str,
    pub root: &'held Path,
}

impl Scratch {
    /// The same folder for the same purpose and repository, empty, so that what
    /// is built in it once is not built again.
    pub fn of(named: Named<'_>) -> Result<Self, ReadError> {
        let Named { purpose, root } = named;
        let mut hasher = DefaultHasher::new();
        root.hash(&mut hasher);
        let name = format!("gate-{purpose}-{:x}", hasher.finish());
        let folder = std::env::temp_dir().join(name);
        let lock = File::create(folder.with_extension("lock"))?;
        lock.lock()?;
        let scratch = Self {
            folder,
            _lock: lock,
        };
        if scratch.folder.exists() {
            scratch.removed()?;
        }
        fs::create_dir_all(&scratch.folder)?;
        Ok(scratch)
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    pub fn removed(&self) -> Result<(), ReadError> {
        fs::remove_dir_all(&self.folder).map_err(|error| unreadable(error.to_string()))
    }
}
