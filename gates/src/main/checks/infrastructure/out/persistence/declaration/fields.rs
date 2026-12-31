//! The fields a record may hold and what each one holds.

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

pub(in super::super) struct Allowed<'held> {
    pub(in super::super) value: &'held Value,
    pub(in super::super) names: &'held [&'held str],
}

pub(in super::super) fn strangers(allowed: Allowed<'_>) -> impl Iterator<Item = String> {
    let Allowed { value, names } = allowed;
    let keys = value
        .as_object()
        .into_iter()
        .flat_map(|object| object.keys());
    let strange = keys.filter(move |key| !names.contains(&key.as_str()));
    strange.map(|key| format!("unknown field {key}"))
}

/// A field that is not listed, so that a misspelt one is not silently absent.
pub(super) fn unknown(record: &Value) -> Vec<String> {
    let top = strangers(Allowed {
        value: record,
        names: &FIELDS,
    });
    let source = strangers(Allowed {
        value: &record["source"],
        names: &SOURCE,
    });
    let done = criteria(record).flat_map(|value| {
        let names = &CRITERION;
        strangers(Allowed { value, names })
    });
    top.chain(source).chain(done).collect()
}

/// A field that is there and does not hold what its name says.
pub(super) fn mistyped(record: &Value) -> Vec<String> {
    let defect = record["source"].get("defect");
    let mut found = Vec::new();
    if defect.is_some_and(|mark| !mark.is_boolean()) {
        found.push("defect is not true or false".to_string());
    }
    let texts = ["lesson", "decision"].into_iter();
    let wrong = texts.filter(|name| record.get(name).is_some_and(|value| !value.is_string()));
    found.extend(wrong.map(|name| format!("{name} is not text")));
    let lists = ["dependencies", "replaces"].into_iter();
    let wrong = lists.filter(|name| record.get(name).is_some_and(|value| !is_list(value)));
    found.extend(wrong.map(|name| format!("{name} is not a list of text")));
    if criteria(record).any(|item| item.get("evidence").is_some_and(|value| !value.is_string())) {
        found.push("evidence is not text".to_string());
    }
    found
}

fn is_list(value: &Value) -> bool {
    let items = value.as_array();
    items.is_some_and(|items| items.iter().all(Value::is_string))
}

fn criteria(record: &Value) -> impl Iterator<Item = &Value> {
    record["done"].as_array().into_iter().flatten()
}
