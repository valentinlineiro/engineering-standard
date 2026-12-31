//! What a failure answers on the command line.

use super::mapper::{NOT_ASSESSED, Outcome};
use crate::checks::domain::shared::ReadError;

pub fn unassessed(error: ReadError) -> Outcome {
    Outcome {
        status: NOT_ASSESSED,
        lines: vec![format!("{}: {}", error.code(), error.message)],
    }
}

pub struct Answered {
    pub written: std::io::Result<()>,
    pub status: u8,
}

/// The status of an answer, not assessed when it cannot be written.
pub fn answered(answer: Answered) -> u8 {
    match answer.written {
        Ok(()) => answer.status,
        Err(fault) => {
            eprintln!("the answer cannot be written: {fault}");
            NOT_ASSESSED
        }
    }
}
