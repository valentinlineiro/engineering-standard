use gate::checks::application::repository::Repository;
use gate::checks::domain::contents::Tracked;
use gate::checks::domain::snapshot::{Parts, ReadError, Snapshot};

pub struct UnreadableRepository;

impl Repository for UnreadableRepository {
    fn snapshot(&self) -> Result<Snapshot, ReadError> {
        Err(ReadError {
            message: "boom".to_string(),
        })
    }

    fn tracked(&self) -> Result<Vec<Tracked>, ReadError> {
        Err(ReadError {
            message: "boom".to_string(),
        })
    }

    fn exceptions(&self) -> Result<Vec<String>, ReadError> {
        Err(ReadError {
            message: "boom".to_string(),
        })
    }
}

pub struct EmptyRepository;

impl Repository for EmptyRepository {
    fn snapshot(&self) -> Result<Snapshot, ReadError> {
        Ok(Snapshot::new(Parts {
            documents: Vec::new(),
            paths: Vec::new(),
            journeys: Vec::new(),
        }))
    }

    fn tracked(&self) -> Result<Vec<Tracked>, ReadError> {
        Ok(Vec::new())
    }

    fn exceptions(&self) -> Result<Vec<String>, ReadError> {
        Ok(Vec::new())
    }
}

/// A repository holding only these lines of `exceptions`.
pub struct LinedRepository(pub Vec<String>);

impl Repository for LinedRepository {
    fn snapshot(&self) -> Result<Snapshot, ReadError> {
        Ok(Snapshot::new(Parts {
            documents: Vec::new(),
            paths: Vec::new(),
            journeys: Vec::new(),
        }))
    }

    fn tracked(&self) -> Result<Vec<Tracked>, ReadError> {
        Ok(Vec::new())
    }

    fn exceptions(&self) -> Result<Vec<String>, ReadError> {
        Ok(self.0.clone())
    }
}
