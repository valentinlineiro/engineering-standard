//! The products of a repository and their manifests.

use super::{Facts, Stray, Unit};
use crate::checks::domain::shared::ReadError;

pub struct Products {
    pub units: Vec<Unit>,
    pub strays: Vec<Stray>,
    /// The package each manifest names.
    pub packages: Vec<Package>,
    /// The lines of `dependencies`: `<layer> <crate>`.
    pub allowed: Vec<String>,
}

impl Products {
    /// Each unit with what its source says.
    pub fn described(
        self,
        facts: impl Fn(&str) -> Result<Facts, ReadError>,
    ) -> Result<Products, ReadError> {
        let units = self.units.into_iter().map(|unit| {
            let facts = facts(&unit.source.text)?;
            Ok(Unit { facts, ..unit })
        });
        Ok(Products {
            units: units.collect::<Result<_, ReadError>>()?,
            ..self
        })
    }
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
