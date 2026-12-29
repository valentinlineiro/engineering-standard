use crate::checks::domain::shared::ReadError;

const OPENING: &str = "prefilter = '''\n";
const CLOSING: &str = "\n'''\n";
const TABLE: &str = "\n[";

/// The configuration without its list of paths that are never scanned.
pub fn open(shown: &str) -> Result<String, ReadError> {
    let top = shown.split_once(OPENING);
    let top = top.filter(|(head, _)| !head.contains(TABLE));
    let parts = top.and_then(|(head, rest)| {
        let after = rest.split_once(CLOSING)?.1;
        Some(format!("{head}{after}"))
    });
    parts.ok_or_else(|| ReadError {
        message: "no prefilter to remove".to_string(),
    })
}
