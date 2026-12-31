use crate::doubles::changes::SettledChanges;
use gate::checks::application::check_agents::Compared;
use gate::checks::application::rulebook::Asked;
use gate::checks::application::standing::standing;

#[test]
fn shouldHoldNoLinesWhenThereIsNoBase() {
    let expected: Vec<String> = Vec::new();
    let result = standing(Compared {
        changes: &SettledChanges(vec!["a line".to_string()]),
        asked: &Asked {
            phase: "pr".to_string(),
            base: None,
            triggered: None,
        },
    });
    assert_eq!(result, expected);
}
