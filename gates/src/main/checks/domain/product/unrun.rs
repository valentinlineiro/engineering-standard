//! TST-11: a test of a product that is written and does not run.

use super::Unit;
use crate::checks::domain::change::{Outcome, Target, module};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::BTreeSet;

/// The levels whose tests run on every change.
const LEVELS: [&str; 3] = ["unit", "it", "fuzz"];
/// What a test a macro makes is called when it has no name of its own.
const UNNAMED: &str = "a test made by a macro";

/// The tests as the sources write them and as they ran.
pub struct Written<'held> {
    pub units: &'held [Unit],
    pub ran: &'held [Outcome],
}

pub fn unrun(asked: Written<'_>) -> Report {
    let Written { units, ran } = asked;
    let missing = |unit| missed(File { unit, units, ran });
    Report {
        violations: units.iter().flat_map(missing).collect(),
    }
}

#[derive(Clone, Copy)]
struct File<'held> {
    unit: &'held Unit,
    units: &'held [Unit],
    ran: &'held [Outcome],
}

/// The titles of one file that no outcome of its module holds.
fn missed(file: File<'_>) -> Vec<Violation> {
    let unit = file.unit;
    let judged = |found: &Target| LEVELS.contains(&found.level.as_str());
    let Some(wanted) = module(&unit.path).filter(judged) else {
        return Vec::new();
    };
    let under = under(Wanted { of: wanted, file });
    let titles = unit.facts.tests.titles.iter().map(String::as_str);
    let titles: BTreeSet<&str> = titles.collect();
    let unheld = titles.into_iter().filter(|title| {
        !is_held(Held {
            title,
            under: &under,
        })
    });
    unheld.map(|title| fault(Unrun { unit, title })).collect()
}

struct Wanted<'held> {
    of: Target,
    file: File<'held>,
}

/// The names that ran inside a module, without it, and in no module of another
/// file; the root of a level holds all.
fn under<'held>(wanted: Wanted<'held>) -> Vec<&'held str> {
    let Wanted { of, file } = wanted;
    let within = (!of.name.is_empty()).then(|| format!("{}/", of.name));
    let deeper = deeper(Wanted {
        of: of.clone(),
        file,
    });
    let own = file.ran.iter().map(|outcome| &outcome.test);
    let own = own.filter(|test| (&test.product, &test.level) == (&of.product, &of.level));
    let apart = own.filter(|test| !deeper.iter().any(|inner| test.name.starts_with(inner)));
    let names = apart.filter_map(|test| match &within {
        Some(within) => test.name.strip_prefix(within.as_str()),
        None => Some(test.name.as_str()),
    });
    names.collect()
}

/// The modules other files of the level hold inside this one, each ending in `/`.
fn deeper(wanted: Wanted<'_>) -> Vec<String> {
    let Wanted { of, file } = wanted;
    let within = (!of.name.is_empty()).then(|| format!("{}/", of.name));
    let others = file.units.iter().filter_map(|unit| module(&unit.path));
    let inside = others.filter(|other| {
        (&other.product, &other.level) == (&of.product, &of.level)
            && other.name != of.name
            && within.iter().all(|within| other.name.starts_with(within))
    });
    inside.map(|other| format!("{}/", other.name)).collect()
}

struct Held<'held> {
    title: &'held str,
    under: &'held [&'held str],
}

/// A case of the test and a module inside the file count; a title that is no
/// identifier is none, so any test of the module stands for it.
fn is_held(asked: Held<'_>) -> bool {
    let Held { title, under } = asked;
    let title = title.trim_start_matches("r#");
    if !is_named(title) {
        return !under.is_empty();
    }
    let mut parts = under.iter().flat_map(|name| name.split('/'));
    parts.any(|part| part == title)
}

fn is_named(title: &str) -> bool {
    let first = title.chars().next();
    first.is_some_and(|first| first.is_alphabetic() || first == '_')
}

struct Unrun<'held> {
    unit: &'held Unit,
    title: &'held str,
}

fn fault(unrun: Unrun<'_>) -> Violation {
    let Unrun { unit, title } = unrun;
    let name = Some(title).filter(|title| is_named(title.trim_start_matches("r#")));
    let message = format!("{} did not run", name.unwrap_or(UNNAMED));
    let path = &unit.path;
    Finding { path, message }.under("TST-11")
}
