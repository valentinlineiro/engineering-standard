//! JSON keeps the last of two equal keys; a record may not have two.

use serde_json::Deserializer;
use std::collections::HashSet;

/// Whether an object of a valid JSON text names one key twice.
pub(in super::super) fn repeats_a_key(text: &str) -> bool {
    let mut objects = Objects(Vec::new());
    let mut rest = text;
    while let Some(at) = rest.find(['{', '}', '"']) {
        let Some(left) = objects.after(&rest[at..]) else {
            return true;
        };
        rest = left;
    }
    false
}

/// The keys of each object still open, the innermost last.
struct Objects(Vec<HashSet<String>>);

impl Objects {
    /// What follows the brace or string the text starts with, or nothing when
    /// it is a key written twice.
    fn after<'held>(&mut self, text: &'held str) -> Option<&'held str> {
        if text.starts_with('"') {
            return self.after_string(text);
        }
        if text.starts_with('{') {
            self.0.push(HashSet::new());
        } else {
            self.0.pop();
        }
        Some(&text[1..])
    }

    fn after_string<'held>(&mut self, text: &'held str) -> Option<&'held str> {
        let mut strings = Deserializer::from_str(text).into_iter::<String>();
        let string = strings.next().and_then(Result::ok).unwrap_or_default();
        let rest = &text[strings.byte_offset().max(1)..];
        let is_key = rest.trim_start().starts_with(':');
        let held = self.0.last_mut().filter(|_| is_key);
        let repeated = held.is_some_and(|keys| !keys.insert(string));
        (!repeated).then_some(rest)
    }
}
