//! cargo-nextest, run on a clone of the committed tree with the configuration
//! written here.

pub mod junit;
mod nextest;
mod refused;
mod targets;

use crate::checks::application::runner::Runner;
use crate::checks::domain::change::Outcome;
use crate::checks::domain::shared::ReadError;
use crate::checks::infrastructure::out::scratch::{Named, Scratch};
use nextest::Run;
use std::path::PathBuf;

pub struct Nextest {
    root: PathBuf,
}

impl Nextest {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
}

impl Runner for Nextest {
    fn ran(&self, product: &str) -> Result<Vec<Outcome>, ReadError> {
        let purpose = "tests";
        let root = &self.root;
        let scratch = Scratch::of(Named { purpose, root })?;
        let found = nextest::outcomes(Run {
            scratch: &scratch,
            root,
            product,
        });
        scratch.removed()?;
        found
    }
}
