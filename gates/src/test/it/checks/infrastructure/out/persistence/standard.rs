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

#[test]
fn shouldAssignTheSlowChecksAfterTheMergeWhenThisRepositoryIsRead() {
    let expected = [("TST-7", "main"), ("TST-12", "main"), ("REL-14", "rc")]
        .map(|(id, phase)| Some((id.to_string(), phase.to_string())));
    let result = GitStandard::new(concat!(env!("CARGO_MANIFEST_DIR"), "/..").into())
        .book(&Asked {
            base: None,
            ..asked()
        })
        .map(|book| {
            ["TST-7", "TST-12", "REL-14"].map(|id| {
                let found = book.rules.iter().find(|rule| rule.id == id);
                found.map(|rule| (rule.id.clone(), rule.phase.clone()))
            })
        })
        .expect("the rules of this repository are readable");
    assert_eq!(result, expected);
}
