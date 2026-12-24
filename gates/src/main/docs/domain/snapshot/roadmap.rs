use super::{Finding, Parts, Violation};

const PATH: &str = "docs/roadmap.md";

pub fn check(parts: &Parts) -> Vec<Violation> {
    let section = parts
        .document(PATH)
        .and_then(|found| found.section("Roadmap"));
    let items = section.into_iter().flat_map(|found| found.items());
    let goals = goals(parts);
    items
        .flat_map(|item| {
            let names_goal = words(item).any(|word| goals.contains(&word));
            let goal = (!names_goal).then_some("item without an existing goal");
            let work = (!names_work(item)).then_some("item without a work item");
            let problems = goal.into_iter().chain(work);
            problems.map(move |problem| finding(format!("{problem}: {item}")))
        })
        .collect()
}

fn finding(message: String) -> Violation {
    let found = Finding {
        path: PATH,
        message,
    };
    found.under("DOC-2")
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|mark: char| !mark.is_alphanumeric() && mark != '-')
}

fn goals(parts: &Parts) -> Vec<&str> {
    let product = parts.document("docs/product.md");
    let section = product.and_then(|found| found.section("Business Goals"));
    let items = section.into_iter().flat_map(|found| found.items());
    let ids = items.filter_map(|item| words(item).next());
    ids.filter(|id| id.starts_with("G-")).collect()
}

fn names_work(item: &str) -> bool {
    let reference = item.split_once("Work item:").map(|found| found.1);
    reference.is_some_and(|text| text.chars().any(|mark| mark.is_ascii_digit()))
}
