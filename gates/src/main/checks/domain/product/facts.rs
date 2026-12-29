use super::{Comment, Measured, Wiring};

/// What the adapter of a language reads in the source of a unit.
#[derive(Default)]
pub struct Facts {
    pub declared: Declared,
    pub marks: Marks,
    pub tests: Tests,
    pub form: Form,
}

/// How the source is written.
#[derive(Default)]
pub struct Form {
    pub shape: Shape,
    pub measured: Measured,
    pub comments: Vec<Comment>,
}

#[derive(Default)]
pub struct Declared {
    /// Every name the source declares.
    pub names: Vec<Name>,
    pub types: Types,
    /// The parameters that may break PAR-1.
    pub parameters: Vec<Parameter>,
    pub wiring: Wiring,
}

#[derive(Default)]
pub struct Types {
    /// The types declared and the blocks that add to them.
    pub parts: Vec<Part>,
    pub interfaces: Vec<Interface>,
}

pub struct Parameter {
    pub line: usize,
    pub text: String,
    pub fault: Fault,
    /// The interface whose implementation holds the signature.
    pub imposed: Option<String>,
}

#[derive(Debug, PartialEq)]
pub enum Fault {
    Boolean,
    Optional,
    Variadic,
    Inline,
    Mutated,
    /// The only parameter, of this named type: a tuple if that is what it names.
    Named(String),
}

/// A declaration of a type, or an implementation block for one.
pub struct Part {
    pub name: String,
    pub place: Place,
    pub kind: Kind,
    pub weight: Weight,
}

/// Where a part stands: its line, and the modules, functions and conditions
/// around it.
pub struct Place {
    pub line: usize,
    pub scope: String,
}

#[derive(PartialEq)]
pub enum Kind {
    /// An implementation block.
    Block,
    /// A block that counts for no declared type.
    Apart,
    /// The declaration of a type.
    Type,
    /// A type that is a tuple behind a name: an alias or a tuple struct.
    Tuple,
    /// Another name for the named type.
    Renaming(String),
}

impl Kind {
    pub fn declares(&self) -> bool {
        matches!(self, Kind::Type | Kind::Tuple)
    }
}

#[derive(Clone, Copy, Default)]
pub struct Weight {
    pub fields: usize,
    /// Public methods, those of an implemented interface included.
    pub methods: usize,
    pub lines: usize,
}

pub struct Interface {
    pub name: String,
    pub line: usize,
    pub methods: usize,
}

#[derive(Default)]
pub struct Marks {
    /// What disables or relaxes a check.
    pub suppressions: Vec<Mark>,
    /// What skips a test or leaves it for later.
    pub skips: Vec<Mark>,
    /// Numbers other than -1, 0 and 1 outside a named constant.
    pub literals: Vec<Mark>,
    /// Control flow in a test body, and state a module keeps and changes.
    pub logic: Vec<Mark>,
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
    /// The files it takes code from by path, empty when the path is not written.
    pub pulls: Vec<String>,
}

#[derive(Default)]
pub struct Tests {
    /// One per test, empty when it has no name.
    pub titles: Vec<String>,
    /// The titles that parameterised tests give their cases.
    pub cases: Vec<String>,
    /// A test attribute imported under another name.
    pub aliased: bool,
    /// An example in the documentation that the test runner runs.
    pub documented: bool,
}
