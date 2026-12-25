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
    let lines = unit.text.lines().count();
    let long = (lines > LINES).then(|| format!("{lines} lines, over {LINES}"));
    let silenced = unit.text.lines().map(str::trim);
    let mut silenced = silenced.filter(|line| line.starts_with('#'));
    let silenced = silenced.any(|line| line.contains("rustfmt"));
    let silenced = silenced.then(|| "formatting suppressed".to_string());
    let changed = unformatted.contains(&unit.path);
    let changed = changed.then(|| "not formatted".to_string());
    [long, silenced, changed].into_iter().flatten().collect()
}
