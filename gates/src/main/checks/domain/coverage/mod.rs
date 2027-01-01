pub mod assess;
pub mod groups;
mod pending;
pub mod proving;
mod verdict;

#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub id: String,
    pub class: String,
    pub phase: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub until: String,
}

/// The rules and the pending list of a change and of its base.
#[derive(Debug, PartialEq)]
pub struct Book {
    pub rules: Vec<Rule>,
    pub base_rules: Vec<Rule>,
    pub pending: Vec<Entry>,
    pub base_pending: Option<Vec<Entry>>,
}

pub const PHASES: [&str; 7] = ["hook", "pr", "main", "rc", "release", "ship", "nightly"];

pub use assess::Phased;
