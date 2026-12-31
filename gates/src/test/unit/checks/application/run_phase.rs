use crate::doubles::rulebook::{OneRulebook, UnreadableRulebook};
use crate::kit::sources::{Measured, measured, merged, sources, without_a_scanner};
use gate::checks::application::rulebook::Asked;
use gate::checks::application::run_phase::RunPhase;
use gate::checks::domain::coverage::Rule;
use gate::checks::domain::coverage::assess::{Line, Status};
use gate::checks::domain::shared::ReadError;

fn pr() -> Asked {
    Asked {
        phase: "pr".to_string(),
        base: None,
        triggered: None,
    }
}

#[test]
fn shouldNotAssessBaseRulesWhenNoBaseIsGiven() {
    let expected = Ok(vec![Line {
        status: Status::NotAssessed,
        rule: Rule {
            id: "DOC-5".to_string(),
            class: "A".to_string(),
            phase: "pr".to_string(),
        },
        detail: "no base given".to_string(),
    }]);
    let result = RunPhase::new(sources(Box::new(OneRulebook))).run(&pr());
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWithReadErrorWhenRulebookIsUnreadable() {
    let expected = Some(ReadError {
        message: "boom".to_string(),
    });
    let result = RunPhase::new(sources(Box::new(UnreadableRulebook)))
        .run(&pr())
        .err();
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessSec1WhenTheScannerCannotRead() {
    let expected = Ok(vec![Line {
        status: Status::NotAssessed,
        rule: Rule {
            id: "SEC-1".to_string(),
            class: "A".to_string(),
            phase: "hook".to_string(),
        },
        detail: "boom".to_string(),
    }]);
    let result = RunPhase::new(without_a_scanner()).run(&Asked {
        phase: "hook".to_string(),
        base: None,
        triggered: None,
    });
    assert_eq!(result, expected);
}

fn untriggered() -> Asked {
    Asked {
        phase: "hook".to_string(),
        base: None,
        triggered: None,
    }
}

fn triggered_at_the_epoch() -> Asked {
    Asked {
        triggered: Some(0),
        ..untriggered()
    }
}

fn triggered_after_the_verdict() -> Asked {
    Asked {
        triggered: Some(10),
        ..untriggered()
    }
}

fn statuses(run: Result<Vec<Line>, ReadError>) -> Vec<Status> {
    let lines = run.expect("rules");
    lines.iter().map(|line| line.status).collect()
}

#[test]
fn shouldFailCost7WhenHookRulesAreOverTheLimit() {
    let expected = vec![Status::Fail];
    let result = statuses(
        RunPhase::new(measured(Measured {
            rule: "COST-7",
            moments: &[0, 11, 11],
        }))
        .run(&untriggered()),
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessCost8WhenNoTriggerTimeIsGiven() {
    let expected = vec![Status::NotAssessed];
    let result = statuses(
        RunPhase::new(measured(Measured {
            rule: "COST-8",
            moments: &[0, 0, 0],
        }))
        .run(&untriggered()),
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldFailCost8WhenTheVerdictComesLateAfterTheTrigger() {
    let expected = vec![Status::Fail];
    let result = statuses(
        RunPhase::new(measured(Measured {
            rule: "COST-8",
            moments: &[600, 600, 601],
        }))
        .run(&triggered_at_the_epoch()),
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessCost8WhenTheTriggerIsAfterTheVerdict() {
    let expected = vec![Status::NotAssessed];
    let result = statuses(
        RunPhase::new(measured(Measured {
            rule: "COST-8",
            moments: &[5, 5, 5],
        }))
        .run(&triggered_after_the_verdict()),
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessCost7WhenTheClockGoesBackwards() {
    let expected = vec![Status::NotAssessed];
    let result = statuses(
        RunPhase::new(measured(Measured {
            rule: "COST-7",
            moments: &[100, 50, 50],
        }))
        .run(&untriggered()),
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassExc3WhenTheBaseAlreadyHeldTheLine() {
    let expected = vec![Status::Pass];
    let result = statuses(RunPhase::new(merged()).run(&Asked {
        base: Some("base".to_string()),
        ..untriggered()
    }));
    assert_eq!(result, expected);
}

/// Else no change could be assessed, the one that repairs the file included.
#[test]
fn shouldAssessTheRunWhenTheBaseExceptionsCannotBeRead() {
    let expected = true;
    let result = RunPhase::new(sources(Box::new(OneRulebook)))
        .run(&Asked {
            base: Some("main".to_string()),
            ..untriggered()
        })
        .is_ok();
    assert_eq!(result, expected);
}
