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

impl Fault {
    /// The type the only parameter is named by.
    pub fn named(&self) -> Option<&str> {
        match self {
            Fault::Named(name) => Some(name),
            _ => None,
        }
    }

    pub fn said(&self) -> &'static str {
        match self {
            Fault::Boolean => "is a boolean parameter",
            Fault::Optional => "is an optional parameter",
            Fault::Variadic => "is a variadic parameter",
            Fault::Inline => "is a tuple written in the signature",
            Fault::Mutated => "is mutated by the function",
            Fault::Named(_) => "is a tuple behind a name",
        }
    }
}
