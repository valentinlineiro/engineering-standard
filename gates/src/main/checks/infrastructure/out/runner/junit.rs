//! The JUnit report of a test run.

use crate::checks::domain::change::{Outcome, Target};
use crate::checks::domain::shared::{ReadError, unreadable};
use roxmltree::{Document, Node};
use std::collections::BTreeMap;

/// A report, the product whose tests it tells of and the level each of its test
/// targets holds.
pub struct Report<'held> {
    pub product: &'held str,
    pub xml: &'held str,
    pub levels: &'held BTreeMap<String, String>,
}

/// What a test case holds when it did not pass.
const UNPASSED: [&str; 5] = [
    "failure",
    "error",
    "skipped",
    "flakyFailure",
    "rerunFailure",
];

pub fn outcomes(report: Report<'_>) -> Result<Vec<Outcome>, ReadError> {
    let Report {
        product,
        xml,
        levels,
    } = report;
    let held = Held { product, levels };
    let parsed = parsed(xml)?;
    let cases = parsed.descendants().filter(named("testcase"));
    Ok(cases.map(|case| held.outcome(case)).collect())
}

fn parsed(xml: &str) -> Result<Document<'_>, ReadError> {
    Document::parse(xml).map_err(|error| unreadable(error.to_string()))
}

fn named(tag: &str) -> impl Fn(&Node<'_, '_>) -> bool {
    move |node| node.tag_name().name() == tag
}

/// What the report is read against.
struct Held<'held> {
    product: &'held str,
    levels: &'held BTreeMap<String, String>,
}

impl Held<'_> {
    fn outcome(&self, case: Node<'_, '_>) -> Outcome {
        let name = case.attribute("name").unwrap_or_default();
        let test = Target {
            product: self.product.to_string(),
            level: self.level(case),
            name: name.replace("r#", "").replace("::", "/"),
        };
        let mut children = case.children();
        let failed = children.any(|child| UNPASSED.contains(&child.tag_name().name()));
        Outcome {
            test,
            passed: !failed,
        }
    }

    /// The level of the test target the suite of a case is named after.
    fn level(&self, case: Node<'_, '_>) -> String {
        let mut suites = case.ancestors().filter(named("testsuite"));
        let suite = suites.next().and_then(|suite| suite.attribute("name"));
        let target = suite.and_then(|name| name.rsplit_once("::"));
        let level = target.and_then(|parts| self.levels.get(parts.1));
        level.cloned().unwrap_or_default()
    }
}
