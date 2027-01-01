//! cargo-nextest, run on a clone of the committed tree with the configuration
//! written here.

mod command;
pub mod junit;
mod nextest;
mod refused;
mod restore;
mod targets;

use crate::checks::application::runner::{Runner, Unfixed};
use crate::checks::domain::change::{Outcome, Rerun};
use crate::checks::domain::product::LEVELS;
use crate::checks::domain::shared::ReadError;
use crate::checks::infrastructure::out::scratch::{Named, Scratch};
use nextest::{APART, Building, Run, UNFIXED};
use restore::Restoring;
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
            building: Building {
                apart: APART,
                levels: &LEVELS.map(str::to_string),
            },
        });
        scratch.removed()?;
        found
    }

    fn without(&self, unfixed: Unfixed<'_>) -> Result<Rerun, ReadError> {
        let purpose = "unfixed";
        let root = &self.root;
        let scratch = Scratch::of(Named { purpose, root })?;
        let run = Run {
            scratch: &scratch,
            root,
            product: unfixed.fix.product,
            building: Building {
                apart: UNFIXED,
                levels: unfixed.fix.levels,
            },
        };
        let found = restore::without(Restoring { run, unfixed });
        scratch.removed()?;
        found
    }
}
