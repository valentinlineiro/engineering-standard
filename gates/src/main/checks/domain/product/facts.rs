use super::{Branching, Comment, Measured, Parameter, Types, Wiring};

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
    pub branching: Branching,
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

impl Facts {
    pub fn wiring(&self) -> &Wiring {
        &self.declared.wiring
    }

    pub fn types(&self) -> &Types {
        &self.declared.types
    }

    pub fn shape(&self) -> &Shape {
        &self.form.shape
    }

    pub fn measured(&self) -> &Measured {
        &self.form.measured
    }

    pub fn branching(&self) -> &Branching {
        &self.form.branching
    }
}

impl Role {
    pub fn is_index(self) -> bool {
        self == Role::Index
    }

    pub fn is_grouping(self) -> bool {
        self == Role::Grouping
    }
}
