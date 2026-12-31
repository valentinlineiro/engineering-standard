use super::formatter::Formatter;
use super::parser::Parser;
use super::run_phase::Code;
use crate::checks::domain::contents::Tracked;
use crate::checks::domain::coverage::assess::Ran;
use crate::checks::domain::product::{
    Formatting, Products, Scanned, Unit, bans, bodies, branching, comments, complexity, contracts,
    duplication, encoding, format, isolation, layout, marks, naming, parameters, placement, reach,
    shapes, tested, titles, units,
};
use crate::checks::domain::shared::{ReadError, Report, borrowed};

const LAYOUT: &[&str] = &["LAY-1"];
const PLACEMENT: &[&str] = &["TST-2"];
const TITLES: &[&str] = &["TST-3"];
const TESTED: &[&str] = &["TST-1"];
const FORMAT: &[&str] = &["FMT-1"];
const NAMES: &[&str] = &["NAME-1", "NAME-2", "NAME-4"];
const ENCODED: &[&str] = &["NAME-3"];
const CONTRACTS: &[&str] = &["LAY-2"];
const ISOLATION: &[&str] = &["UT-1"];
const BODIES: &[&str] = &["UT-2"];
const REACH: &[&str] = &["UT-3"];
const MARKS: &[&str] = &["SUP-1", "TST-8", "MAG-1", "UT-4"];
const SHAPES: &[&str] = &["CLS-1", "INT-1"];
const PARAMETERS: &[&str] = &["PAR-1"];
const LIMITS: &[&str] = &["CC-1"];
const BANS: &[&str] = &["NUL-1", "TST-4", "TST-5"];
const COMMENTS: &[&str] = &["COM-1", "COM-2"];
const BRANCHING: &[&str] = &["DEM-1", "OCP-1", "FUN-1"];
/// Rust has no class that extends a class: there is nothing to find.
const INHERITANCE: &[&str] = &["INH-1"];

/// Rules and what judges them on the products.
struct Group {
    rules: &'static [&'static str],
    judge: fn(&Products) -> Report,
}

const GROUPS: &[Group] = &[
    Group {
        rules: LAYOUT,
        judge: |found| {
            let (units, strays) = (&found.units, &found.strays);
            layout(Scanned { units, strays })
        },
    },
    Group {
        rules: PLACEMENT,
        judge: |found| placement(&found.units),
    },
    Group {
        rules: TITLES,
        judge: |found| titles(&found.units),
    },
    Group {
        rules: TESTED,
        judge: |found| tested(&found.units),
    },
    Group {
        rules: NAMES,
        judge: naming,
    },
    Group {
        rules: ENCODED,
        judge: encoding,
    },
    Group {
        rules: CONTRACTS,
        judge: |found| contracts(&found.units),
    },
    Group {
        rules: ISOLATION,
        judge: |found| isolation(&found.units),
    },
    Group {
        rules: BODIES,
        judge: |found| bodies(&found.units),
    },
    Group {
        rules: REACH,
        judge: reach,
    },
    Group {
        rules: MARKS,
        judge: |found| marks(&found.units),
    },
    Group {
        rules: SHAPES,
        judge: |found| shapes(&found.units),
    },
    Group {
        rules: PARAMETERS,
        judge: |found| parameters(&found.units),
    },
    Group {
        rules: LIMITS,
        judge: |found| {
            let mut report = complexity(&found.units);
            let copies = duplication(&found.units);
            report.violations.extend(copies.violations);
            report
        },
    },
    Group {
        rules: BANS,
        judge: |found| bans(&found.units),
    },
    Group {
        rules: COMMENTS,
        judge: |found| comments(&found.units),
    },
    Group {
        rules: BRANCHING,
        judge: |found| branching(&found.units),
    },
    Group {
        rules: INHERITANCE,
        judge: |_| Report {
            violations: Vec::new(),
        },
    },
];

/// The rules judged on the source units of each product.
pub fn check_files(code: &Code) -> Vec<Ran> {
    let parser = code.parser.as_ref();
    let files = code.repository.tracked();
    let read = files.and_then(|files| {
        let files = &files;
        read(Reading { files, parser })
    });
    let judged = GROUPS.iter().map(|group| Ran {
        rules: group.rules,
        outcome: borrowed(&read).map(group.judge),
    });
    let format = Ran {
        rules: FORMAT,
        outcome: formatted(Judging {
            formatter: code.formatter.as_ref(),
            read: &read,
        }),
    };
    judged.chain([format]).collect()
}

struct Reading<'held> {
    files: &'held [Tracked],
    parser: &'held dyn Parser,
}

/// The products, each unit with what its source says.
fn read(asked: Reading<'_>) -> Result<Products, ReadError> {
    let Reading { files, parser } = asked;
    let found = units(files)?;
    let units = found.units.into_iter().map(|unit| {
        let facts = parser.facts(&unit.source.text)?;
        Ok(Unit { facts, ..unit })
    });
    Ok(Products {
        units: units.collect::<Result<_, ReadError>>()?,
        strays: found.strays,
        packages: found.packages,
    })
}

struct Judging<'held> {
    formatter: &'held dyn Formatter,
    read: &'held Result<Products, ReadError>,
}

fn formatted(asked: Judging<'_>) -> Result<Report, ReadError> {
    let Judging { formatter, read } = asked;
    let units = &borrowed(read)?.units;
    let unformatted = formatter.unformatted(units)?;
    Ok(format(Formatting {
        units,
        unformatted: &unformatted,
    }))
}
