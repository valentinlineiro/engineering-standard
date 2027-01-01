//! LOOP-2: the evidence of each done criterion exists and passed.

use super::cited::Cited;
use super::{Criterion, Declaration, Finding, Found, Outcome, Parts, Recorded, Violation};
use crate::checks::domain::shared::{ReadError, Report, unreadable};
use std::collections::BTreeSet;

impl Recorded<'_> {
    /// The products whose tests a change record cites.
    pub(super) fn cited(&self) -> BTreeSet<String> {
        let declarations = self.parts.records.declarations.iter();
        let done = declarations.flat_map(|declaration| &declaration.claims.done);
        let cited = done.filter_map(|criterion| Cited::of(&criterion.evidence).product());
        cited.collect()
    }

    /// LOOP-2, once the cited tests of each product ran.
    pub fn proven_by<Tests>(&self, run: Run<Tests>) -> Result<Report, ReadError>
    where
        Tests: Fn(&str) -> Result<Vec<Outcome>, ReadError>,
    {
        let Run { tests, rules } = run;
        let products = self.cited().into_iter();
        let outcomes: Result<Vec<_>, _> = products.map(|product| tests(&product)).collect();
        self.proven(&Found {
            outcomes: outcomes?.into_iter().flatten().collect(),
            rules,
        })
    }

    /// LOOP-2, on the one record of the change.
    fn proven(&self, found: &Found) -> Result<Report, ReadError> {
        let [declaration] = self.parts.records.declarations.as_slice() else {
            return Err(unreadable("no change record names evidence"));
        };
        let judging = Judging {
            parts: self.parts,
            declaration,
            found,
        };
        let done = declaration.claims.done.iter();
        let faults = done.filter_map(|criterion| judging.fault(criterion));
        Ok(Report {
            violations: faults.collect(),
        })
    }
}

/// How to run the tests of a product and the rules that passed without them.
pub struct Run<Tests> {
    pub tests: Tests,
    pub rules: BTreeSet<&'static str>,
}

/// What a criterion is judged against.
pub(super) struct Judging<'held> {
    pub parts: &'held Parts,
    pub declaration: &'held Declaration,
    pub found: &'held Found,
}

impl Judging<'_> {
    fn fault(&self, criterion: &Criterion) -> Option<Violation> {
        let problem = Cited::of(&criterion.evidence).problem(self)?;
        let message = format!("{}: {problem}", criterion.text);
        let path = self.declaration.path.as_str();
        Some(Finding { path, message }.under("LOOP-2"))
    }
}
