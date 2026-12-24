use super::{Finding, Parts, Violation};

const PATH: &str = "journeys";

pub fn check(parts: &Parts) -> Vec<Violation> {
    let declared = declared(parts);
    let mut listed: Vec<&str> = parts.journeys.iter().map(|line| line.trim()).collect();
    listed.sort_unstable();
    let differs = (declared != listed).then(|| finding("differs from docs/product.md".to_string()));
    let mut found: Vec<Violation> = differs.into_iter().collect();
    found.extend(repeated(&declared));
    found.extend(repeated(&listed));
    found.dedup();
    found
}

fn finding(message: String) -> Violation {
    let found = Finding {
        path: PATH,
        message,
    };
    found.under("DOC-7")
}

fn declared(parts: &Parts) -> Vec<&str> {
    let product = parts.document("docs/product.md");
    let section = product.and_then(|found| found.section("Critical Journeys"));
    let items = section.into_iter().flat_map(|found| found.items());
    let mut lines: Vec<&str> = items.map(|item| item.trim_end_matches('.')).collect();
    lines.sort_unstable();
    lines
}

fn repeated(lines: &[&str]) -> Vec<Violation> {
    let mut ids: Vec<&str> = lines
        .iter()
        .filter_map(|line| line.split(' ').next())
        .collect();
    ids.sort_unstable();
    let mut twice = ids.clone();
    twice.dedup();
    twice.retain(|id| ids.iter().filter(|other| *other == id).nth(1).is_some());
    let report = |id| finding(format!("repeated id {id}"));
    twice.into_iter().map(report).collect()
}
