//! CMP-1: the types of `infrastructure/` that implement a contract of an
//! `application/`, and the units that build them.

use super::crates::Crates;
use super::modules::part;
use super::{Products, Unit};
use std::collections::BTreeSet;

const PRODUCTION: &str = "src/main/";
const APPLICATION: &str = "application";
const INFRASTRUCTURE: &str = "infrastructure";

#[derive(Clone, Copy)]
pub(super) struct Adapters<'held> {
    pub found: &'held Products,
}

impl<'held> Adapters<'held> {
    /// The adapters the unit builds.
    pub(super) fn built_by(self, unit: &'held Unit) -> BTreeSet<&'held str> {
        let adapters = self.named();
        let builds = &unit.facts.types().builds;
        let built = builds.built.iter().map(|mark| mark.text.as_str());
        let built = built.filter(|name| adapters.contains(name));
        let judged = Written {
            unit,
            found: self.found,
        };
        built.filter(|name| !judged.is_of_another(name)).collect()
    }

    fn production(self) -> impl Iterator<Item = &'held Unit> {
        let units = self.found.units.iter();
        units.filter(|unit| unit.name().starts_with(PRODUCTION))
    }

    fn contracts(self) -> BTreeSet<&'held str> {
        let core = self
            .production()
            .filter(|unit| part(unit) == Some(APPLICATION));
        let interfaces = core.flat_map(|unit| &unit.facts.types().interfaces);
        interfaces.map(|found| found.name.as_str()).collect()
    }

    /// The types declared in `infrastructure/`.
    fn declared(self) -> BTreeSet<&'held str> {
        let outer = self
            .production()
            .filter(|unit| part(unit) == Some(INFRASTRUCTURE));
        let parts = outer.flat_map(|unit| &unit.facts.types().parts);
        let types = parts.filter(|found| found.kind.declares());
        types.map(|found| found.name.as_str()).collect()
    }

    fn named(self) -> BTreeSet<&'held str> {
        let contracts = self.contracts();
        let declared = self.declared();
        let implemented = self.production().flat_map(|unit| {
            let judged = Written {
                unit,
                found: self.found,
            };
            let implementations = unit.facts.wiring().implementations.iter();
            implementations.filter(move |found| !judged.is_of_another(&found.contract))
        });
        let adapters = implemented.filter(|found| {
            contracts.contains(found.contract.as_str()) && declared.contains(found.adapter.as_str())
        });
        adapters.map(|found| found.adapter.as_str()).collect()
    }
}

#[derive(Clone, Copy)]
struct Written<'held> {
    unit: &'held Unit,
    found: &'held Products,
}

impl<'held> Written<'held> {
    /// Whether the unit takes the name from what is no adapter of the product.
    fn is_of_another(self, name: &str) -> bool {
        let types = self.unit.facts.types();
        let mut parts = types.parts.iter();
        let own = parts.any(|found| found.kind.declares() && found.name == name);
        let outer = part(self.unit) == Some(INFRASTRUCTURE);
        let reach = &self.unit.facts.wiring().reach;
        let mut paths = reach.paths.iter();
        let imported = paths.any(|path| {
            let named = path.strip_suffix(name);
            named.is_some_and(|head| head.ends_with("::")) && self.leads_away(path)
        });
        (own && !outer) || imported
    }

    /// Whether the path ends outside every `infrastructure/`.
    fn leads_away(self, path: &'held str) -> bool {
        let crates = Crates {
            unit: self.unit,
            found: self.found,
        };
        let first = path.split_once("::").map_or(path, |parts| parts.0);
        let inside = crates.inside(path);
        let elsewhere = inside.is_some_and(|found| !found.target.contains(&INFRASTRUCTURE));
        crates.is_external(first) || elsewhere
    }
}
