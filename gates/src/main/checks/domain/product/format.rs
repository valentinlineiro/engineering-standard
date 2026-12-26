use super::Unit;
use crate::checks::domain::shared::{Finding, Report};

const LINES: usize = 200;

pub struct Formatting<'held> {
    pub units: &'held [Unit],
    pub unformatted: &'held [String],
}

/// FMT-1: given the paths the formatter would change.
pub fn format(found: Formatting<'_>) -> Report {
    let Formatting { units, unformatted } = found;
    let violations = units.iter().flat_map(|unit| {
        let faults = faults(Examined { unit, unformatted }).into_iter();
        faults.map(|message| {
            Finding {
                path: &unit.path,
                message,
            }
            .under("FMT-1")
        })
    });
    Report {
        violations: violations.collect(),
    }
}

struct Examined<'held> {
    unit: &'held Unit,
    unformatted: &'held [String],
}

fn faults(asked: Examined<'_>) -> Vec<String> {
    let Examined { unit, unformatted } = asked;
    let lines = unit.source.text.lines().count();
    let long = (lines > LINES).then(|| format!("{lines} lines, over {LINES}"));
    let silenced = unit.facts.form.shape.silences_formatter;
    let silenced = silenced.then(|| "formatting suppressed".to_string());
    let broken = unit.facts.form.shape.broken;
    let broken = broken.then(|| "does not parse".to_string());
    let changed = unformatted.contains(&unit.path);
    let changed = changed.then(|| "not formatted".to_string());
    [long, silenced, broken, changed]
        .into_iter()
        .flatten()
        .collect()
}
