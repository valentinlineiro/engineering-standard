use super::{Finding, Parts, Violation, is_source};

const INTENT: [&str; 3] = ["docs/product.md", "docs/roadmap.md", "journeys"];

pub fn check(parts: &Parts) -> Vec<Violation> {
    if !parts.paths.iter().any(|path| is_source(path)) {
        return Vec::new();
    }
    let intent = parts
        .paths
        .iter()
        .filter(|path| INTENT.contains(&path.as_str()));
    intent.map(|path| finding(path)).collect()
}

fn finding(path: &str) -> Violation {
    let found = Finding {
        path,
        message: "changes together with code under src/".to_string(),
    };
    found.under("DOC-8")
}
