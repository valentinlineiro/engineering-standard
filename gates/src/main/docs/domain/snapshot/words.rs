use super::{Document, Finding, Parts, Violation};

const WORD_LIMIT: usize = 2000;

pub fn check(parts: &Parts) -> Vec<Violation> {
    let open = parts
        .documents
        .iter()
        .filter(|document| !document.is_settled());
    open.filter_map(long).collect()
}

fn long(document: &Document) -> Option<Violation> {
    let runs = document.text.split(|mark: char| !mark.is_alphanumeric());
    let words = runs.filter(|run| !run.is_empty()).count();
    let found = Finding {
        path: &document.path,
        message: format!("{words} words, over {WORD_LIMIT}"),
    };
    (words > WORD_LIMIT).then(|| found.under("DOC-9"))
}
