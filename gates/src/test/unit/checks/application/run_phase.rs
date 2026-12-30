use crate::doubles::changes::UnreadableChanges;
use crate::doubles::clock::{FixedClock, StatedClock};
use crate::doubles::formatter::SilentFormatter;
use crate::doubles::parser::SilentParser;
use crate::doubles::repository::EmptyRepository;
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

fn measured(run: Measured) -> RunPhase {
    let Measured { rule, moments } = run;
    RunPhase::new(Sources {
        clock: Box::new(StatedClock::of(moments)),
        ..sources(Box::new(HookRulebook(rule.to_string())))
    })
}

fn triggered(at: Option<u64>) -> Asked {
    Asked {
        phase: "hook".to_string(),
        base: None,
        triggered: at,
    }
}

fn statuses(run: Result<Vec<Line>, ReadError>) -> Vec<Status> {
    let lines = run.expect("rules");
    lines.iter().map(|line| line.status).collect()
}

#[test]
fn shouldFailCost7WhenHookRulesAreOverTheLimit() {
    let expected = vec![Status::Fail];
    let run = Measured {
        rule: "COST-7",
        moments: &[0, 11],
    };
    let result = statuses(measured(run).run(&triggered(None)));
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessCost8WhenNoTriggerTimeIsGiven() {
    let expected = vec![Status::NotAssessed];
    let run = Measured {
        rule: "COST-8",
        moments: &[0],
    };
    let result = statuses(measured(run).run(&triggered(None)));
    assert_eq!(result, expected);
}

#[test]
fn shouldFailCost8WhenTheVerdictComesLateAfterTheTrigger() {
    let expected = vec![Status::Fail];
    let run = Measured {
        rule: "COST-8",
        moments: &[600, 600, 601],
    };
    let result = statuses(measured(run).run(&triggered(Some(0))));
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessCost8WhenTheTriggerIsAfterTheVerdict() {
    let expected = vec![Status::NotAssessed];
    let run = Measured {
        rule: "COST-8",
        moments: &[5],
    };
    let result = statuses(measured(run).run(&triggered(Some(10))));
    assert_eq!(result, expected);
}
