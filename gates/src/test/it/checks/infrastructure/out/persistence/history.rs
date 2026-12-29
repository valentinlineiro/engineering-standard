use crate::scratch::{history, submodule};
use gate::checks::application::check_change::CheckChange;
use gate::checks::application::check_control::CheckControl;
use gate::checks::infrastructure::out::persistence::GitHistory;

fn changed_rules(fixture: &str) -> Vec<&'static str> {
    let changes = GitHistory::new(history(fixture));
    let report = CheckChange::new(Box::new(changes)).run("base");
    let violations = report.expect("history is readable").violations;
    violations.iter().map(|found| found.rule).collect()
}

fn escalated_rules(fixture: &str) -> Vec<&'static str> {
    let changes = GitHistory::new(history(fixture));
    let report = CheckControl::new(Box::new(changes)).run("base");
    let violations = report.expect("history is readable").violations;
    violations.iter().map(|found| found.rule).collect()
}

#[test]
fn shouldEscalateWhenAControlFileIsMovedAway() {
    let expected = vec!["CTL-1"];
    let result = escalated_rules("CTL-1.rename");
    assert_eq!(result, expected);
}

#[test]
fn shouldEscalateWhenAHiddenSubmoduleIsAdded() {
    let changes = GitHistory::new(submodule("CTL-1.rename"));
    let report = CheckControl::new(Box::new(changes)).run("base");
    let found = report.expect("history is readable").violations;
    let expected = true;
    let result = found.iter().any(|violation| violation.path == "rules/sub");
    assert_eq!(result, expected);
}
