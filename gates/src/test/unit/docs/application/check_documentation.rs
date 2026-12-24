use crate::doubles::repository::{EmptyRepository, UnreadableRepository};
use gate::docs::application::check_documentation::CheckDocumentation;
use gate::docs::domain::snapshot::ReadError;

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
fn shouldReportTemplateTextAsUnassessedWhenRun() {
    let expected = Ok(vec!["DOC-2"]);
    let result = CheckDocumentation::new(Box::new(EmptyRepository))
        .run()
        .map(|report| {
            report
                .unassessed
                .iter()
                .map(|entry| entry.rule)
                .collect::<Vec<_>>()
        });
    assert_eq!(result, expected);
}
