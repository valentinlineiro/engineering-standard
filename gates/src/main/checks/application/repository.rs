use crate::checks::domain::contents::Tracked;
use crate::checks::domain::snapshot::{ReadError, Snapshot};

pub trait Repository {
    fn snapshot(&self) -> Result<Snapshot, ReadError>;
    fn tracked(&self) -> Result<Vec<Tracked>, ReadError>;
}
