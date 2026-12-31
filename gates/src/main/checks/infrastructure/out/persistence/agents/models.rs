//! Which of Claude's model ids are snapshots and which are aliases.

use super::source::Claim;
use crate::checks::domain::agents::{Form, Named};

const FAMILY_PREFIX: &str = "claude-";
const LONG_CONTEXT: &str = "[1m]";
const DATE_LENGTH: usize = 8;
const CENTURY: &str = "20";
/// A longer number is not a generation.
const GENERATION_LENGTH: usize = 2;
/// From this generation on an id with no date is a snapshot.
const FIRST_DATELESS: (u32, u32) = (4, 6);

pub fn is_snapshot(model: &str) -> bool {
    let id = model.strip_suffix(LONG_CONTEXT).unwrap_or(model);
    let Some(rest) = id.strip_prefix(FAMILY_PREFIX) else {
        return false;
    };
    let parts: Vec<&str> = rest.split('-').collect();
    let last = parts.last().copied().unwrap_or_default();
    is_date(last) || generation(&parts).is_some_and(|found| found >= FIRST_DATELESS)
}

fn is_date(part: &str) -> bool {
    part.len() == DATE_LENGTH && part.starts_with(CENTURY) && number(part).is_some()
}

/// Digits only: `parse` alone also takes a sign.
fn number(part: &str) -> Option<u32> {
    let digits = part.bytes().all(|byte| byte.is_ascii_digit());
    part.parse().ok().filter(|_| digits)
}

/// `<family>-<major>` or `<family>-<major>-<minor>`, the family a word.
fn generation(parts: &[&str]) -> Option<(u32, u32)> {
    let family = parts.first()?;
    if !family.bytes().all(|byte| byte.is_ascii_alphabetic()) {
        return None;
    }
    let short = |part: &&str| number(part).filter(|_| part.len() <= GENERATION_LENGTH);
    match parts {
        [_, major] => Some((short(major)?, 0)),
        [_, major, minor] => Some((short(major)?, short(minor)?)),
        _ => None,
    }
}

/// How a file names a model.
pub(super) struct Model<'held> {
    pub path: &'held str,
    pub id: &'held str,
}

pub(super) fn named(model: Model<'_>) -> Named {
    let Model { path, id } = model;
    Named {
        path: path.to_string(),
        identifier: id.to_string(),
        form: form(id),
    }
}

/// An alias cannot be fixed.
fn form(id: &str) -> Form {
    if is_snapshot(id) {
        Form::Snapshot
    } else {
        Form::Unfixable
    }
}

/// A model as a file names it.
pub(super) fn claim(id: &str) -> Claim {
    Claim {
        identifier: id.to_string(),
        form: form(id),
    }
}

/// Whether an environment variable chooses a model of the harness.
pub(super) fn is_model_setting(name: &str) -> bool {
    let is_of_the_harness = name.starts_with("ANTHROPIC_") || name.starts_with("CLAUDE_");
    is_of_the_harness && name.ends_with("MODEL")
}
