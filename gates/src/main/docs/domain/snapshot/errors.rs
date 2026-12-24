#[derive(Clone, Debug, PartialEq)]
pub struct ReadError {
    pub message: String,
}

impl ReadError {
    pub fn code(&self) -> &'static str {
        "DOCS_READ_FAILED"
    }
}
