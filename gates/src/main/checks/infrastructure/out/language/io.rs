//! The paths that do I/O or are banned, by the lists of the adapter.

const IO: &str = include_str!("../../../../../../../adapters/rust/io-paths");
/// The list of each rule that bans a path.
const BANS: [(&str, &str); 6] = [
    (
        "ERR-1",
        include_str!("../../../../../../../adapters/rust/catch-all-error-paths"),
    ),
    (
        "CMP-1",
        include_str!("../../../../../../../adapters/rust/environment-paths"),
    ),
    (
        "ARC-1",
        include_str!("../../../../../../../adapters/rust/nondeterministic-paths"),
    ),
    (
        "NUL-1",
        include_str!("../../../../../../../adapters/rust/null-paths"),
    ),
    (
        "TST-4",
        include_str!("../../../../../../../adapters/rust/mock-paths"),
    ),
    (
        "TST-5",
        include_str!("../../../../../../../adapters/rust/wait-paths"),
    ),
];

pub(super) fn does_io(path: &str) -> bool {
    is_listed(Listed { path, list: IO })
}

/// The rules that ban the path.
pub(super) fn banning(path: &str) -> impl Iterator<Item = &'static str> {
    let banning = BANS
        .iter()
        .filter(move |(_, list)| is_listed(Listed { path, list }));
    banning.map(|(rule, _)| *rule)
}

struct Listed<'held> {
    path: &'held str,
    list: &'held str,
}

fn is_listed(asked: Listed<'_>) -> bool {
    let Listed { path, list } = asked;
    let listed = list.lines().filter(|line| !line.starts_with('#'));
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
    found.any(|under| under)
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
