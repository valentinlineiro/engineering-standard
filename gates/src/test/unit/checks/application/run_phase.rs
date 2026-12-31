use crate::doubles::changes::{SettledChanges, UnreadableChanges};
use crate::doubles::clock::{FixedClock, StatedClock};
use crate::doubles::formatter::SilentFormatter;
use crate::doubles::parser::SilentParser;
use crate::doubles::repository::{EmptyRepository, LinedRepository};
use crate::doubles::rulebook::{HookRulebook, OneRulebook, UnreadableRulebook};
use crate::doubles::scanner::{SilentScanner, UnreadableScanner};
use gate::checks::application::rulebook::{Asked, Rulebook};
use gate::checks::application::run_phase::{Code, RunPhase, Sources};
use gate::checks::domain::coverage::Rule;
use gate::checks::domain::coverage::assess::{Line, Status};
use gate::checks::domain::shared::ReadError;

fn sources(rulebook: Box<dyn Rulebook>) -> Sources {
    Sources {
        code: Code {
            repository: Box::new(EmptyRepository),
            parser: Box::new(SilentParser),
            formatter: Box::new(SilentFormatter),
            scanner: Box::new(SilentScanner),
        },
        changes: Box::new(UnreadableChanges),
        rulebook,
        clock: Box::new(FixedClock),
    }
}

fn without_a_scanner() -> Sources {
    let sources = sources(Box::new(HookRulebook("SEC-1".to_string())));
    let code = Code {
        scanner: Box::new(UnreadableScanner),
        ..sources.code
    };
    Sources { code, ..sources }
}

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

/// The one rule a run judges and what the clock reads.
struct Measured {
    rule: &'static str,
    moments: &'static [u64],
}

fn measured(run: Measured) -> Sources {
    let Measured { rule, moments } = run;
    Sources {
        clock: Box::new(StatedClock::of(moments)),
        ..sources(Box::new(HookRulebook(rule.to_string())))
    }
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
            moments: &[0, 11],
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
            moments: &[0],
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
            moments: &[5],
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
            moments: &[100, 50],
        }))
        .run(&untriggered()),
    );
    assert_eq!(result, expected);
}

const MERGED: &str = "LOOP-5\tchanges/1.json\t-\ta secret";

fn merged() -> Sources {
    let sources = sources(Box::new(HookRulebook("EXC-3".to_string())));
    let code = Code {
        repository: Box::new(LinedRepository(vec![MERGED.to_string()])),
        ..sources.code
    };
    Sources {
        code,
        changes: Box::new(SettledChanges(vec![MERGED.to_string()])),
        ..sources
    }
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
