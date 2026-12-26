//! The adapter of Rust: its grammar and its formatter.

mod arguments;
mod attributes;
mod doctests;
mod fragments;
mod logic;
mod marks;
mod measures;
mod names;
mod parameters;
mod passing;
mod queries;
mod recognition;
mod scopes;
mod shapes;
mod signatures;
mod syntax;
mod tokens;
mod wiring;
mod written;

use super::process::Feeding;
use super::process::fed;
use crate::checks::application::language::Language;
use crate::checks::domain::product::{Facts, Unit};
use crate::checks::domain::shared::ReadError;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The only configuration of the formatter that counts: a control path.
const CONFIGS: [&str; 2] = [":rustfmt.toml", ":.rustfmt.toml"];

/// A unit and the configuration its formatter gets.
struct Formatted<'held> {
    unit: &'held Unit,
    config: &'held Path,
}

pub struct Rust {
    root: PathBuf,
}

impl Rust {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// The staged configuration of the root, or none, in a file of this run.
    fn config(&self) -> Result<PathBuf, ReadError> {
        let staged = CONFIGS.into_iter().find_map(|name| {
            let mut git = Command::new("git");
            git.arg("-C")
                .arg(&self.root)
                .args(["cat-file", "blob", name]);
            let output = git.output().ok()?;
            output.status.success().then_some(output.stdout)
        });
        let run = format!("{}-{:?}", std::process::id(), std::thread::current().id());
        let file = std::env::temp_dir().join(format!("gate-rustfmt-{run}.toml"));
        let written = std::fs::write(&file, staged.unwrap_or_default());
        written.map_err(|error| ReadError {
            message: error.to_string(),
        })?;
        Ok(file)
    }

    fn changes(&self, asked: Formatted<'_>) -> Result<bool, ReadError> {
        let Formatted { unit, config } = asked;
        let failed = |cause: &str| ReadError {
            message: format!("{}: {cause}", unit.path),
        };
        let edition = unit.source.edition.as_deref();
        let edition = edition.ok_or_else(|| failed("its edition is not written"))?;
        let mut rustfmt = Command::new("rustfmt");
        rustfmt.current_dir(&self.root);
        rustfmt.arg("--config-path").arg(config);
        rustfmt.args(["--edition", edition, "--emit", "stdout", "--quiet"]);
        let output = fed(Feeding {
            command: rustfmt,
            text: unit.source.text.clone(),
        });
        let output = output.map_err(|error| failed(&error.message))?;
        Ok(output != unit.source.text.as_bytes())
    }
}

impl Language for Rust {
    fn facts(&self, text: &str) -> Result<Facts, ReadError> {
        syntax::facts(text)
    }

    fn unformatted(&self, units: &[Unit]) -> Result<Vec<String>, ReadError> {
        let config = self.config()?;
        let mut found = Vec::new();
        for unit in units.iter().filter(|unit| !unit.facts.form.shape.broken) {
            if self.changes(Formatted {
                unit,
                config: &config,
            })? {
                found.push(unit.path.clone());
            }
        }
        let _ = std::fs::remove_file(config);
        Ok(found)
    }
}
