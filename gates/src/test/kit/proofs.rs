//! What a run found, for evidence to be held against.

use gate::checks::domain::change::{
    Claims, Criterion, Declaration, Found, Outcome, Run, Size, Target,
};
use gate::checks::domain::shared::ReadError;
use std::collections::BTreeSet;

fn outcome(name: &str) -> Outcome {
    Outcome {
        test: Target {
            product: "gates/".to_string(),
            level: "unit".to_string(),
            name: name.to_string(),
        },
        passed: !name.ends_with("Broken"),
    }
}

fn found() -> Found {
    let names = ["a/shouldPass", "a/shouldBeBroken", "b/shouldPass"];
    Found {
        outcomes: names.into_iter().map(outcome).collect(),
        rules: BTreeSet::from(["COST-7", "LOOP-1"]),
    }
}

pub fn removed(path: &str) -> Size {
    Size {
        path: path.to_string(),
        lines: 1,
        added: false,
        deleted: true,
    }
}

pub fn passing() -> Run<impl Fn(&str) -> Result<Vec<Outcome>, ReadError>> {
    Run {
        tests: |_: &str| Ok(found().outcomes),
        rules: found().rules,
    }
}

pub const RECORD: &str = "changes/95.json";

pub fn record(evidence: &str) -> Declaration {
    let done = vec![Criterion {
        text: "it works".to_string(),
        evidence: evidence.to_string(),
    }];
    Declaration {
        path: RECORD.to_string(),
        faults: Vec::new(),
        claims: Claims {
            done,
            ..Claims::default()
        },
    }
}
