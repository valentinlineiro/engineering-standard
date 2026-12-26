use super::Unit;
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::HashMap;

const LEVELS: [&str; 4] = ["unit", "it", "e2e", "fuzz"];
const MIRRORED: [&str; 3] = ["unit", "it", "fuzz"];
const HELPERS: [&str; 2] = ["doubles", "kit"];

/// TST-2: each test under its level, mirroring its module, with its own title.
pub fn placement(units: &[Unit]) -> Report {
    let misplaced = units.iter().filter_map(|unit| {
        let fault = fault(Placed { unit, units });
        fault.map(|message| {
            violation(Misplaced {
                unit,
                message: message.to_string(),
            })
        })
    });
    let violations = misplaced.chain(repeated(units)).collect();
    Report { violations }
}

struct Misplaced<'held> {
    unit: &'held Unit,
    message: String,
}

fn violation(found: Misplaced<'_>) -> Violation {
    let Misplaced { unit, message } = found;
    Finding {
        path: &unit.path,
        message,
    }
    .under("TST-2")
}

/// The level of a unit under `src/test/`, and its path from there.
fn level(unit: &Unit) -> (&str, &str) {
    let test = unit.name().strip_prefix("src/test/").unwrap_or_default();
    test.split_once('/').unwrap_or_default()
}

struct Placed<'held> {
    unit: &'held Unit,
    units: &'held [Unit],
}

fn fault(asked: Placed<'_>) -> Option<&'static str> {
    let unit = asked.unit;
    let (level, _) = level(unit);
    let tested = !unit.facts.tests.titles.is_empty();
    let listed = LEVELS.contains(&level);
    if is_disguised(unit) && !listed {
        Some("a test attribute under another name, or a documentation example")
    } else if tested && HELPERS.contains(&level) {
        Some("a test in doubles or kit")
    } else if tested && !listed {
        Some("a test outside src/test/{unit,it,e2e,fuzz}")
    } else if listed && !tested && !unit.facts.form.shape.declares_only {
        Some("neither a test nor only declarations")
    } else {
        unmirrored(asked)
    }
}

/// A test the recognition would not see by its name.
fn is_disguised(unit: &Unit) -> bool {
    unit.facts.tests.aliased || unit.facts.tests.documented
}

fn unmirrored(asked: Placed<'_>) -> Option<&'static str> {
    let Placed { unit, units } = asked;
    let (level, module) = level(unit);
    let contract = level == "it" && module.starts_with("contract/");
    let tested = !unit.facts.tests.titles.is_empty();
    let mirrors = tested && MIRRORED.contains(&level) && !contract;
    let mirrored = || {
        mirrored_by(Mirror {
            unit,
            module,
            units,
        })
    };
    (mirrors && mirrored().is_none()).then_some("mirrors no module of src/main")
}

pub(super) struct Mirror<'held> {
    pub unit: &'held Unit,
    pub module: &'held str,
    pub units: &'held [Unit],
}

/// A module is a file or a folder with its `mod.rs`.
pub(super) fn mirrored_by<'held>(asked: Mirror<'held>) -> Option<&'held Unit> {
    let Mirror {
        unit,
        module,
        units,
    } = asked;
    let stem = module.strip_suffix(".rs").unwrap_or(module);
    let stem = stem.strip_suffix("/mod").unwrap_or(stem);
    let written = [
        format!("src/main/{stem}.rs"),
        format!("src/main/{stem}/mod.rs"),
    ];
    let mut same = units.iter().filter(|other| other.root == unit.root);
    same.find(|other| written.iter().any(|name| name == other.name()))
}

/// A title met again at another level, in the same product.
fn repeated(units: &[Unit]) -> Vec<Violation> {
    let mut first: HashMap<(&str, &str), &str> = HashMap::new();
    let mut found = Vec::new();
    let levelled = units.iter().filter(|unit| LEVELS.contains(&level(unit).0));
    let titled = levelled.flat_map(|unit| {
        let titles = unit.facts.tests.titles.iter();
        titles.map(move |title| (unit, title))
    });
    for (unit, title) in titled.filter(|found| !found.1.is_empty()) {
        let kept = first
            .entry((&unit.root, title.as_str()))
            .or_insert(level(unit).0);
        if *kept != level(unit).0 {
            let message = format!("{title} is also a title under {kept}");
            found.push(violation(Misplaced { unit, message }));
        }
    }
    found
}
