use super::Mark;
use std::collections::BTreeSet;

/// How the source couples and branches.
#[derive(Default)]
pub struct Branching {
    /// The chains that read through too many fields.
    pub chains: Vec<Mark>,
    pub branches: Vec<Branch>,
    /// Each variant of an enumeration declared here, `Kind::One`.
    pub variants: Vec<String>,
    /// The functions that handle an error and do more.
    pub handling: Handling,
}

pub struct Branch {
    pub line: usize,
    pub on: On,
}

/// What a branch looks at.
pub enum On {
    /// The variants it names, outside the methods of their enumeration.
    Variants(Vec<String>),
    /// The type of a value at run time.
    Type,
}

impl On {
    /// What is wrong with it, given the variants the repo declares.
    pub fn fault(&self, own: &BTreeSet<&str>) -> Option<String> {
        match self {
            On::Type => Some("tests the type of a value at run time".to_string()),
            On::Variants(named) => {
                let mut named = named.iter();
                let variant = named.find(|named| own.contains(named.as_str()))?;
                Some(format!("branches on `{variant}` outside its own methods"))
            }
        }
    }
}

/// How errors are handled.
#[derive(Default)]
pub struct Handling {
    /// The functions that handle an error and do more.
    pub crowded: Vec<Mark>,
    /// The places that drop an error.
    pub swallowed: Vec<Mark>,
    /// The places that format an error.
    pub formatted: Vec<Mark>,
}
