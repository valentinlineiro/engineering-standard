const RECORD_DIGITS: usize = 4;

/// Whether the path is a change record: under `changes/` and not a `.md` file.
pub fn is_declaration(path: &str) -> bool {
    path.starts_with("changes/") && !path.ends_with(".md")
}

pub fn is_record(path: &str) -> bool {
    let name = path.strip_prefix("docs/decisions/").unwrap_or_default();
    let digits = name.chars().take_while(char::is_ascii_digit).count();
    digits == RECORD_DIGITS && name[digits..].starts_with('-')
}

pub fn is_fixture(path: &str) -> bool {
    path.starts_with("fixtures/") || path.starts_with("gates/fixtures/")
}

pub fn is_source(path: &str) -> bool {
    let mut folders = path.split('/');
    !is_fixture(path) && folders.any(|folder| folder == "src")
}

/// A marker that starts a folder of a path, and the folder of the product before it.
pub fn rooted<'held>(path: &'held str) -> impl Fn(&str) -> Option<(&'held str, &'held str)> {
    move |marker| {
        let found = path.match_indices(marker);
        let mut split = found.map(|(at, _)| (&path[..at], &path[at + marker.len()..]));
        split.find(|(root, _)| root.is_empty() || root.ends_with('/'))
    }
}

/// The product of a test file and the path of the file under its tests.
pub fn tested(path: &str) -> Option<(&str, &str)> {
    rooted(path)("src/test/").filter(|_| !is_fixture(path))
}

/// A path and the entries that may cover it, a folder ending in `/`.
pub struct Listing<'held> {
    pub path: &'held str,
    pub entries: &'held [&'held str],
}

pub fn is_listed(asked: Listing<'_>) -> bool {
    let Listing { path, entries } = asked;
    entries.iter().any(|listed| {
        let inside = listed.ends_with('/') && path.starts_with(listed);
        inside || path == *listed
    })
}
