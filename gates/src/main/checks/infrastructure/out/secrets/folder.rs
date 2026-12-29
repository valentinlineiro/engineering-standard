use std::fs::{DirBuilder, remove_dir_all};
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, SystemTimeError, UNIX_EPOCH};

use crate::checks::domain::shared::{ReadError, unreadable};

const OWNER_ONLY: u32 = 0o700;

/// A temporary folder that only its owner reads, removed when dropped.
pub(super) struct Folder {
    pub(super) path: PathBuf,
}

impl Folder {
    pub(super) fn new() -> Result<Folder, ReadError> {
        let moment = moment()?;
        let name = format!("gate-secrets-{}-{moment}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let mut builder = DirBuilder::new();
        builder.mode(OWNER_ONLY).create(&path)?;
        Ok(Folder { path })
    }
}

/// Nanoseconds since the epoch, to tell the folders of this process apart.
fn moment() -> Result<u128, ReadError> {
    elapsed(SystemTime::now().duration_since(UNIX_EPOCH)).map(|since| since.as_nanos())
}

fn elapsed(since: Result<Duration, SystemTimeError>) -> Result<Duration, ReadError> {
    since.map_err(unreadable)
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.path);
    }
}
