use super::assess::{Evidence, Line, Status, line};
use super::{Entry, Rule};

/// What is wrong with the pending list itself, in any phase.
pub(super) fn faults(evidence: &Evidence) -> Vec<Line> {
    let entries = evidence.book.pending.iter();
    entries
        .flat_map(|entry| {
            let found = broken((evidence, entry)).into_iter();
            found.map(|detail| line((Status::Fail, &named((evidence, entry)), detail)))
        })
        .collect()
}

pub(super) fn listed<'held>(asked: (&'held [Entry], &str)) -> Option<&'held Entry> {
    let (entries, id) = asked;
    entries.iter().find(|entry| entry.id == id)
}

fn named(asked: (&Evidence, &Entry)) -> Rule {
    let (evidence, entry) = asked;
    let found = evidence.book.rules.iter().find(|rule| rule.id == entry.id);
    found.cloned().unwrap_or_else(|| Rule {
        id: entry.id.clone(),
        class: "-".to_string(),
        phase: "-".to_string(),
    })
}

fn broken(asked: (&Evidence, &Entry)) -> Vec<&'static str> {
    let (evidence, entry) = asked;
    let book = &evidence.book;
    let id = entry.id.as_str();
    let checked = evidence.ran.iter().any(|ran| ran.rules.contains(&id));
    let exists = book.rules.iter().any(|rule| rule.id == id);
    let old = book.base_pending.as_deref();
    let before = old.and_then(|entries| listed((entries, id)));
    let known = book.base_rules.iter().any(|rule| rule.id == id);
    let added = old.is_some() && before.is_none() && known;
    let later = before.is_some_and(|before| entry.until > before.until);
    let far = before.is_none() && entry.until > evidence.window.latest;
    let faults = [
        (checked, "has a check, remove it from pending-rules"),
        (!exists, "listed rule does not exist"),
        (added, "added to pending-rules"),
        (later, "date moved later"),
        (far, "more than 180 days ahead"),
    ];
    let found = faults.into_iter().filter(|fault| fault.0);
    found.map(|fault| fault.1).collect()
}
