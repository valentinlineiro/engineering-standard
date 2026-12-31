use super::Mark;

/// What a unit declares and passes around.
#[derive(Default)]
pub struct Wiring {
    pub offered: Offered,
    pub implementations: Vec<Implementation>,
    pub reach: Reach,
    /// What each test names in its body.
    pub tests: Vec<Uses>,
}

#[derive(Default)]
pub struct Offered {
    /// The public types with callable members.
    pub contracts: Vec<Mark>,
    /// The types and functions at the top of the unit.
    pub exports: Vec<String>,
    /// The functions callable from outside, constructors left out.
    pub entries: Vec<Entry>,
    /// The line of each function with a body.
    pub bodies: Vec<usize>,
}

pub struct Entry {
    pub name: String,
    /// The trait whose implementation holds it.
    pub contract: Option<String>,
}

pub struct Implementation {
    pub contract: String,
    pub adapter: String,
    pub line: usize,
}

pub struct Uses {
    pub title: String,
    pub named: Vec<String>,
    /// Whether the body is `expected`, `result` and one equality of both.
    pub shaped: bool,
    /// Whether an assertion is written in it or an attribute expects its outcome.
    pub asserts: bool,
}

/// What a unit reaches.
#[derive(Default)]
pub struct Reach {
    /// The names inside the arguments of calls, and behind the names there.
    pub passed: Vec<Mark>,
    /// Every path it names, `a::b::c`.
    pub paths: Vec<String>,
    /// The line of the first path that does I/O.
    pub io: Option<usize>,
    /// The paths it names that a rule bans.
    pub banned: Vec<Banned>,
}

pub struct Banned {
    pub rule: &'static str,
    pub mark: Mark,
}
