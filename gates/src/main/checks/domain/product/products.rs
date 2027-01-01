//! The products of a repository and their manifests.

use super::{Facts, Stray, Unit, manifest};
use crate::checks::domain::contents::Tracked;
use crate::checks::domain::shared::{ReadError, is_fixture, unreadable};
use std::num::NonZero;
use std::sync::OnceLock;
use std::thread;

/// The folder of each product, ending in `/` unless it is the root. Every
/// manifest counts, whether or not its package can be read here.
pub fn folders(files: &[Tracked]) -> Vec<String> {
    let judged = files.iter().filter(|file| !is_fixture(&file.path));
    let roots = judged.filter(|file| manifest::is_root(file));
    roots
        .map(|file| manifest::folder(file).to_string())
        .collect()
}

pub struct Products {
    pub units: Vec<Unit>,
    pub strays: Vec<Stray>,
    /// The package each manifest names.
    pub packages: Vec<Package>,
    /// The lines of `dependencies`: `<layer> <crate>`.
    pub allowed: Vec<String>,
}

impl Products {
    /// Each unit with what its source says, read on every core.
    pub fn described(
        self,
        facts: impl Fn(&str) -> Result<Facts, ReadError> + Sync,
    ) -> Result<Products, ReadError> {
        let read = shared(Reading {
            units: &self.units,
            facts: &facts,
        })?;
        let units = self.units.into_iter().zip(read);
        Ok(Products {
            units: units.map(|(unit, facts)| Unit { facts, ..unit }).collect(),
            ..self
        })
    }
}

struct Reading<'held, Describe> {
    units: &'held [Unit],
    facts: &'held Describe,
}

/// The facts of each unit, in the order of the units.
fn shared<Describe>(asked: Reading<'_, Describe>) -> Result<Vec<Facts>, ReadError>
where
    Describe: Fn(&str) -> Result<Facts, ReadError> + Sync,
{
    let Reading { units, facts } = asked;
    let size = units.len().div_ceil(cores()?.get()).max(1);
    let slots: Vec<_> = units.iter().map(|unit| (unit, OnceLock::new())).collect();
    thread::scope(|scope| {
        slots.chunks(size).for_each(|part| {
            let each = part.iter();
            scope.spawn(move || {
                each.for_each(|(unit, slot)| {
                    slot.get_or_init(|| facts(&unit.source.text));
                })
            });
        });
    });
    let filled = slots.into_iter().map(|(_, slot)| slot);
    filled.filter_map(OnceLock::into_inner).collect()
}

fn cores() -> Result<NonZero<usize>, ReadError> {
    thread::available_parallelism().map_err(unreadable)
}

pub struct Package {
    /// The path of its manifest.
    pub path: String,
    pub name: String,
    /// The name its library is imported by.
    pub library: String,
    /// The crates it depends on, as code names them.
    pub dependencies: Vec<String>,
}
