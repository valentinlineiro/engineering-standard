//! A failure as its message, so that a test compares it.

use gate::checks::domain::shared::ReadError;

pub fn told<Value>(outcome: Result<Value, ReadError>) -> Result<Value, String> {
    outcome.map_err(|error| error.message)
}
