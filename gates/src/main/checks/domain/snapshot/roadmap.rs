use super::{Finding, Parts, Violation};

const PATH: &str = "docs/roadmap.md";

pub fn check(parts: &Parts) -> Vec<Violation> {
    let section = parts
        .document(PATH)
        .and_then(|found| found.section("Roadmap"));
    let Some(body) = section.map(|found| &found.body) else {
        return Vec::new();
    };
    if body.items.is_empty() && !body.content.starts_with("None, because") {
        return vec![finding("roadmap without items".to_string())];
    }
    let goals = goals(parts);
    let items = body.items.iter();
    let entries = items.map(|item| Entry {
        item,
        goals: &goals,
    });
    entries.flat_map(problems).collect()
}

struct Entry<'held> {
    item: &'held str,
    goals: &'held [&'held str],
}

fn problems(entry: Entry) -> Vec<Violation> {
    let item = entry.item;
    let names_goal = words(item).any(|word| entry.goals.contains(&word));
    let goal = (!names_goal).then_some("item without an existing goal");
    let work = (!names_work(item)).then_some("item without a work item");
    let found = goal.into_iter().chain(work);
    let named = found.map(|problem| finding(format!("{problem}: {item}")));
    named.collect()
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
    let items = section.into_iter().flat_map(|found| &found.body.items);
    let ids = items.filter_map(|item| words(item).next());
    ids.filter(|id| is_goal(id)).collect()
}

fn is_goal(word: &str) -> bool {
    let number = word.strip_prefix("G-");
    number.is_some_and(|rest| rest.starts_with(|digit: char| digit.is_ascii_digit()))
}

fn names_work(item: &str) -> bool {
    let reference = item
        .split_once("Work item:")
        .map(|found| found.1.trim_start());
    reference.is_some_and(|text| is_number(text) || text.starts_with("http"))
}

fn is_number(reference: &str) -> bool {
    let number = reference.strip_prefix('#');
    number.is_some_and(|rest| rest.starts_with(|digit: char| digit.is_ascii_digit()))
}
