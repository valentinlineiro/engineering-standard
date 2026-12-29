//! The exception rules when the file of exceptions cannot be read.

use super::apply::RULES;
use crate::checks::domain::coverage::assess::Ran;
use crate::checks::domain::shared::ReadError;

pub(super) struct Unexcepted {
    pub(super) ran: Vec<Ran>,
    pub(super) error: ReadError,
}

/// The exception rules cannot be judged without the file.
pub(super) fn unexcepted(asked: Unexcepted) -> Vec<Ran> {
    let Unexcepted { ran, error } = asked;
    let unknown = RULES.map(|rules| {
        let error = &error;
        unread(Unread { rules, error })
    });
    ran.into_iter().chain(unknown).collect()
}

struct Unread<'held> {
    rules: &'static [&'static str],
    error: &'held ReadError,
}

fn unread(asked: Unread<'_>) -> Ran {
    let Unread { rules, error } = asked;
    Ran {
        rules,
        outcome: Err(error.clone()),
    }
}
