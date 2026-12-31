use super::Mark;

#[derive(Default)]
pub struct Types {
    /// The types declared and the blocks that add to them.
    pub parts: Vec<Part>,
    pub interfaces: Vec<Interface>,
    pub builds: Builds,
    pub raising: Raising,
}

#[derive(Default)]
pub struct Builds {
    /// The names that may build a value, those of a type building itself apart.
    pub built: Vec<Mark>,
    /// The functions of no type, those that change their receiver and the
    /// mutable statics.
    pub loose: Vec<Mark>,
    /// The control flow that no count of complexity holds.
    pub flow: Vec<Mark>,
    /// The calls a double may not make.
    pub calls: Vec<Mark>,
}

/// What a source raises, and the errors it declares.
#[derive(Default)]
pub struct Raising {
    /// What stops the run without a typed error.
    pub raised: Vec<Mark>,
    /// The untyped errors of public functions.
    pub untyped: Vec<Mark>,
    /// The types public functions fail with.
    pub failing: Vec<Mark>,
    pub coded: Vec<Coded>,
}

/// A type with a `code`, and where the method stands.
pub struct Coded {
    pub name: String,
    pub line: usize,
    pub literal: bool,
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

    pub fn is_tuple(&self) -> bool {
        matches!(self, Kind::Tuple)
    }

    /// A block, whether or not it counts for a type.
    pub fn is_implementation(&self) -> bool {
        matches!(self, Kind::Block | Kind::Apart)
    }

    /// A block that adds to a declared type.
    pub fn adds(&self) -> bool {
        matches!(self, Kind::Block)
    }

    /// The type it is another name for.
    pub fn renamed(&self) -> Option<&str> {
        match self {
            Kind::Renaming(other) => Some(other),
            _ => None,
        }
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
