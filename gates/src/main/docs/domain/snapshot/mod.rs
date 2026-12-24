mod document;
mod errors;
mod journeys;
mod links;
mod readme;
mod report;
mod required;
mod roadmap;
mod words;

pub use document::{Body, Document, Lead, Outline, Section};
pub use errors::ReadError;
pub use report::{Finding, Report, Violation};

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
            roadmap::check(&self.parts),
            links::check(&self.parts),
            journeys::check(&self.parts),
            words::check(&self.parts),
        ];
        Report {
            violations: violations.concat(),
            unassessed: required::unassessed(&self.parts),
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

fn is_source(path: &str) -> bool {
    let mut folders = path.split('/');
    !is_fixture(path) && folders.any(|folder| folder == "src")
}

pub fn is_fixture(path: &str) -> bool {
    path.starts_with("fixtures/") || path.starts_with("gates/fixtures/")
}
