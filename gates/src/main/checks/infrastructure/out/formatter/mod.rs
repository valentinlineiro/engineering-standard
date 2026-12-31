//! The formatter of Rust, with the configuration staged at the root.

use super::process::Feeding;
use super::process::fed;
use crate::checks::application::formatter::Formatter;
use crate::checks::domain::product::Unit;
use crate::checks::domain::shared::{ReadError, unreadable};
use std::convert::identity;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::ScopedJoinHandle;
use std::thread::{available_parallelism, scope};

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

    fn staged(&self) -> Result<Vec<u8>, ReadError> {
        for name in CONFIGS {
            let mut git = Command::new("git");
            git.arg("-C")
                .arg(&self.root)
                .args(["cat-file", "blob", name]);
            let output = git.output()?;
            if output.status.success() {
                return Ok(output.stdout);
            }
        }
        Ok(Vec::new())
    }

    /// The staged configuration of the root, or none, in a file of this run.
    fn config(&self) -> Result<PathBuf, ReadError> {
        let staged = self.staged()?;
        let run = format!("{}-{:?}", std::process::id(), std::thread::current().id());
        let file = std::env::temp_dir().join(format!("gate-rustfmt-{run}.toml"));
        std::fs::write(&file, staged)?;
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

type Worker<'scope> = ScopedJoinHandle<'scope, Result<Vec<String>, ReadError>>;

/// The units one thread formats.
struct Share<'held> {
    units: &'held [&'held Unit],
    config: &'held Path,
}

impl Rustfmt {
    fn unformatted_of(&self, share: Share<'_>) -> Result<Vec<String>, ReadError> {
        let Share { units, config } = share;
        let mut found = Vec::new();
        for unit in units {
            if self.changes(Formatted { unit, config })? {
                found.push(unit.path.clone());
            }
        }
        Ok(found)
    }

    /// One process for each unit, as many at once as the machine runs.
    fn formatted(&self, asked: Share<'_>) -> Result<Vec<String>, ReadError> {
        let Share { units, config } = asked;
        let threads = available_parallelism()?.get();
        let size = units.len().div_ceil(threads).max(1);
        scope(|scope| {
            let shares = units.chunks(size).map(|units| Share { units, config });
            let workers: Vec<_> = shares
                .map(|share| scope.spawn(|| self.unformatted_of(share)))
                .collect();
            let joined = workers.into_iter().map(joined);
            let found: Result<Vec<_>, _> = joined.collect();
            found.map(|found| found.concat())
        })
    }
}

fn joined(worker: Worker<'_>) -> Result<Vec<String>, ReadError> {
    worker
        .join()
        .map_err(|_| unreadable("a formatter thread stopped"))
        .and_then(identity)
}

impl Formatter for Rustfmt {
    fn unformatted(&self, units: &[Unit]) -> Result<Vec<String>, ReadError> {
        let config = self.config()?;
        let whole = units.iter().filter(|unit| !unit.facts.form.shape.broken);
        let found = self.formatted(Share {
            units: &whole.collect::<Vec<_>>(),
            config: &config,
        });
        std::fs::remove_file(config)?;
        found
    }
}
