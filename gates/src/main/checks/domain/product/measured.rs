//! What CC-1 measures in the source of a unit.

#[derive(Default)]
pub struct Measured {
    pub functions: Vec<Function>,
    pub tokens: Vec<Token>,
}

pub struct Token {
    pub text: String,
    pub line: usize,
}

/// A named function or a closure, or constructs that stand in neither.
pub struct Function {
    pub line: usize,
    /// None for a closure.
    pub name: Option<String>,
    pub size: Size,
    pub imposer: Option<Imposer>,
}

pub struct Size {
    /// Every line from the signature to the end.
    pub lines: usize,
    pub complexity: usize,
    /// How deep its control constructs nest, those of its closures included.
    pub nesting: usize,
    /// The receiver is not one.
    pub parameters: usize,
}

/// What may impose a signature from outside the repo.
pub enum Imposer {
    /// The trait whose implementation holds the method.
    Trait(String),
    /// What the closure is given to.
    Callee(String),
}
