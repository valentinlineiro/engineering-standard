mod document;
mod journeys;
mod links;
mod readme;
mod required;
mod roadmap;
mod security;
mod words;

use super::shared::is_source;
pub use super::shared::{Finding, ReadError, Report, Violation, is_fixture};
pub use document::{Body, Document, Lead, Outline, Section};

pub struct Parts {
    pub documents: Vec<Document>,
    pub paths: Vec<String>,
    pub journeys: Vec<String>,
}

pub struct Snapshot {
    parts: Parts,
}

impl Snapshot {
    pub fn new(parts: Parts) -> Self {
        Self { parts }
    }

    pub fn check(&self) -> Report {
        let violations = [
            readme::check(&self.parts),
            required::check(&self.parts),
            security::check(&self.parts),
            roadmap::check(&self.parts),
            links::check(&self.parts),
            journeys::check(&self.parts),
            words::check(&self.parts),
        ];
        Report {
            violations: violations.concat(),
        }
    }
}

impl Parts {
    pub fn document(&self, path: &str) -> Option<&Document> {
        self.documents.iter().find(|document| document.path == path)
    }

    pub fn open_documents(&self) -> impl Iterator<Item = &Document> {
        self.documents.iter().filter(|kept| !kept.is_settled())
    }

    pub fn has_code(&self) -> bool {
        self.paths.iter().any(|path| is_source(path))
    }
}
