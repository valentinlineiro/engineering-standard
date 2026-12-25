use super::Unit;
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::HashMap;

const LEVELS: [&str; 4] = ["unit", "it", "e2e", "fuzz"];
const MIRRORED: [&str; 3] = ["unit", "it", "fuzz"];
const HELPERS: [&str; 2] = ["doubles", "kit"];

/// TST-2: each test under its level, mirroring its module, with its own title.
pub fn placement(units: &[Unit]) -> Report {
    let misplaced = units.iter().filter_map(|unit| {
        let fault = fault((unit, units));
        fault.map(|message| violation((unit, message.to_string())))
    });
    let violations = misplaced.chain(repeated(units)).collect();
    Report { violations }
}

fn violation(found: (&Unit, String)) -> Violation {
    let (unit, message) = found;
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

fn fault(asked: (&Unit, &[Unit])) -> Option<&'static str> {
    let (unit, units) = asked;
    let (level, module) = level(unit);
    let tested = !unit.facts.tests.titles.is_empty();
    let disguised = unit.facts.tests.aliased || unit.facts.tests.documented;
    let listed = LEVELS.contains(&level);
    if disguised && !listed {
        Some("a test attribute under another name, or a documentation example")
    } else if tested && HELPERS.contains(&level) {
        Some("a test in doubles or kit")
    } else if tested && !listed {
        Some("a test outside src/test/{unit,it,e2e,fuzz}")
    } else if listed && !tested && !unit.facts.shape.declares_only {
        Some("neither a test nor only declarations")
    } else {
        let contract = level == "it" && module.starts_with("contract/");
        let mirrors = tested && MIRRORED.contains(&level) && !contract;
        (mirrors && !exists((unit, module, units))).then_some("mirrors no module of src/main")
    }
}

/// A module is a file or a folder with its `mod.rs`.
fn exists(asked: (&Unit, &str, &[Unit])) -> bool {
    let (unit, module, units) = asked;
    let stem = module.strip_suffix(".rs").unwrap_or(module);
    let stem = stem.strip_suffix("/mod").unwrap_or(stem);
    let written = [
        format!("src/main/{stem}.rs"),
        format!("src/main/{stem}/mod.rs"),
    ];
    let mut same = units.iter().filter(|other| other.root == unit.root);
    same.any(|other| written.iter().any(|name| name == other.name()))
}

/// A title met again at another level, in the same product.
fn repeated(units: &[Unit]) -> Vec<Violation> {
    let mut first: HashMap<(&str, &str), &str> = HashMap::new();
    let mut found = Vec::new();
    for unit in units.iter().filter(|unit| LEVELS.contains(&level(unit).0)) {
        let titles = unit.facts.tests.titles.iter();
        for title in titles.filter(|title| !title.is_empty()) {
            let kept = first
                .entry((&unit.root, title.as_str()))
                .or_insert(level(unit).0);
            if *kept != level(unit).0 {
                let message = format!("{title} is also a title under {kept}");
                found.push(violation((unit, message)));
            }
        }
    }
    found
}
