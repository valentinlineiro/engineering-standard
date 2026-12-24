const RECORD_DIGITS: usize = 4;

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
