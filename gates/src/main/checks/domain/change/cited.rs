//! What a done criterion cites and what a run found of it.

use super::proven::Judging;
use crate::checks::domain::shared::{is_digits, is_source, tested};
use std::collections::BTreeSet;

const LEVEL_OF_RELEASE: &str = "e2e";
/// The rules that judge the record, which is not evidence of itself.
const OF_RECORD: [&str; 2] = ["LOOP-", "JDG-"];

pub struct Criterion {
    pub text: String,
    pub evidence: String,
}

/// A test, or the tests of a file: the product, the level, and the module and
/// title with `/` between them.
#[derive(Clone)]
pub struct Target {
    pub product: String,
    pub level: String,
    pub name: String,
}

#[derive(Clone)]
pub struct Outcome {
    pub test: Target,
    pub passed: bool,
    /// Whether it failed an assertion or panicked in production code.
    pub caught: bool,
}

/// The tests that ran and the rules that passed.
pub struct Found {
    pub outcomes: Vec<Outcome>,
    pub rules: BTreeSet<&'static str>,
}

/// What one line of evidence names, as it is written.
pub(super) enum Cited<'held> {
    Nothing,
    Test(Named<'held>),
    File(Named<'held>),
    Rule(&'held str),
    Path(&'held str),
}

/// The test or file a line names and the module it is.
pub(super) struct Named<'held> {
    written: &'held str,
    wanted: Target,
}

impl<'held> Cited<'held> {
    pub fn of(evidence: &'held str) -> Self {
        let written = evidence.trim();
        if written.is_empty() {
            return Self::Nothing;
        }
        let (path, title) = written.split_once(' ').unwrap_or((written, ""));
        match module(path) {
            Some(wanted) if wanted.level != LEVEL_OF_RELEASE => {
                let named = Named { written, wanted };
                if title.is_empty() {
                    Self::File(named)
                } else {
                    Self::Test(named.titled(title))
                }
            }
            _ if is_rule(written) => Self::Rule(written),
            _ => Self::Path(written),
        }
    }

    /// The product whose tests have to run.
    pub fn product(self) -> Option<String> {
        match self {
            Self::Test(named) | Self::File(named) => Some(named.wanted.product),
            _ => None,
        }
    }

    /// The level of the tests the line names.
    pub fn level(self) -> Option<String> {
        match self {
            Self::Test(named) | Self::File(named) => Some(named.wanted.level),
            _ => None,
        }
    }

    /// Whether a test the line names caught the fault.
    pub fn sees(self, ran: &[Outcome]) -> bool {
        match self {
            Self::Test(named) | Self::File(named) => {
                let mut failed = ran.iter().filter(|outcome| outcome.caught);
                failed.any(|outcome| named.means(&outcome.test))
            }
            _ => false,
        }
    }

    /// Why this is no proof, if it is none.
    pub fn problem(self, judging: &Judging<'_>) -> Option<String> {
        match self {
            Self::Nothing => Some("names no evidence".to_string()),
            Self::Test(named) | Self::File(named) => named.unpassed(judging),
            Self::Rule(id) => judging.ruled(id),
            Self::Path(path) => judging.pathed(path),
        }
    }
}

impl<'held> Named<'held> {
    fn titled(self, title: &str) -> Self {
        let title = title.replace("::", "/");
        let parts = [self.wanted.name.as_str(), &title].into_iter();
        let parts: Vec<&str> = parts.filter(|part| !part.is_empty()).collect();
        let wanted = Target {
            name: parts.join("/"),
            ..self.wanted
        };
        Self { wanted, ..self }
    }

    /// What is named is meant with everything inside it: cases or modules.
    fn means(&self, test: &Target) -> bool {
        let wanted = &self.wanted;
        let placed = (&test.product, &test.level) == (&wanted.product, &wanted.level);
        placed && (test.name == wanted.name || under(&wanted.name)(&test.name))
    }

    /// Nothing when some test is meant and every one meant passed.
    fn unpassed(self, judging: &Judging<'_>) -> Option<String> {
        let outcomes = judging.found.outcomes.iter();
        let mut meant = outcomes.filter(|outcome| self.means(&outcome.test));
        let first = meant.next();
        let passed = first.is_some_and(|first| first.passed) && meant.all(|more| more.passed);
        (!passed).then(|| format!("{} did not pass", self.written))
    }
}

impl Judging<'_> {
    fn ruled(&self, id: &str) -> Option<String> {
        if OF_RECORD.iter().any(|family| id.starts_with(family)) {
            return Some(format!("{id} is not evidence"));
        }
        (!self.found.rules.contains(id)).then(|| format!("{id} did not pass"))
    }

    fn pathed(&self, path: &str) -> Option<String> {
        if path == self.declaration.path {
            return Some(format!("{path} is not evidence"));
        }
        let mut removed = self.parts.sizes.iter().filter(|size| size.deleted);
        let touched = self.parts.paths.iter().any(|held| held == path);
        if !touched || removed.any(|size| size.path == path) {
            return Some(format!("{path} does not exist in this change"));
        }
        let coded = self.parts.paths.iter().any(|held| is_source(held));
        let proven = !coded || module(path).is_some();
        let asked = format!("a change under src/ cites a test or a rule, not {path}");
        (!proven).then_some(asked)
    }
}

/// Whether a test is inside a module or is one case of a test; every test is
/// inside the root of a level, which has no name.
fn under(name: &str) -> impl Fn(&str) -> bool + use<> {
    let within = (!name.is_empty()).then(|| format!("{name}/"));
    move |test| within.iter().all(|within| test.starts_with(within))
}

/// The module a test file is, as its path mirrors it.
pub fn module(path: &str) -> Option<Target> {
    let (product, within) = tested(path)?;
    let (level, file) = within.split_once('/')?;
    let stem = file.rsplit_once('.').map_or(file, |parts| parts.0);
    let mut names: Vec<&str> = stem.split('/').collect();
    names.pop_if(|last| matches!(*last, "mod" | "main"));
    Some(Target {
        product: product.to_string(),
        level: level.to_string(),
        name: names.join("/"),
    })
}

fn is_rule(text: &str) -> bool {
    let parts = text.rsplit_once('-');
    parts.is_some_and(|(family, number)| {
        let upper = |mark: char| mark.is_ascii_uppercase() || mark.is_ascii_digit();
        is_digits(number) && family.starts_with(upper) && family.chars().all(upper)
    })
}
