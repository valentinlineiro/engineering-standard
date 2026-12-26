use super::language::Language;
use super::run_phase::Code;
use crate::checks::domain::contents::Tracked;
use crate::checks::domain::coverage::assess::Ran;
use crate::checks::domain::product::{
    Formatting, Products, Scanned, Unit, format, layout, marks, naming, parameters, placement,
    shapes, titles, units,
};
use crate::checks::domain::shared::{ReadError, Report};

const LAYOUT: &[&str] = &["LAY-1"];
const PLACEMENT: &[&str] = &["TST-2"];
const TITLES: &[&str] = &["TST-3"];
const FORMAT: &[&str] = &["FMT-1"];
const NAMES: &[&str] = &["NAME-1", "NAME-2", "NAME-4"];
const MARKS: &[&str] = &["SUP-1", "TST-8", "MAG-1", "UT-4"];
const SHAPES: &[&str] = &["CLS-1", "INT-1"];
const PARAMETERS: &[&str] = &["PAR-1"];

/// The rules judged on the source units of each product.
pub(super) fn check_files(code: &Code) -> Vec<Ran> {
    let language = code.language.as_ref();
    let files = code.repository.tracked();
    let read = files.and_then(|files| {
        read(Reading {
            files: &files,
            language,
        })
    });
    let judged = |judge: fn(&Products) -> Report| match &read {
        Ok(products) => Ok(judge(products)),
        Err(error) => Err(error.clone()),
    };
    vec![
        Ran {
            rules: LAYOUT,
            outcome: judged(|found| {
                layout(Scanned {
                    units: &found.units,
                    strays: &found.strays,
                })
            }),
        },
        Ran {
            rules: PLACEMENT,
            outcome: judged(|found| placement(&found.units)),
        },
        Ran {
            rules: TITLES,
            outcome: judged(|found| titles(&found.units)),
        },
        Ran {
            rules: FORMAT,
            outcome: formatted(Formatter {
                language,
                read: &read,
            }),
        },
        Ran {
            rules: NAMES,
            outcome: judged(naming),
        },
        Ran {
            rules: MARKS,
            outcome: judged(|found| marks(&found.units)),
        },
        Ran {
            rules: SHAPES,
            outcome: judged(|found| shapes(&found.units)),
        },
        Ran {
            rules: PARAMETERS,
            outcome: judged(|found| parameters(&found.units)),
        },
    ]
}

struct Reading<'held> {
    files: &'held [Tracked],
    language: &'held dyn Language,
}

/// The products, each unit with what its source says.
fn read(asked: Reading<'_>) -> Result<Products, ReadError> {
    let Reading { files, language } = asked;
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

struct Formatter<'held> {
    language: &'held dyn Language,
    read: &'held Result<Products, ReadError>,
}

fn formatted(asked: Formatter<'_>) -> Result<Report, ReadError> {
    let Formatter { language, read } = asked;
    let units = &read.as_ref().map_err(Clone::clone)?.units;
    let unformatted = language.unformatted(units)?;
    Ok(format(Formatting {
        units,
        unformatted: &unformatted,
    }))
}
