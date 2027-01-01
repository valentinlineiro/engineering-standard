//! What a run found, for evidence to be held against.

use crate::kit::messages;
use gate::checks::domain::change::{
    Change, Claims, Criterion, Declaration, Found, Outcome, Parts, Records, Run, Size, Target,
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
        asserted: false,
    }
}

fn found() -> Found {
    let names = [
        "a/shouldPass",
        "a/shouldBeBroken",
        "b/shouldPass",
        "d/cases/shouldPass",
        "d/shouldPassEach/case_1",
        "d/shouldFailOne/case_1",
        "d/shouldFailOne/case_2_Broken",
    ];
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

pub struct Citing<'held> {
    pub evidence: &'held str,
    pub path: &'held str,
}

pub fn change(citing: Citing<'_>) -> Change {
    let Citing { evidence, path } = citing;
    let paths = [RECORD, "docs/a.md", "docs/gone.md", path];
    Change::new(Parts {
        paths: paths.into_iter().map(str::to_string).collect(),
        records: Records {
            declarations: vec![record(evidence)],
            ..Records::default()
        },
        control: Vec::new(),
        sizes: vec![removed("docs/gone.md")],
    })
}

pub fn judged(citing: Citing<'_>) -> Vec<String> {
    let report = change(citing).recorded().proven_by(passing());
    messages(report.expect("one record").violations)
}

pub fn cited(evidence: &str) -> Vec<String> {
    judged(Citing {
        evidence,
        path: "docs/a.md",
    })
}

pub fn coded(evidence: &str) -> Vec<String> {
    judged(Citing {
        evidence,
        path: "gates/src/main/a.rs",
    })
}
