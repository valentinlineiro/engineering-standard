#[derive(Clone, Debug, PartialEq)]
pub struct ReadError {
    pub message: String,
}

impl ReadError {
    pub fn code(&self) -> &'static str {
        "DOCS_READ_FAILED"
    }
}

/// A read error from whatever says why.
pub fn unreadable(cause: impl ToString) -> ReadError {
    ReadError {
        message: cause.to_string(),
    }
}
