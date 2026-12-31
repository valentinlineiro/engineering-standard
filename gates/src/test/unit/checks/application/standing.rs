use super::run_phase::{sources, statuses, untriggered};
use crate::doubles::changes::SettledChanges;
use crate::doubles::repository::LinedRepository;
use crate::doubles::rulebook::HookRulebook;
use gate::checks::application::rulebook::Asked;
use gate::checks::application::run_phase::{Code, RunPhase, Sources};
use gate::checks::domain::coverage::assess::Status;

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
