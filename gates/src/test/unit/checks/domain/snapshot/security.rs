use crate::kit::{self, Page, Repo, conformant, messages};

fn policy(text: String) -> Repo {
    let page = Page {
        path: "SECURITY.md",
        text,
    };
    conformant().with(page)
}

fn told(repo: Repo) -> Vec<String> {
    messages(repo.violations())
}

#[test]
fn shouldReportThePolicyWhenItIsMissing() {
    let expected = vec!["missing SECURITY.md"];
    let result = told(conformant().without("SECURITY.md"));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheSectionWhenTheContactIsMissing() {
    let expected = vec!["no section Contact with text"];
    let result = told(policy(kit::SECURITY.replace("## Contact", "## Other")));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheSectionWhenTheWayToReportIsEmpty() {
    let expected = vec!["no section Report privately with text"];
    let result = told(policy(kit::SECURITY.replace("The form.", "")));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAnswerWhenItStatesNoTime() {
    let expected = vec!["First answer states no number of hours or days"];
    let result = told(policy(kit::SECURITY.replace("Within 14 days.", "Soon.")));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheAnswerIsInHours() {
    let expected: Vec<String> = Vec::new();
    let result = told(policy(kit::SECURITY.replace("14 days", "1 hour")));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheSectionWhenTheContactIsACommentOfLines() {
    let expected = vec!["no section Contact with text"];
    let result = told(policy(
        kit::SECURITY.replace("The owner.", "<!--\nThe owner.\n-->"),
    ));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenACommentOpensTheLineOfTheTime() {
    let expected: Vec<String> = Vec::new();
    let result = told(policy(
        kit::SECURITY.replace("Within 14 days.", "<!-- c --> Within 14 days."),
    ));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenALineBreaksBeforeTheUnit() {
    let expected: Vec<String> = Vec::new();
    let result = told(policy(kit::SECURITY.replace("14 days", "14\ndays")));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheDaysAreBusinessDays() {
    let expected: Vec<String> = Vec::new();
    let result = told(policy(
        kit::SECURITY.replace("14 days", "(5 business Days)"),
    ));
    assert_eq!(result, expected);
}
