use std::fs::{DirBuilder, remove_dir_all};
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::checks::domain::shared::{ReadError, unreadable};

const OWNER_ONLY: u32 = 0o700;

/// A temporary folder that only its owner reads, removed when dropped.
pub(super) struct Folder {
    pub(super) path: PathBuf,
}

impl Folder {
    pub(super) fn new() -> Result<Folder, ReadError> {
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        let moment = since.map_err(unreadable)?.as_nanos();
        let name = format!("gate-secrets-{}-{moment}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let mut builder = DirBuilder::new();
        builder.mode(OWNER_ONLY).create(&path).map_err(unreadable)?;
        Ok(Folder { path })
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.path);
    }
}
