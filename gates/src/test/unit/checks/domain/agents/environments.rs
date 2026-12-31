use gate::checks::domain::agents::Environments;
use gate::checks::domain::shared::ReadError;

fn found(listed: [&[&str]; 2]) -> Environments {
    let [base, head]: [Vec<String>; 2] =
        listed.map(|paths| paths.iter().map(|path| path.to_string()).collect());
    Environments {
        found: vec![".claude/skills/a/SKILL.md".to_string()],
        changed: vec![".claude/skills/a/SKILL.md".to_string()],
        base: Ok(base),
        head,
    }
}

fn subjects(environments: Environments) -> Vec<String> {
    let violations = environments.unlisted().violations.into_iter();
    violations.map(|violation| violation.path).collect()
}

#[test]
fn shouldReportNothingWhenBothListTheFolderOfTheFile() {
    let expected: Vec<String> = Vec::new();
    let result = subjects(found([&[".claude/skills/"], &[".claude/skills/"]]));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheFileWhenOnlyTheChangeListsIt() {
    let expected = vec![".claude/skills/a/SKILL.md".to_string()];
    let result = subjects(found([&[], &[".claude/skills/"]]));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheFileWhenTheChangeNoLongerListsIt() {
    let expected = vec![".claude/skills/a/SKILL.md".to_string()];
    let result = subjects(found([&[".claude/skills/"], &[]]));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheChangeListsAFileItDoesNotTouch() {
    let expected: Vec<String> = Vec::new();
    let result = subjects(Environments {
        changed: Vec::new(),
        ..found([&[], &[".claude/skills/"]])
    });
    assert_eq!(result, expected);
}

fn messages(environments: Environments) -> Vec<String> {
    let violations = environments.unlisted().violations.into_iter();
    violations.map(|violation| violation.message).collect()
}

fn with_an_unreadable_base() -> Environments {
    let base = Err(ReadError {
        message: "boom".to_string(),
    });
    Environments {
        base,
        ..found([&[], &[".claude/skills/"]])
    }
}

#[test]
fn shouldSayWhyWhenTheBaseListCannotBeRead() {
    let expected = vec![
        "agent environment that agents does not list; what a change brings is listed first; \
         agents of the base cannot be read: boom"
            .to_string(),
    ];
    let result = messages(with_an_unreadable_base());
    assert_eq!(result, expected);
}
