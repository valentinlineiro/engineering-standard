//! The JUnit report of a test run.

use crate::checks::domain::change::{Outcome, Target};
use crate::checks::domain::shared::{ReadError, unreadable};
use roxmltree::{Document, Node};
use std::collections::BTreeMap;

/// A report, the product whose tests it tells of and where each of its test
/// targets has its root.
pub struct Report<'held> {
    pub product: &'held str,
    pub xml: &'held str,
    pub roots: &'held BTreeMap<String, Root>,
}

/// The level of a test target and the module of its root file, which the names
/// of its tests leave out.
pub struct Root {
    pub level: String,
    pub module: String,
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
        roots,
    } = report;
    let held = Held { product, roots };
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
    roots: &'held BTreeMap<String, Root>,
}

impl Held<'_> {
    fn outcome(&self, case: Node<'_, '_>) -> Outcome {
        let name = case.attribute("name").unwrap_or_default();
        let name = name.replace("r#", "").replace("::", "/");
        let root = self.root(case);
        let module = root.map_or("", |root| root.module.as_str());
        let parts = [module, &name].into_iter();
        let parts: Vec<&str> = parts.filter(|part| !part.is_empty()).collect();
        let test = Target {
            product: self.product.to_string(),
            level: root.map_or_else(String::new, |root| root.level.clone()),
            name: parts.join("/"),
        };
        let mut children = case.children();
        let failed = children.any(|child| UNPASSED.contains(&child.tag_name().name()));
        Outcome {
            test,
            passed: !failed,
            caught: case.children().any(|child| is_caught(&child)),
        }
    }

    /// The root of the test target the suite of a case is named after.
    fn root(&self, case: Node<'_, '_>) -> Option<&Root> {
        let mut suites = case.ancestors().filter(named("testsuite"));
        let suite = suites.next().and_then(|suite| suite.attribute("name"));
        let target = suite.and_then(|name| name.rsplit_once("::"));
        target.and_then(|parts| self.roots.get(parts.1))
    }
}

/// A failure that an assert macro told, or a panic raised in production code.
fn is_caught(child: &Node<'_, '_>) -> bool {
    let said = [child.attribute("message"), child.text()];
    let mut lines = said.into_iter().flatten().flat_map(str::lines);
    named("failure")(child) && lines.any(|line| is_assertion(line) || is_raised(line))
}

fn is_assertion(line: &str) -> bool {
    line.starts_with("assertion ")
}

/// A panic names where it was raised; the path of a dependency is absolute.
fn is_raised(line: &str) -> bool {
    let at = line.split_once("panicked at ").map_or("", |parts| parts.1);
    let within = format!("/{at}");
    let own = !at.starts_with('/') && !within.contains("/src/test/");
    own && within.contains("/src/main/")
}
