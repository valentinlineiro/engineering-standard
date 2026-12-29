#[derive(Clone, Debug, PartialEq)]
pub struct ReadError {
    pub message: String,
}

impl ReadError {
    pub fn code(&self) -> &'static str {
        "DOCS_READ_FAILED"
    }
}

/// What was read, borrowed, or why it could not be.
pub fn borrowed<Held>(read: &Result<Held, ReadError>) -> Result<&Held, ReadError> {
    read.as_ref().map_err(Clone::clone)
}

/// A read error from whatever says why.
pub fn unreadable(cause: impl ToString) -> ReadError {
    ReadError {
        message: cause.to_string(),
    }
}
