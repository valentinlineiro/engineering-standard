//! A change record as written: one JSON object.

use super::markdown::Source;
use crate::checks::domain::change::Declaration;
use serde_json::Value;

const FIELDS: [&str; 8] = [
    "source",
    "asked",
    "done",
    "scope",
    "dependencies",
    "replaces",
    "lesson",
    "decision",
];
const SOURCE: [&str; 2] = ["ref", "defect"];
const CRITERION: [&str; 2] = ["criterion", "evidence"];

pub fn declaration(source: Source) -> Declaration {
    let record: Value = serde_json::from_str(&source.text).unwrap_or_default();
    let faults = if record.is_object() {
        faults(&record)
    } else {
        vec!["not a JSON object".to_string()]
    };
    Declaration {
        path: source.path,
        faults,
        scope: texts(&record["scope"]),
        decision: has_text(&record["decision"]),
    }
}

fn faults(record: &Value) -> Vec<String> {
    let mut found = unknown(record);
    let defect = record["source"].get("defect");
    if defect.is_some_and(|mark| !mark.is_boolean()) {
        found.push("defect is not true or false".to_string());
    }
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

struct Allowed<'held> {
    value: &'held Value,
    names: &'held [&'held str],
}

fn strangers(allowed: Allowed<'_>) -> impl Iterator<Item = String> {
    let Allowed { value, names } = allowed;
    let keys = value
        .as_object()
        .into_iter()
        .flat_map(|object| object.keys());
    let strange = keys.filter(move |key| !names.contains(&key.as_str()));
    strange.map(|key| format!("unknown field {key}"))
}

/// A field that is not listed, so that a misspelt one is not silently absent.
fn unknown(record: &Value) -> Vec<String> {
    let top = strangers(Allowed {
        value: record,
        names: &FIELDS,
    });
    let source = strangers(Allowed {
        value: &record["source"],
        names: &SOURCE,
    });
    let done = record["done"].as_array().into_iter().flatten();
    let criteria = done.flat_map(|value| {
        let names = &CRITERION;
        strangers(Allowed { value, names })
    });
    top.chain(source).chain(criteria).collect()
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
