//! The files that, below the root, would decide what a test run reports. At the
//! root they are control paths, and a change to them needs the owner.

use crate::checks::domain::shared::{ReadError, unreadable};
use std::path::Path;

const DECIDING: [&str; 4] = [
    ".cargo/config",
    ".cargo/config.toml",
    "rust-toolchain",
    "rust-toolchain.toml",
];

pub(super) struct Cloned<'held> {
    pub tree: &'held Path,
    pub product: &'held str,
}

pub(super) fn refused(cloned: Cloned<'_>) -> Result<(), ReadError> {
    let Cloned { tree, product } = cloned;
    let folders = Path::new(product).ancestors();
    let below = folders.filter(|folder| !folder.as_os_str().is_empty());
    let files = below.flat_map(|folder| DECIDING.map(|name| folder.join(name)));
    let mut held = files.filter(|file| tree.join(file).exists());
    held.next().map_or(Ok(()), |file| {
        Err(unreadable(format!(
            "{} can change what the tests report: move it to the root, where CTL-1 covers it",
            file.display()
        )))
    })
}
