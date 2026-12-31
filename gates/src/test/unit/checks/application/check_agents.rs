use crate::doubles::changes::UnreadableChanges;
use gate::checks::application::check_agents::check_components;
use gate::checks::domain::shared::ReadError;

#[test]
fn shouldNotAssessTheComponentsWhenTheChangesAreUnreadable() {
    let expected = Some(ReadError {
        message: "boom".to_string(),
    });
    let result = check_components(&UnreadableChanges).outcome.err();
    assert_eq!(result, expected);
}
