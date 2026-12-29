//! What the standard library fails with, read as a read error: `?` is enough.

use crate::checks::domain::shared::{ReadError, unreadable};
use std::string::FromUtf8Error;

impl From<std::io::Error> for ReadError {
    fn from(error: std::io::Error) -> Self {
        unreadable(error)
    }
}

impl From<FromUtf8Error> for ReadError {
    fn from(error: FromUtf8Error) -> Self {
        unreadable(error)
    }
}
