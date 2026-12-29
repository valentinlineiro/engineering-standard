use crate::checks::domain::secrets::Leak;
use crate::checks::domain::shared::ReadError;

pub trait Scanner {
    /// The secrets of the history and of what is staged.
    fn leaks(&self) -> Result<Vec<Leak>, ReadError>;
}
