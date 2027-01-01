//! A change record as written: one JSON object.

mod fields;
mod keys;
mod object;

use super::markdown::Source;
use crate::checks::domain::change::{Claims, Criterion, Declaration};
pub(super) use fields::{Allowed, strangers};
use fields::{mistyped, unknown};
pub(super) use object::{object, record};
use serde_json::{Value, json};

pub fn declaration(source: Source) -> Declaration {
    match record(&source.text) {
        Ok(record) => read(Read {
            path: source.path,
            record,
        }),
        Err(fault) => unread(Unread {
            path: source.path,
            fault,
        }),
    }
}

struct Read {
    path: String,
    record: Value,
}

fn read(found: Read) -> Declaration {
    let Read { path, record } = found;
    Declaration {
        path,
        faults: faults(&record),
        claims: Claims {
            scope: texts(&record["scope"]),
            decision: has_text(&record["decision"]),
            defect: record["source"]["defect"] == true,
            done: criteria(&record["done"]),
        },
    }
}

/// What an exception to LOOP-5 may not take from a record.
pub(super) fn proof(text: &str) -> Result<Value, String> {
    let record = object(text)?;
    let done = record["done"].as_array().into_iter().flatten();
    let evidence: Vec<&Value> = done.filter_map(|item| item.get("evidence")).collect();
    let replaces = record["replaces"].as_array().cloned();
    Ok(json!([evidence, replaces.unwrap_or_default()]))
}

/// A record nothing of which is taken, and why.
pub(super) struct Unread {
    pub(super) path: String,
    pub(super) fault: String,
}

pub(super) fn unread(found: Unread) -> Declaration {
    let Unread { path, fault } = found;
    Declaration {
        path,
        faults: vec![fault.to_string()],
        claims: Claims::default(),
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

fn criteria(done: &Value) -> Vec<Criterion> {
    let items = done.as_array().into_iter().flatten();
    let criterion = |item: &Value| Criterion {
        text: item["criterion"].as_str().unwrap_or_default().to_string(),
        evidence: item["evidence"].as_str().unwrap_or_default().to_string(),
    };
    items.map(criterion).collect()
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
