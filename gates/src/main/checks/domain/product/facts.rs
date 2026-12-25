/// What the adapter of a language reads in the source of a unit.
#[derive(Default)]
pub struct Facts {
    /// Every name the source declares.
    pub names: Vec<Name>,
    /// What disables or relaxes a check.
    pub suppressions: Vec<Mark>,
    /// What skips a test or leaves it for later.
    pub skips: Vec<Mark>,
    /// Numbers other than -1, 0 and 1 outside a named constant.
    pub literals: Vec<Mark>,
    /// The titles that parameterised tests give their cases.
    pub cases: Vec<String>,
    pub shape: Shape,
    pub tests: Tests,
    /// The files it takes code from by path, empty when the path is not written.
    pub pulls: Vec<String>,
}

pub struct Mark {
    pub line: usize,
    pub text: String,
}

pub struct Name {
    pub text: String,
    pub line: usize,
    pub role: Role,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Role {
    /// A loop index, or a parameter of a one-expression closure.
    Index,
    /// A module or a type.
    Grouping,
    Other,
}

#[derive(Default)]
pub struct Shape {
    /// Nothing but module, import and type declarations.
    pub declares_only: bool,
    pub silences_formatter: bool,
    pub broken: bool,
}

#[derive(Default)]
pub struct Tests {
    /// One per test, empty when it has no name.
    pub titles: Vec<String>,
    /// A test attribute imported under another name.
    pub aliased: bool,
    /// An example in the documentation that the test runner runs.
    pub documented: bool,
}
