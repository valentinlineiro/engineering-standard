//! TST-11 and LOOP-2, which read one run of the tests of every product, and
//! LOOP-4, which runs the cited ones again without the fix.

use super::assess::{Ran, passing};
use crate::checks::domain::change::{Change, Fix, Outcome, Rerun, Run, Unfixing, unseen};
use crate::checks::domain::product::{Unit, Written, failing, unrun};
use crate::checks::domain::shared::{ReadError, Report, borrowed};
use std::collections::BTreeSet;

const FAILING: &[&str] = &["TST-11"];
const PROVEN: &[&str] = &["LOOP-2"];
const SEEN: &[&str] = &["LOOP-4"];

/// What the rules are judged on: the change, what ran before, and the tests.
pub struct Proving<'held, Tests, Again> {
    /// Whether the phase holds the rules.
    pub due: bool,
    pub change: Result<Change, ReadError>,
    pub ran: &'held [Ran],
    pub suite: Suite<'held, Tests, Again>,
}

/// The folder of each product, its sources and how its tests run.
pub struct Suite<'held, Tests, Again> {
    pub products: Result<Vec<String>, ReadError>,
    pub tests: Tests,
    /// How they run without a fix.
    pub rerun: Again,
    pub written: Result<&'held [Unit], ReadError>,
}

/// The tests run only in a phase that holds the rules.
pub fn proven<Tests, Again>(proving: Proving<'_, Tests, Again>) -> Vec<Ran>
where
    Tests: Fn(&str) -> Result<Vec<Outcome>, ReadError>,
    Again: Fn(Fix<'_>) -> Result<Rerun, ReadError>,
{
    if proving.due {
        return judged(proving);
    }
    let nothing = |rules| Ran {
        rules,
        outcome: Ok(Report::default()),
    };
    vec![nothing(FAILING), nothing(PROVEN), nothing(SEEN)]
}

fn judged<Tests, Again>(proving: Proving<'_, Tests, Again>) -> Vec<Ran>
where
    Tests: Fn(&str) -> Result<Vec<Outcome>, ReadError>,
    Again: Fn(Fix<'_>) -> Result<Rerun, ReadError>,
{
    let Parted { committed, rerun } = parted(proving.suite);
    let ready = every(committed);
    let failed = tried(&ready);
    let mut rules = passing(proving.ran);
    rules.extend(passing(std::slice::from_ref(&failed)));
    let change = proving.change;
    let again = seen(borrowed(&change).map(|change| Unfixing { change, rerun }));
    let asked = Evidenced {
        change,
        suites: ready.tried,
        rules,
    };
    vec![failed, evidenced(asked), again]
}

/// The run of the tests of one product.
struct Tried {
    product: String,
    outcomes: Result<Vec<Outcome>, ReadError>,
}

/// What was tried and what the sources write.
struct Ready<'held> {
    tried: Result<Vec<Tried>, ReadError>,
    written: Result<&'held [Unit], ReadError>,
}

/// What the runs on the committed tree need.
struct Committed<'held, Tests> {
    products: Result<Vec<String>, ReadError>,
    tests: Tests,
    written: Result<&'held [Unit], ReadError>,
}

struct Parted<'held, Tests, Again> {
    committed: Committed<'held, Tests>,
    rerun: Again,
}

/// The runs on the committed tree apart from the one without a fix.
fn parted<Tests, Again>(suite: Suite<'_, Tests, Again>) -> Parted<'_, Tests, Again> {
    let Suite {
        products,
        tests,
        rerun,
        written,
    } = suite;
    let committed = Committed {
        products,
        tests,
        written,
    };
    Parted { committed, rerun }
}

/// Every product is tried, whatever happens to the others.
fn every<Tests>(suite: Committed<'_, Tests>) -> Ready<'_>
where
    Tests: Fn(&str) -> Result<Vec<Outcome>, ReadError>,
{
    let Committed {
        products,
        tests,
        written,
    } = suite;
    let tried = products.map(|products| {
        let tried = products.into_iter().map(|product| {
            let outcomes = tests(&product);
            Tried { product, outcomes }
        });
        tried.collect()
    });
    Ready { tried, written }
}

/// TST-11, once every product was tried.
fn tried(ready: &Ready<'_>) -> Ran {
    let outcome = borrowed(&ready.tried).and_then(|suites| {
        let units = borrowed(&ready.written)?;
        failures(Judged { suites, units })
    });
    Ran {
        rules: FAILING,
        outcome,
    }
}

struct Judged<'held> {
    suites: &'held [Tried],
    units: &'held [Unit],
}

/// TST-11 is judged only when the tests of every product ran.
fn failures(judged: Judged<'_>) -> Result<Report, ReadError> {
    let Judged { suites, units } = judged;
    let ran = suites.iter().map(|tried| borrowed(&tried.outcomes));
    let ran: Result<Vec<_>, _> = ran.collect();
    let all: Vec<Outcome> = ran?.into_iter().flatten().cloned().collect();
    let mut found = failing(&all);
    let written = Written { units, ran: &all };
    found.violations.extend(unrun(written).violations);
    Ok(found)
}

struct Evidenced {
    change: Result<Change, ReadError>,
    suites: Result<Vec<Tried>, ReadError>,
    rules: BTreeSet<&'static str>,
}

/// LOOP-2, on the tests of the products its record cites.
fn evidenced(asked: Evidenced) -> Ran {
    let Evidenced {
        change,
        suites,
        rules,
    } = asked;
    let tests = |product: &str| {
        let mut all = borrowed(&suites)?.iter();
        let own = all.find(|tried| tried.product == product);
        let outcomes = own.map(|tried| borrowed(&tried.outcomes));
        outcomes.map_or_else(|| Ok(Vec::new()), |found| found.cloned())
    };
    let run = Run { tests, rules };
    Ran {
        rules: PROVEN,
        outcome: change.and_then(|change| change.recorded().proven_by(run)),
    }
}

/// LOOP-4, on the runs without the fix.
fn seen<Again>(asked: Result<Unfixing<'_, Again>, ReadError>) -> Ran
where
    Again: Fn(Fix<'_>) -> Result<Rerun, ReadError>,
{
    Ran {
        rules: SEEN,
        outcome: asked.and_then(unseen),
    }
}
