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
