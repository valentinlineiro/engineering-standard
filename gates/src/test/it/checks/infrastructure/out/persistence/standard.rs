use crate::scratch::history;
use gate::checks::application::rulebook::{Asked, Rulebook};
use gate::checks::infrastructure::out::persistence::GitStandard;

fn asked() -> Asked {
    Asked {
        phase: "pr".to_string(),
        triggered: None,
        base: Some("base".to_string()),
    }
}

#[test]
fn shouldFailWhenRepositoryHasNoRules() {
    let expected = Some("no rules under constitution/".to_string());
    let result = GitStandard::new(history("DOC-5.pass"))
        .book(&asked())
        .err()
        .map(|error| error.message);
    assert_eq!(result, expected);
}

#[test]
fn shouldReadBaseAndHeadWhenBaseIsGiven() {
    let expected = (2, 2, 1, Some(2));
    let book = GitStandard::new(history("PENDING.pass"))
        .book(&asked())
        .expect("fixture is readable");
    let result = (
        book.rules.len(),
        book.base_rules.len(),
        book.pending.len(),
        book.base_pending.map(|found| found.len()),
    );
    assert_eq!(result, expected);
}
