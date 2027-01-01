//! The only reader of the environment (CMP-1).

use std::ffi::OsString;

/// Each of these names that the environment gives a value.
pub(super) fn inherited(
    names: &'static [&'static str],
) -> impl Iterator<Item = (&'static str, OsString)> {
    let named = names.iter();
    named.filter_map(|&name| Some((name, std::env::var_os(name)?)))
}

/// Each name that the environment gives a value and that starts with the prefix.
pub(super) fn prefixed(prefix: &'static str) -> impl Iterator<Item = OsString> {
    let names = std::env::vars_os().map(|variable| variable.0);
    names.filter(move |name| name.to_string_lossy().starts_with(prefix))
}
