/// What the adapter of a language reads in the source of a unit.
#[derive(Default)]
pub struct Facts {
    pub shape: Shape,
    pub tests: Tests,
    /// The files it takes code from by path, empty when the path is not written.
    pub pulls: Vec<String>,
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
