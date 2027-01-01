//! The rules judged on what the repository holds and on what a change does.

use super::assess::{Ran, passing};
use crate::checks::domain::change::{Change, Outcome, Run};
use crate::checks::domain::contents::{Tracked, binaries};
use crate::checks::domain::product::{
    Discarded, Formatting, Judging, Products, Unit, format, swallowing,
};
use crate::checks::domain::secrets::{Leak, secrets};
use crate::checks::domain::shared::{ReadError, Report, borrowed};
use crate::checks::domain::snapshot::Snapshot;

const DOCUMENTATION: &[&str] = &["DOC-1", "DOC-2", "DOC-3", "DOC-7", "DOC-9", "SEC-8"];
const CHANGE: &[&str] = &["DOC-5", "DOC-8", "WF-1"];
const CONTROL: &[&str] = &["CTL-1"];
const SIZE: &[&str] = &["FLOW-1"];
const RECORD: &[&str] = &["LOOP-1", "LOOP-3", "LOOP-5"];
const SCOPE: &[&str] = &["WF-2"];
const CONTENTS: &[&str] = &["SEC-14"];
const SECRETS: &[&str] = &["SEC-1"];
const FORMAT: &[&str] = &["FMT-1"];
const SWALLOWED: &[&str] = &["ERR-3"];
const PROVEN: &[&str] = &["LOOP-2"];

pub struct Held {
    pub snapshot: Result<Snapshot, ReadError>,
    pub files: Result<Vec<Tracked>, ReadError>,
}

pub fn held(read: Held) -> Vec<Ran> {
    let documentation = Ran {
        rules: DOCUMENTATION,
        outcome: read.snapshot.map(|found| found.check()),
    };
    let contents = Ran {
        rules: CONTENTS,
        outcome: read.files.map(|files| binaries(&files)),
    };
    vec![documentation, contents]
}

/// A reading of the products and what a tool of their language says of them.
pub struct Read<'held, Tool> {
    pub products: &'held Result<Products, ReadError>,
    pub tool: Tool,
}

pub fn formatted<Tool>(read: Read<'_, Tool>) -> Vec<Ran>
where
    Tool: Fn(&[Unit]) -> Result<Vec<String>, ReadError>,
{
    let Read { products, tool } = read;
    let outcome = borrowed(products).and_then(|found| {
        let units = &found.units;
        let unformatted = &tool(units)?;
        Ok(format(Formatting { units, unformatted }))
    });
    vec![Ran {
        rules: FORMAT,
        outcome,
    }]
}

pub fn swallowed<Tool>(read: Read<'_, Tool>) -> Vec<Ran>
where
    Tool: Fn(&[Unit]) -> Result<Vec<Discarded>, ReadError>,
{
    let Read { products, tool } = read;
    let outcome = borrowed(products).and_then(|found| {
        let units = &found.units;
        let discarded = &tool(units)?;
        Ok(swallowing(Judging { units, discarded }))
    });
    vec![Ran {
        rules: SWALLOWED,
        outcome,
    }]
}

/// What LOOP-2 is judged on: the change, what ran before, and the tests.
pub struct Proving<'held, Tests> {
    /// Whether the phase holds the rule.
    pub due: bool,
    pub change: Result<Change, ReadError>,
    pub ran: &'held [Ran],
    pub tests: Tests,
}

/// LOOP-2. The tests run only in a phase that holds the rule.
pub fn proven<Tests>(proving: Proving<'_, Tests>) -> Vec<Ran>
where
    Tests: Fn(&str) -> Result<Vec<Outcome>, ReadError>,
{
    let outcome = if proving.due {
        evidenced(proving)
    } else {
        Ok(Report::default())
    };
    vec![Ran {
        rules: PROVEN,
        outcome,
    }]
}

fn evidenced<Tests>(proving: Proving<'_, Tests>) -> Result<Report, ReadError>
where
    Tests: Fn(&str) -> Result<Vec<Outcome>, ReadError>,
{
    let Proving {
        change, ran, tests, ..
    } = proving;
    let rules = passing(ran);
    change?.recorded().proven_by(Run { tests, rules })
}

/// Apart from the rest: a scanner reads on its own, and is timed on its own.
pub fn leaked(leaks: Result<Vec<Leak>, ReadError>) -> Ran {
    Ran {
        rules: SECRETS,
        outcome: leaks.map(|leaks| secrets(&leaks)),
    }
}

pub fn changed(change: Result<Change, ReadError>) -> Vec<Ran> {
    let change = borrowed(&change);
    let immutable = Ran {
        rules: CHANGE,
        outcome: change.clone().map(Change::check),
    };
    let control = Ran {
        rules: CONTROL,
        outcome: change.clone().map(Change::escalations),
    };
    let size = Ran {
        rules: SIZE,
        outcome: change.clone().map(Change::oversize),
    };
    let mut ran = vec![immutable, control, size];
    ran.extend(stated(change));
    ran
}

/// The rules judged on what the change record states.
fn stated(change: Result<&Change, ReadError>) -> Vec<Ran> {
    let form = Ran {
        rules: RECORD,
        outcome: change.clone().map(|found| found.recorded().form()),
    };
    let scope = Ran {
        rules: SCOPE,
        outcome: change.and_then(|found| found.recorded().scope()),
    };
    vec![form, scope]
}
