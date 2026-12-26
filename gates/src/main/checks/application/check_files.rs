use super::language::Language;
use super::run_phase::Code;
use crate::checks::domain::contents::Tracked;
use crate::checks::domain::coverage::assess::Ran;
use crate::checks::domain::product::{
    Products, Unit, format, layout, marks, naming, placement, shapes, titles, units,
};
use crate::checks::domain::shared::{ReadError, Report};

const LAYOUT: &[&str] = &["LAY-1"];
const PLACEMENT: &[&str] = &["TST-2"];
const TITLES: &[&str] = &["TST-3"];
const FORMAT: &[&str] = &["FMT-1"];
const NAMES: &[&str] = &["NAME-1", "NAME-2", "NAME-4"];
const MARKS: &[&str] = &["SUP-1", "TST-8", "MAG-1"];
const SHAPES: &[&str] = &["CLS-1", "INT-1"];

/// The rules judged on the source units of each product.
pub(super) fn check_files(code: &Code) -> Vec<Ran> {
    let language = code.language.as_ref();
    let files = code.repository.tracked();
    let read = files.and_then(|files| read((&files, language)));
    let judged = |judge: fn(&Products) -> Report| match &read {
        Ok(products) => Ok(judge(products)),
        Err(error) => Err(error.clone()),
    };
    vec![
        group((
            LAYOUT,
            judged(|found| layout((&found.units, &found.strays))),
        )),
        group((PLACEMENT, judged(|found| placement(&found.units)))),
        group((TITLES, judged(|found| titles(&found.units)))),
        group((FORMAT, formatted((language, &read)))),
        group((NAMES, judged(naming))),
        group((MARKS, judged(|found| marks(&found.units)))),
        group((SHAPES, judged(|found| shapes(&found.units)))),
    ]
}

/// The products, each unit with what its source says.
fn read(asked: (&[Tracked], &dyn Language)) -> Result<Products, ReadError> {
    let (files, language) = asked;
    let found = units(files)?;
    let units = found.units.into_iter().map(|unit| {
        let facts = language.facts(&unit.source.text)?;
        Ok(Unit { facts, ..unit })
    });
    Ok(Products {
        units: units.collect::<Result<_, ReadError>>()?,
        strays: found.strays,
        packages: found.packages,
    })
}

fn formatted(asked: (&dyn Language, &Result<Products, ReadError>)) -> Result<Report, ReadError> {
    let (language, read) = asked;
    let units = &read.as_ref().map_err(Clone::clone)?.units;
    let unformatted = language.unformatted(units)?;
    Ok(format((units, &unformatted)))
}

pub(super) fn group(found: (&'static [&'static str], Result<Report, ReadError>)) -> Ran {
    let (rules, outcome) = found;
    Ran { rules, outcome }
}
