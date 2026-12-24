use gate::docs::domain::snapshot::{ReadError, Report};
use gate::docs::infrastructure::r#in::cli::mapper::{NOT_ASSESSED, Outcome, outcome};

#[test]
fn shouldCarryCodeAndMessageWhenRepositoryIsUnreadable() {
    let expected = Outcome {
        status: NOT_ASSESSED,
        lines: vec!["DOCS_READ_FAILED: boom".to_string()],
    };
    let result = outcome(Err(ReadError {
        message: "boom".to_string(),
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldPassWhenReportIsEmpty() {
    let expected = Outcome {
        status: 0,
        lines: Vec::new(),
    };
    let result = outcome(Ok(Report {
        violations: Vec::new(),
        unassessed: Vec::new(),
    }));
    assert_eq!(result, expected);
}
