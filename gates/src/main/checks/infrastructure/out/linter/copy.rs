//! The staged files, outside the repository, and the configuration of Clippy.

use crate::checks::domain::shared::ReadError;
use crate::checks::infrastructure::out::persistence::git::Git;
use crate::checks::infrastructure::out::scratch::{Named, Scratch};
use std::fs;
use std::path::{Path, PathBuf};

/// The methods of `Result` that drop the error.
const METHODS: &str = include_str!("../../../../../../../adapters/rust/discarding-methods");

pub(super) struct Copy {
    scratch: Scratch,
}

impl Copy {
    pub fn of(root: &Path) -> Result<Self, ReadError> {
        let purpose = "clippy";
        let scratch = Scratch::of(Named { purpose, root })?;
        let copy = Self { scratch };
        fs::create_dir_all(copy.config())?;
        fs::write(copy.config().join("clippy.toml"), configured())?;
        let prefix = format!("--prefix={}/", copy.tree().display());
        Git(root).output(&["checkout-index", "--all", &prefix])?;
        Ok(copy)
    }

    pub fn tree(&self) -> PathBuf {
        self.scratch.folder().join("tree")
    }

    pub fn config(&self) -> PathBuf {
        self.scratch.folder().join("config")
    }

    pub fn removed(&self) -> Result<(), ReadError> {
        self.scratch.removed()
    }
}

fn configured() -> String {
    let lines = METHODS.lines().filter(|line| !line.starts_with('#'));
    let methods: String = lines.map(|line| format!("\"{line}\",")).collect();
    format!("disallowed-methods = [{methods}]\n")
}
