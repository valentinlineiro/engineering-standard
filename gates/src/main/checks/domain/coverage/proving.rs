//! TST-11 and LOOP-2, which read one run of the tests of every product.

use super::assess::{Ran, passing};
use crate::checks::domain::change::{Change, Outcome, Run};
use crate::checks::domain::product::failing;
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
    pub suite: Suite<Tests>,
}

/// The folder of each product and how its tests run.
pub struct Suite<Tests> {
    pub products: Result<Vec<String>, ReadError>,
    pub tests: Tests,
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
    let suites = every(proving.suite);
    let failed = Ran {
        rules: FAILING,
        outcome: borrowed(&suites).and_then(|suites| failures(suites)),
    };
    let mut rules = passing(proving.ran);
    rules.extend(passing(std::slice::from_ref(&failed)));
    let asked = Evidenced {
        change: proving.change,
        suites,
        rules,
    };
    vec![failed, evidenced(asked)]
}

/// The run of the tests of one product.
struct Tried {
    product: String,
    outcomes: Result<Vec<Outcome>, ReadError>,
}

/// Every product is tried, whatever happens to the others.
fn every<Tests>(suite: Suite<Tests>) -> Result<Vec<Tried>, ReadError>
where
    Tests: Fn(&str) -> Result<Vec<Outcome>, ReadError>,
{
    let Suite { products, tests } = suite;
    let tried = products?.into_iter().map(|product| {
        let outcomes = tests(&product);
        Tried { product, outcomes }
    });
    Ok(tried.collect())
}

/// TST-11 is judged only when the tests of every product ran.
fn failures(suites: &[Tried]) -> Result<Report, ReadError> {
    let ran = suites.iter().map(|tried| borrowed(&tried.outcomes));
    let ran: Result<Vec<_>, _> = ran.collect();
    let all = ran?.into_iter().flatten().cloned();
    Ok(failing(&all.collect::<Vec<_>>()))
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
