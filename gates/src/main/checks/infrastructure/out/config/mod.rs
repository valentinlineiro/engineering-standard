//! The only reader of the environment (CMP-1).

use std::ffi::OsString;

/// Each of these names that the environment gives a value.
pub(super) fn inherited(
    names: &'static [&'static str],
) -> impl Iterator<Item = (&'static str, OsString)> {
    let named = names.iter();
    named.filter_map(|&name| Some((name, std::env::var_os(name)?)))
}
