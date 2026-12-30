//! JSON keeps the last of two equal keys; a record may not have two.

use serde_json::Deserializer;
use std::collections::HashSet;

/// Whether an object of a valid JSON text names one key twice.
pub(super) fn repeats_a_key(text: &str) -> bool {
    let mut objects: Vec<HashSet<String>> = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(['{', '}', '"']) {
        rest = &rest[at..];
        if rest.starts_with('"') {
            let mut strings = Deserializer::from_str(rest).into_iter::<String>();
            let Some(Ok(string)) = strings.next() else {
                return false;
            };
            rest = &rest[strings.byte_offset()..];
            let is_key = rest.trim_start().starts_with(':');
            let held = objects.last_mut().filter(|_| is_key);
            if held.is_some_and(|keys| !keys.insert(string)) {
                return true;
            }
        } else {
            if rest.starts_with('{') {
                objects.push(HashSet::new());
            } else {
                objects.pop();
            }
            rest = &rest[1..];
        }
    }
    false
}
