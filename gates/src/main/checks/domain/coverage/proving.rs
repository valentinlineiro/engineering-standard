//! TST-11 and LOOP-2, which read one run of the tests of every product.

use super::assess::{Ran, passing};
use crate::checks::domain::change::{Change, Outcome, Run};
use crate::checks::domain::product::{Unit, Written, failing, unrun};
use crate::checks::domain::shared::{ReadError, Report, borrowed};
use std::collections::BTreeSet;

const FAILING: &[&str] = &["TST-11"];
const PROVEN: &[&str] = &["LOOP-2"];

/// What the rules are judged on: the change, what ran before, and the tests.
pub struct Proving<'held, Tests> {
    /// Whether the phase holds the rules.
    pub due: bool,
    pub change: Result<Change, ReadError>,
    pub ran: &'held [Ran],
    pub suite: Suite<'held, Tests>,
}

/// The folder of each product, its sources and how its tests run.
pub struct Suite<'held, Tests> {
    pub products: Result<Vec<String>, ReadError>,
    pub tests: Tests,
    pub written: Result<&'held [Unit], ReadError>,
}

/// The tests run only in a phase that holds the rules.
pub fn proven<Tests>(proving: Proving<'_, Tests>) -> Vec<Ran>
where
    Tests: Fn(&str) -> Result<Vec<Outcome>, ReadError>,
{
    if proving.due {
        return judged(proving);
    }
    let nothing = |rules| Ran {
        rules,
        outcome: Ok(Report::default()),
    };
    vec![nothing(FAILING), nothing(PROVEN)]
}

fn judged<Tests>(proving: Proving<'_, Tests>) -> Vec<Ran>
where
    Tests: Fn(&str) -> Result<Vec<Outcome>, ReadError>,
{
    let ready = every(proving.suite);
    let failed = tried(&ready);
    let mut rules = passing(proving.ran);
    rules.extend(passing(std::slice::from_ref(&failed)));
    let asked = Evidenced {
        change: proving.change,
        suites: ready.tried,
        rules,
    };
    vec![failed, evidenced(asked)]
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

/// Every product is tried, whatever happens to the others.
fn every<Tests>(suite: Suite<'_, Tests>) -> Ready<'_>
where
    Tests: Fn(&str) -> Result<Vec<Outcome>, ReadError>,
{
    let Suite {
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
