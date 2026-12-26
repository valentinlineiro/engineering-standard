//! The paths that do I/O, by the list of the adapter.

const IO: &str = include_str!("../../../../../../../adapters/rust/io-paths");
pub(super) fn does_io(path: &str) -> bool {
    let listed = IO.lines().filter(|line| !line.starts_with('#'));
    let glob = path.strip_suffix("::*");
    let path = glob.unwrap_or(path);
    let mut found = listed.map(|line| {
        let under = Under { path, line };
        let above = glob.map(|path| Under {
            path: line,
            line: path,
        });
        is_under(under) || above.is_some_and(is_under)
    });
    found.any(|io| io)
}

struct Under<'held> {
    path: &'held str,
    line: &'held str,
}

/// Whether the path is the line or something under it.
fn is_under(found: Under<'_>) -> bool {
    let Under { path, line } = found;
    let rest = path.strip_prefix(line);
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
}
