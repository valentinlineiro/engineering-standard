use super::process::fed;
use crate::checks::application::formatter::Formatter;
use crate::checks::domain::product::Unit;
use crate::checks::domain::shared::ReadError;
use std::path::PathBuf;
use std::process::Command;

/// Gives each unit to `rustfmt` on its input, so the working copy is not read.
pub struct Rustfmt {
    root: PathBuf,
}

impl Rustfmt {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn changes(&self, unit: &Unit) -> Result<bool, ReadError> {
        let mut rustfmt = Command::new("rustfmt");
        rustfmt.current_dir(self.root.join(&unit.root));
        rustfmt.args(["--edition", &unit.edition, "--emit", "stdout", "--quiet"]);
        let output = fed((rustfmt, unit.text.clone())).map_err(|error| ReadError {
            message: format!("{}: {}", unit.path, error.message),
        })?;
        Ok(output != unit.text.as_bytes())
    }
}

impl Formatter for Rustfmt {
    fn unformatted(&self, units: &[Unit]) -> Result<Vec<String>, ReadError> {
        let mut found = Vec::new();
        for unit in units {
            if self.changes(unit)? {
                found.push(unit.path.clone());
            }
        }
        Ok(found)
    }
}
