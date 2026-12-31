use gate::checks::domain::cost::timed::{Span, hook_timed};
use gate::checks::domain::shared::ReadError;
use std::time::Duration;

#[test]
fn shouldNotAssessTheHookTimeWhenTheClockWentBackwards() {
    let expected = Some(ReadError {
        message: "the clock went backwards".to_string(),
    });
    let result = hook_timed(Span {
        started: Duration::from_secs(1),
        ended: Duration::ZERO,
    })
    .outcome
    .err();
    assert_eq!(result, expected);
}
