use super::{Unit, declares_only};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::HashMap;

const ATTRIBUTES: &str = include_str!("../../../../../../adapters/rust/test-attributes");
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
    let test = unit.name.strip_prefix("src/test/").unwrap_or_default();
    test.split_once('/').unwrap_or_default()
}

fn fault(asked: (&Unit, &[Unit])) -> Option<&'static str> {
    let (unit, units) = asked;
    let (level, module) = level(unit);
    let tested = !titles(&unit.text).is_empty();
    let listed = LEVELS.contains(&level);
    if tested && HELPERS.contains(&level) {
        Some("a test in doubles or kit")
    } else if tested && !listed {
        Some("a test outside src/test/{unit,it,e2e,fuzz}")
    } else if listed && !tested && !declares_only(&unit.text) {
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
    let same = units.iter().filter(|other| other.root == unit.root);
    same.into_iter().any(|other| written.contains(&other.name))
}

/// The name of each function an attribute makes a test.
fn titles(text: &str) -> Vec<&str> {
    let mut lines = text.lines().map(str::trim);
    let mut titles = Vec::new();
    while let Some(line) = lines.next() {
        if is_test(line) {
            let named = lines.find_map(|line| line.split_once("fn "));
            let name = named.and_then(|found| found.1.split(['(', '<']).next());
            titles.push(name.unwrap_or_default());
        }
    }
    titles
}

fn is_test(line: &str) -> bool {
    let Some(attribute) = line.strip_prefix("#[") else {
        return false;
    };
    let path = attribute.split(['(', ']', ' ']).next().unwrap_or_default();
    let name = path.rsplit("::").next().unwrap_or_default();
    ATTRIBUTES.lines().any(|known| known == name)
}

/// A title met again at another level, in the same product.
fn repeated(units: &[Unit]) -> Vec<Violation> {
    let mut first: HashMap<(&str, &str), &str> = HashMap::new();
    let mut found = Vec::new();
    for unit in units.iter().filter(|unit| LEVELS.contains(&level(unit).0)) {
        for title in titles(&unit.text) {
            let kept = first.entry((&unit.root, title)).or_insert(level(unit).0);
            if *kept != level(unit).0 {
                let message = format!("{title} is also a title under {kept}");
                found.push(violation((unit, message)));
            }
        }
    }
    found
}
