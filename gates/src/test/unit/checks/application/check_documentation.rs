use crate::doubles::repository::{EmptyRepository, UnreadableRepository};
use gate::checks::application::check_documentation::CheckDocumentation;
use gate::checks::domain::snapshot::ReadError;

#[test]
fn shouldFailWithReadErrorWhenRepositoryIsUnreadable() {
    let expected = Some(ReadError {
        message: "boom".to_string(),
    });
    let result = CheckDocumentation::new(Box::new(UnreadableRepository))
        .run()
        .err();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportMissingDocumentsWhenRepositoryIsEmpty() {
    let expected = Ok(vec!["DOC-1", "DOC-2", "DOC-2", "DOC-2", "SEC-8"]);
    let result = CheckDocumentation::new(Box::new(EmptyRepository))
        .run()
        .map(|report| {
            report
                .violations
                .iter()
                .map(|entry| entry.rule)
                .collect::<Vec<_>>()
        });
    assert_eq!(result, expected);
}
