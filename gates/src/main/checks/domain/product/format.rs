use super::Unit;
use crate::checks::domain::shared::{Finding, Report};

const LINES: usize = 200;

/// FMT-1: given the paths the formatter would change.
pub fn format(found: (&[Unit], &[String])) -> Report {
    let (units, unformatted) = found;
    let violations = units.iter().flat_map(|unit| {
        let faults = faults((unit, unformatted)).into_iter();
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

fn faults(asked: (&Unit, &[String])) -> Vec<String> {
    let (unit, unformatted) = asked;
    let lines = unit.source.text.lines().count();
    let long = (lines > LINES).then(|| format!("{lines} lines, over {LINES}"));
    let silenced = unit.facts.shape.silences_formatter;
    let silenced = silenced.then(|| "formatting suppressed".to_string());
    let broken = unit.facts.shape.broken;
    let broken = broken.then(|| "does not parse".to_string());
    let changed = unformatted.contains(&unit.path);
    let changed = changed.then(|| "not formatted".to_string());
    [long, silenced, broken, changed]
        .into_iter()
        .flatten()
        .collect()
}
