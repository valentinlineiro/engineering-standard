//! The rules judged on the source units, and what judges each.

use super::{
    Products, Scanned, architecture, assembly, bans, bodies, boundaries, branching, comments,
    complexity, contracts, delivery, doubles, duplication, encoding, isolation, layout, marks,
    naming, parameters, placement, raising, reach, shapes, tested, titles, use_cases,
};
use crate::checks::domain::coverage::assess::Ran;
use crate::checks::domain::shared::{ReadError, Report, borrowed};

const LAYOUT: &[&str] = &["LAY-1"];
const PLACEMENT: &[&str] = &["TST-2"];
const TITLES: &[&str] = &["TST-3"];
const TESTED: &[&str] = &["TST-1"];
const USE_CASES: &[&str] = &["UC-1"];
const GRAPH: &[&str] = &["ARC-1"];
const MODULES: &[&str] = &["MOD-1"];
const ASSEMBLY: &[&str] = &["CMP-1"];
const DELIVERY: &[&str] = &["DLV-1"];
const RAISING: &[&str] = &["ERR-1"];
const DOUBLES: &[&str] = &["DBL-1"];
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
        rules: USE_CASES,
        judge: |found| use_cases(&found.units),
    },
    Group {
        rules: DELIVERY,
        judge: |found| delivery(&found.units),
    },
    Group {
        rules: GRAPH,
        judge: architecture,
    },
    Group {
        rules: MODULES,
        judge: boundaries,
    },
    Group {
        rules: ASSEMBLY,
        judge: assembly,
    },
    Group {
        rules: RAISING,
        judge: raising,
    },
    Group {
        rules: DOUBLES,
        judge: doubles,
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

pub fn judged(read: &Result<Products, ReadError>) -> Vec<Ran> {
    let judged = GROUPS.iter().map(|group| Ran {
        rules: group.rules,
        outcome: borrowed(read).map(group.judge),
    });
    judged.collect()
}
