//! The lines of `exceptions` a change did not add.

use super::check_agents::Compared;

/// Without a base to read, every line counts as added by the change.
pub fn standing(compared: Compared<'_>) -> Vec<String> {
    let Compared { changes, asked } = compared;
    let base = asked.base.as_deref();
    let lines = base.and_then(|base| changes.standing(base).ok());
    lines.unwrap_or_default()
}
