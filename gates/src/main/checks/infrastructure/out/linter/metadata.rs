//! What Cargo says of a product: where it builds and where its paths start.

use crate::checks::domain::shared::{ReadError, unreadable};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

const ASKED: [&str; 4] = ["metadata", "--no-deps", "--format-version", "1"];

pub(super) struct Metadata {
    said: Value,
}

impl Metadata {
    pub fn of(product: &Path) -> Result<Self, ReadError> {
        let mut cargo = Command::new("cargo");
        let output = cargo.current_dir(product).args(ASKED).output()?;
        if !output.status.success() {
            return Err(unreadable(String::from_utf8_lossy(&output.stderr)));
        }
        parsed(&output.stdout).map(|said| Self { said })
    }

    pub fn folder(&self, key: &str) -> Result<PathBuf, ReadError> {
        let found = self.said[key].as_str().map(PathBuf::from);
        found.ok_or_else(|| unreadable(format!("Cargo names no {key}")))
    }
}

fn parsed(said: &[u8]) -> Result<Value, ReadError> {
    serde_json::from_slice(said).map_err(|error| unreadable(error.to_string()))
}
