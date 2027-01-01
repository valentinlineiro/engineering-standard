pub mod banned;
pub mod bodies;
pub mod branching;
pub mod coverage;
pub mod fixes;
pub mod marks;
pub mod naming;
pub mod parameters;
pub mod proofs;
pub mod reach;
pub mod shapes;
pub mod sources;
pub mod swallowing;
pub mod told;

use gate::checks::domain::snapshot::{Parts, Snapshot, Violation};
use gate::checks::infrastructure::out::persistence::markdown::{Source, parse};

pub const README: &str = "# thing-doer\n\nDoes things.\n\n## Contributing\n\nAsk in the tracker; changes are accepted.\n\n## License\n\nMIT © Ada\n";
pub const PRODUCT: &str = "# Product\n\n## Business Goals\n\n- G-1, speed.\n\n## Stakeholder\n\nOwner.\n\n## Scope\n\nAll.\n\n### Non-goals\n\nNone, because new.\n\n## Quality Requirements\n\nFast.\n\n## Constraints\n\nNone, because new.\n\n## Domain Terminology\n\nThing.\n\n## Risks & Assumptions\n\nNone, because new.\n\n## Critical Journeys\n\n- J-1 A thing is done.\n";
pub const ROADMAP: &str = "# Roadmap\n\n## Roadmap\n\n1. Do it. Goal G-1. Work item: #2.\n";
pub const DEVELOPMENT: &str = "# Development\n\n## Context and Scope\n\nA.\n\n## Deployment View\n\nB.\n\n## Cross-cutting Concepts\n\nC.\n\n## Risks and Technical Debts\n\nD.\n";

pub const SECURITY: &str = "# Security\n\n## Contact\n\nThe owner.\n\n## Report privately\n\nThe form.\n\n## First answer\n\nWithin 14 days.\n";

pub struct Page {
    pub path: &'static str,
    pub text: String,
}

pub struct Repo {
    parts: Parts,
}

pub fn conformant() -> Repo {
    Repo::new()
}

impl Repo {
    fn new() -> Self {
        let pages = [
            ("README.md", README),
            ("docs/product.md", PRODUCT),
            ("docs/roadmap.md", ROADMAP),
            ("docs/development.md", DEVELOPMENT),
            ("SECURITY.md", SECURITY),
        ];
        let parts = Parts {
            documents: pages
                .map(|(path, text)| document(Written { path, text }))
                .to_vec(),
            paths: pages.map(|page| page.0.to_string()).to_vec(),
            journeys: vec!["J-1 A thing is done".to_string()],
        };
        Self { parts }
    }

    pub fn with(mut self, page: Page) -> Self {
        self.parts.documents.retain(|kept| kept.path != page.path);
        self.parts.paths.push(page.path.to_string());
        self.parts.documents.push(document(Written {
            path: page.path,
            text: &page.text,
        }));
        self
    }

    pub fn without(mut self, path: &str) -> Self {
        self.parts.documents.retain(|kept| kept.path != path);
        self
    }

    pub fn with_path(mut self, path: &str) -> Self {
        self.parts.paths.push(path.to_string());
        self
    }

    pub fn with_journeys(mut self, lines: &[&str]) -> Self {
        self.parts.journeys = lines.iter().map(|line| line.to_string()).collect();
        self
    }

    pub fn violations(self) -> Vec<Violation> {
        Snapshot::new(self.parts).check().violations
    }
}

struct Written<'held> {
    path: &'held str,
    text: &'held str,
}

pub struct Line<'held> {
    pub rule: &'static str,
    pub path: &'held str,
    pub message: &'held str,
}

fn document(page: Written<'_>) -> gate::checks::domain::snapshot::Document {
    let source = Source {
        path: page.path.to_string(),
        text: page.text.to_string(),
    };
    parse(source)
}

pub fn violation(line: Line) -> Violation {
    Violation {
        rule: line.rule,
        path: line.path.to_string(),
        message: line.message.to_string(),
        subject: String::new(),
    }
}

pub fn messages(found: Vec<Violation>) -> Vec<String> {
    found
        .into_iter()
        .map(|violation| violation.message)
        .collect()
}

pub const ACCEPTED: &str = "---\nstatus: accepted\ndate: 2026-01-01\n---\n# X\n\nText.\n";
