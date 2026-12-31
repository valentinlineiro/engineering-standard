//! ERR-1: the errors of a product and their codes.
//!
//! A computed `code` is a fault of an error: of a type a function fails with,
//! or one declared in `errors.rs`. A value object may compute its own.

use super::bans::is_core;
use super::{Products, Unit};
use std::collections::BTreeSet;

const ERRORS: &str = "errors.rs";
/// Where the module stands in a path under `src/main/`.
const MODULE: usize = 2;

#[derive(Clone, Copy)]
pub(super) struct Errors<'held> {
    pub unit: &'held Unit,
    pub found: &'held Products,
}

impl<'held> Errors<'held> {
    /// What its errors lack: a code, or a literal one.
    pub fn faults(self) -> BTreeSet<String> {
        self.uncoded().chain(self.computed()).collect()
    }

    fn uncoded(self) -> impl Iterator<Item = String> {
        let types = self.unit.facts.types();
        let failing = types.raising.failing.iter();
        let uncoded = failing.filter(move |mark| self.lacks_code(&mark.text));
        uncoded.map(|mark| {
            let (line, name) = (mark.line, &mark.text);
            format!("line {line}: the error `{name}` has no stable `code`")
        })
    }

    fn computed(self) -> impl Iterator<Item = String> {
        let types = self.unit.facts.types();
        let coded = types.raising.coded.iter();
        let computed = coded.filter(move |coded| !coded.literal && self.is_error(&coded.name));
        computed.map(|coded| {
            let (line, name) = (coded.line, &coded.name);
            format!("line {line}: the `code` of `{name}` is not a literal")
        })
    }

    fn is_error(self, name: &str) -> bool {
        let file = self.unit.name().rsplit('/').next();
        let units = self.core();
        let mut failing = units.flat_map(|unit| &unit.facts.types().raising.failing);
        file == Some(ERRORS) || failing.any(|mark| mark.text == name)
    }

    /// Whether a declaration of the name, in its module when it declares one
    /// and anywhere in the product when not, has no code.
    fn lacks_code(self, name: &str) -> bool {
        let near = self.core().filter(|unit| module(unit) == module(self.unit));
        let near: Vec<&Unit> = near
            .filter(|unit| declares(Declared { unit, name }))
            .collect();
        let units = if near.is_empty() {
            self.core()
                .filter(|unit| declares(Declared { unit, name }))
                .collect()
        } else {
            near
        };
        units
            .into_iter()
            .any(|unit| !self.is_coded(Declared { unit, name }))
    }

    fn is_coded(self, found: Declared<'_>) -> bool {
        let Declared { unit, name } = found;
        let beside = self.core().filter(|other| module(other) == module(unit));
        let mut coded = beside.flat_map(|other| &other.facts.types().raising.coded);
        coded.any(|coded| coded.name == name)
    }

    fn core(self) -> impl Iterator<Item = &'held Unit> {
        let units = self.found.units.iter();
        units.filter(move |other| other.root == self.unit.root && is_core(other))
    }
}

struct Declared<'held> {
    unit: &'held Unit,
    name: &'held str,
}

fn declares(found: Declared<'_>) -> bool {
    let Declared { unit, name } = found;
    let mut parts = unit.facts.types().parts.iter();
    parts.any(|part| part.kind.declares() && part.name == name)
}

/// The folder of its module, under `src/main/`.
fn module(unit: &Unit) -> Option<&str> {
    unit.name().split('/').nth(MODULE)
}
