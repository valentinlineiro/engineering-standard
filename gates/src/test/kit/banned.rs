//! What the tests of the banned paths and of the comments share.

use crate::checks::domain::product::product;
use gate::checks::domain::product::{bans, comments};
use gate::checks::domain::shared::Violation;

pub const DOMAIN: &str = "src/main/a/domain/b.rs";
pub const TEST: &str = "src/test/unit/a.rs";

pub struct Written<'held> {
    pub path: &'held str,
    pub text: &'held str,
}

/// The rule of each banned path of a unit at this path with this text.
pub fn banned(found: Written<'_>) -> Vec<&'static str> {
    rules(bans(&product(&[(found.path, found.text)])).violations)
}

/// The rule of each faulty comment of a production unit with this text.
pub fn commented(text: &str) -> Vec<&'static str> {
    rules(comments(&product(&[(DOMAIN, text)])).violations)
}

fn rules(found: Vec<Violation>) -> Vec<&'static str> {
    found.into_iter().map(|violation| violation.rule).collect()
}
