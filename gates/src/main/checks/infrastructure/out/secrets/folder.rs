use std::fs::{DirBuilder, remove_dir_all};
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, SystemTimeError, UNIX_EPOCH};

use crate::checks::domain::shared::{ReadError, unreadable};

const OWNER_ONLY: u32 = 0o700;

/// A temporary folder that only its owner reads.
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

    pub(super) fn removed(self) -> Result<(), ReadError> {
        remove_dir_all(&self.path).map_err(|fault| {
            let folder = self.path.display();
            unreadable(format!("secret copies left in {folder}: {fault}"))
        })
    }
}

/// Nanoseconds since the epoch, to tell the folders of this process apart.
fn moment() -> Result<u128, ReadError> {
    elapsed(SystemTime::now().duration_since(UNIX_EPOCH)).map(|since| since.as_nanos())
}

fn elapsed(since: Result<Duration, SystemTimeError>) -> Result<Duration, ReadError> {
    since.map_err(unreadable)
}
