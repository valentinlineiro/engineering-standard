use gate::checks::domain::agents::Environments;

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
