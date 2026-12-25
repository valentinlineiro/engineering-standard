use super::formatter::Formatter;
use super::repository::Repository;
use crate::checks::domain::coverage::assess::Ran;
use crate::checks::domain::product::{Unit, format, layout, placement, units};
use crate::checks::domain::shared::{ReadError, Report};

const LAYOUT: &[&str] = &["LAY-1"];
const PLACEMENT: &[&str] = &["TST-2"];
const FORMAT: &[&str] = &["FMT-1"];

/// The rules judged on the source units of each product.
pub(super) fn check_files(sources: (&dyn Repository, &dyn Formatter)) -> [Ran; 3] {
    let (repository, formatter) = sources;
    let files = repository.tracked();
    let units = files.and_then(|files| units(&files));
    let judged = |judge: fn(&[Unit]) -> Report| match &units {
        Ok(units) => Ok(judge(units)),
        Err(error) => Err(error.clone()),
    };
    [
        group((LAYOUT, judged(layout))),
        group((PLACEMENT, judged(placement))),
        group((FORMAT, formatted((formatter, &units)))),
    ]
}

fn formatted(asked: (&dyn Formatter, &Result<Vec<Unit>, ReadError>)) -> Result<Report, ReadError> {
    let (formatter, units) = asked;
    let units = units.as_ref().map_err(Clone::clone)?;
    let unformatted = formatter.unformatted(units)?;
    Ok(format((units, &unformatted)))
}

pub(super) fn group(found: (&'static [&'static str], Result<Report, ReadError>)) -> Ran {
    let (rules, outcome) = found;
    Ran { rules, outcome }
}
