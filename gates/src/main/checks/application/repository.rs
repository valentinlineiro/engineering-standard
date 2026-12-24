use crate::checks::domain::snapshot::{ReadError, Snapshot};

pub trait Repository {
    fn snapshot(&self) -> Result<Snapshot, ReadError>;
}
