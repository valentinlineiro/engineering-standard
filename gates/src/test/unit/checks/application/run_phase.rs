use crate::doubles::rulebook::{OneRulebook, UnreadableRulebook};
use crate::kit::sources::{Measured, measured, merged, sources, without_a_scanner};
use gate::checks::application::rulebook::Asked;
use gate::checks::application::run_phase::RunPhase;
use gate::checks::domain::cost::times::Assessed;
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
    let result = RunPhase::new(sources(Box::new(OneRulebook)))
        .run(&pr())
        .map(|found| found.lines);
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
    let result = RunPhase::new(without_a_scanner())
        .run(&untriggered())
        .map(|found| found.lines);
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

fn statuses(run: Result<Assessed, ReadError>) -> Vec<Status> {
    let lines = run.expect("rules").lines;
    lines.iter().map(|line| line.status).collect()
}

#[test]
fn shouldFailCost7WhenHookRulesAreOverTheLimit() {
    let expected = vec![Status::Fail];
    let result = statuses(
        RunPhase::new(measured(Measured {
            rule: "COST-7",
            moments: &[0, 0, 0, 0, 0, 11, 11, 11, 11, 11],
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
            moments: &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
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
            moments: &[600, 600, 600, 600, 600, 600, 600, 600, 601, 601],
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
            moments: &[5, 5, 5, 5, 5, 5, 5, 5, 5, 5],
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
            moments: &[100, 50, 50, 50, 50, 50, 50, 50, 50, 50],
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

/// The first rule of each group and the seconds it took.
fn laps(run: Result<Assessed, ReadError>) -> Vec<String> {
    let times = run.expect("rules").times;
    let named = times.laps.iter();
    named
        .map(|lap| format!("{} {}", lap.rules[0], lap.taken.as_secs()))
        .collect()
}

#[test]
fn shouldTimeEachGroupWhenItRan() {
    let expected = [
        "DOC-1 1", "SEC-1 2", "LAY-1 3", "FMT-1 4", "ERR-3 5", "DOC-5 6", "AGT-8 7", "LOOP-2 0",
    ];
    let result = laps(
        RunPhase::new(measured(Measured {
            rule: "COST-7",
            moments: &[0, 1, 3, 6, 10, 15, 21, 28, 28, 28],
        }))
        .run(&untriggered()),
    );
    assert_eq!(result, expected);
}
