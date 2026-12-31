//! The adapter of Rust: its grammar.

mod arguments;
mod assertions;
mod attributes;
mod bodies;
mod branching;
mod builds;
mod chains;
mod codes;
mod comments;
mod dispatch;
mod doctests;
mod entries;
mod errors;
mod formatting;
mod fragments;
mod gives;
mod handling;
mod imports;
mod io;
mod logic;
mod marks;
mod measures;
mod names;
mod outcomes;
mod owners;
mod parameters;
mod passing;
mod paths;
mod queries;
mod recognition;
mod scopes;
mod shapes;
mod signatures;
mod sites;
mod swallowing;
mod sweep;
mod syntax;
mod tokens;
mod type_tests;
mod variants;
mod wiring;
mod written;

use crate::checks::application::parser::Parser;
use crate::checks::domain::product::Facts;
use crate::checks::domain::shared::ReadError;

pub struct Rust;

impl Parser for Rust {
    fn facts(&self, text: &str) -> Result<Facts, ReadError> {
        syntax::facts(text)
    }
}
