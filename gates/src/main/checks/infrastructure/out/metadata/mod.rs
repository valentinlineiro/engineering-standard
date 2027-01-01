//! What Cargo says of a product: where it builds, where its paths start and
//! which packages it holds.

use crate::checks::domain::shared::{ReadError, unreadable};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

const ASKED: [&str; 4] = ["metadata", "--no-deps", "--format-version", "1"];

pub(in crate::checks::infrastructure::out) struct Metadata {
    said: Value,
}

impl Metadata {
    pub(super) fn of(product: &Path) -> Result<Self, ReadError> {
        let mut cargo = Command::new("cargo");
        let output = cargo.current_dir(product).args(ASKED).output()?;
        if !output.status.success() {
            return Err(unreadable(String::from_utf8_lossy(&output.stderr)));
        }
        parsed(&output.stdout).map(|said| Self { said })
    }

    /// The package whose manifest this is, none for a workspace without one.
    pub(super) fn package(&self, manifest: &Path) -> Option<&Value> {
        let mut packages = self.said["packages"].as_array()?.iter();
        packages.find(|package| {
            let said = package["manifest_path"].as_str();
            said.is_some_and(|said| Path::new(said) == manifest)
        })
    }

    pub(super) fn folder(&self, key: &str) -> Result<PathBuf, ReadError> {
        let found = self.said[key].as_str().map(PathBuf::from);
        found.ok_or_else(|| unreadable(format!("Cargo names no {key}")))
    }
}

fn parsed(said: &[u8]) -> Result<Value, ReadError> {
    serde_json::from_slice(said).map_err(|error| unreadable(error.to_string()))
}
