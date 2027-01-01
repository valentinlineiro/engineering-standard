//! A change marked as a fix, and what its tests do without it.

use crate::kit::messages;
use crate::kit::proofs::record;
use gate::checks::domain::change::{
    Change, Claims, Declaration, Fix, Outcome, Parts, Records, Rerun, Target, Unfixing, unseen,
};

/// What the tests do on the base code.
pub const BUILT: fn() -> Rerun = built;
pub const UNBUILT: fn() -> Rerun = unbuilt;

pub struct Fixing<'held> {
    pub evidence: &'held str,
    pub path: &'held str,
    pub build: fn() -> Rerun,
}

fn outcome(name: &str) -> Outcome {
    Outcome {
        test: Target {
            product: "gates/".to_string(),
            level: "unit".to_string(),
            name: name.to_string(),
        },
        passed: name.ends_with("shouldPass"),
        asserted: name.ends_with("shouldAssert"),
    }
}

fn marked(evidence: &str) -> Declaration {
    let plain = record(evidence);
    let claims = Claims {
        defect: true,
        ..plain.claims
    };
    Declaration { claims, ..plain }
}

fn built() -> Rerun {
    let names = ["a/shouldPass", "a/shouldAssert", "a/shouldPanic"];
    Rerun {
        ran: names.into_iter().map(outcome).collect(),
        unbuilt: None,
    }
}

fn unbuilt() -> Rerun {
    Rerun {
        ran: Vec::new(),
        unbuilt: Some("error".to_string()),
    }
}

fn fix(path: &str) -> Parts {
    Parts {
        paths: vec![path.to_string()],
        records: Records::default(),
        control: Vec::new(),
        sizes: Vec::new(),
    }
}

pub fn judged(fixing: Fixing<'_>) -> Vec<String> {
    let Fixing {
        evidence,
        path,
        build,
    } = fixing;
    let records = Records {
        declarations: vec![marked(evidence)],
        ..Records::default()
    };
    let change = &Change::new(Parts {
        records,
        ..fix(path)
    });
    let report = unseen(Unfixing {
        change,
        rerun: |_: Fix<'_>| Ok(build()),
    });
    messages(report.expect("one record").violations)
}
