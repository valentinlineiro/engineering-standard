//! A change record as written: one JSON object.

mod fields;
mod keys;

use super::markdown::Source;
use crate::checks::domain::change::Declaration;
use fields::{mistyped, unknown};
use keys::repeats_a_key;
use serde_json::Value;

pub fn declaration(source: Source) -> Declaration {
    let record: Value = serde_json::from_str(&source.text).unwrap_or_default();
    if !record.is_object() {
        return unread(Unread {
            path: source.path,
            fault: "not a JSON object",
        });
    }
    if repeats_a_key(&source.text) {
        return unread(Unread {
            path: source.path,
            fault: "a key is repeated",
        });
    }
    Declaration {
        path: source.path,
        faults: faults(&record),
        scope: texts(&record["scope"]),
        decision: has_text(&record["decision"]),
    }
}

/// A record nothing of which is taken, and why.
pub(super) struct Unread {
    pub(super) path: String,
    pub(super) fault: &'static str,
}

pub(super) fn unread(found: Unread) -> Declaration {
    let Unread { path, fault } = found;
    Declaration {
        path,
        faults: vec![fault.to_string()],
        scope: Vec::new(),
        decision: false,
    }
}

fn faults(record: &Value) -> Vec<String> {
    let mut found = unknown(record);
    found.extend(mistyped(record));
    let required = [
        ("no source", has_text(&record["source"]["ref"])),
        ("no asked", has_text(&record["asked"])),
        ("no done criterion", states_done(&record["done"])),
        ("no scope", states_scope(&record["scope"])),
    ];
    let missing = required.into_iter().filter(|field| !field.1);
    found.extend(missing.map(|field| field.0.to_string()));
    found
}

fn has_text(value: &Value) -> bool {
    value.as_str().is_some_and(|text| !text.trim().is_empty())
}

fn texts(value: &Value) -> Vec<String> {
    let items = value.as_array().into_iter().flatten();
    let texts = items.filter_map(Value::as_str);
    texts.map(str::to_string).collect()
}

fn states_done(done: &Value) -> bool {
    let items = done.as_array();
    items.is_some_and(|items| {
        !items.is_empty() && items.iter().all(|item| has_text(&item["criterion"]))
    })
}

fn states_scope(scope: &Value) -> bool {
    let items = scope.as_array();
    items.is_some_and(|items| !items.is_empty() && items.iter().all(has_text))
}
