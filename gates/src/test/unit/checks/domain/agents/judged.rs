use gate::checks::domain::agents::judged::fixed;
use gate::checks::domain::shared::ReadError;

#[test]
fn shouldNotAssessTheComponentsWhenTheyAreUnreadable() {
    let expected = Some(ReadError {
        message: "boom".to_string(),
    });
    let result = fixed(Err(ReadError {
        message: "boom".to_string(),
    }))
    .outcome
    .err();
    assert_eq!(result, expected);
}
