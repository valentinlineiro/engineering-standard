use crate::doubles::changes::UnreadableChanges;
use gate::checks::application::check_change::CheckChange;
use gate::checks::domain::shared::ReadError;

#[test]
fn shouldFailWithReadErrorWhenHistoryIsUnreadable() {
    let expected = Some(ReadError {
        message: "boom".to_string(),
    });
    let result = CheckChange::new(Box::new(UnreadableChanges))
        .run("main")
        .err();
    assert_eq!(result, expected);
}
