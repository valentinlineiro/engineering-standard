use crate::doubles::changes::UnreadableChanges;
use gate::docs::application::check_control::CheckControl;
use gate::docs::domain::shared::ReadError;

#[test]
fn shouldFailWithReadErrorWhenHistoryIsUnreadable() {
    let expected = Some(ReadError {
        message: "boom".to_string(),
    });
    let result = CheckControl::new(Box::new(UnreadableChanges))
        .run("main")
        .err();
    assert_eq!(result, expected);
}
