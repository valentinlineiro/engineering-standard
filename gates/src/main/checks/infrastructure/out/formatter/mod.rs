//! The formatter of Rust, with the configuration staged at the root.

use super::process::Feeding;
use super::process::fed;
use crate::checks::application::formatter::Formatter;
use crate::checks::domain::product::Unit;
use crate::checks::domain::shared::{ReadError, unreadable};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The only configuration of the formatter that counts: a control path.
const CONFIGS: [&str; 2] = [":rustfmt.toml", ":.rustfmt.toml"];

struct Asked<'held> {
    unit: &'held Unit,
    command: Command,
}

/// What the formatter prints for the unit, or why, naming it.
fn answered(asked: Asked<'_>) -> Result<Vec<u8>, ReadError> {
    fed(Feeding {
        command: asked.command,
        text: asked.unit.source.text.clone(),
    })
    .map_err(|error| unreadable(format!("{}: {}", asked.unit.path, error.message)))
}

/// A unit and the configuration its formatter gets.
struct Formatted<'held> {
    unit: &'held Unit,
    config: &'held Path,
}

pub struct Rustfmt {
    root: PathBuf,
}

impl Rustfmt {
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
        std::fs::write(&file, staged.unwrap_or_default())?;
        Ok(file)
    }

    fn changes(&self, asked: Formatted<'_>) -> Result<bool, ReadError> {
        let Formatted { unit, config } = asked;
        let failed = |cause: &str| unreadable(format!("{}: {cause}", unit.path));
        let edition = unit.source.edition.as_deref();
        let edition = edition.ok_or_else(|| failed("its edition is not written"))?;
        let mut rustfmt = Command::new("rustfmt");
        rustfmt.current_dir(&self.root);
        rustfmt.arg("--config-path").arg(config);
        rustfmt.args(["--edition", edition, "--emit", "stdout", "--quiet"]);
        let output = answered(Asked {
            unit,
            command: rustfmt,
        })?;
        Ok(output != unit.source.text.as_bytes())
    }
}

impl Formatter for Rustfmt {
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
