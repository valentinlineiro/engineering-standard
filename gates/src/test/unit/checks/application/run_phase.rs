use crate::doubles::changes::UnreadableChanges;
use crate::doubles::clock::FixedClock;
use crate::doubles::formatter::SilentFormatter;
use crate::doubles::parser::SilentParser;
use crate::doubles::repository::EmptyRepository;
use crate::doubles::rulebook::{OneRulebook, UnreadableRulebook};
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
        },
        changes: Box::new(UnreadableChanges),
        rulebook,
        clock: Box::new(FixedClock),
    }
}

fn pr() -> Asked {
    Asked {
        phase: "pr".to_string(),
        base: None,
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
