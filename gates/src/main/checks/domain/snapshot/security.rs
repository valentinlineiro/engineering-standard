use super::{Finding, Parts, Violation};

const PATH: &str = "SECURITY.md";
const ANSWER: &str = "First answer";
const SECTIONS: [&str; 3] = ["Contact", "Report privately", ANSWER];
const UNITS: [&str; 4] = ["hour", "hours", "day", "days"];

/// SEC-8: a contact, a private way to report and a time to first answer.
pub fn check(parts: &Parts) -> Vec<Violation> {
    let Some(policy) = parts.document(PATH) else {
        return vec![finding(format!("missing {PATH}"))];
    };
    let text = |title: &str| {
        let section = policy.section(title);
        section.map_or("", |found| found.body.content.trim())
    };
    let empty = SECTIONS.into_iter().filter(|title| text(title).is_empty());
    let mut found: Vec<Violation> = empty
        .map(|title| finding(format!("no section {title} with text")))
        .collect();
    let answer = text(ANSWER);
    let untimed = !answer.is_empty() && !is_timed(answer);
    let message = || format!("{ANSWER} states no number of hours or days");
    found.extend(untimed.then(message).map(finding));
    found
}

/// A number followed by a unit of time.
fn is_timed(text: &str) -> bool {
    let words = text.split_whitespace();
    let mut pairs = words.clone().zip(words.skip(1));
    pairs.any(|(number, unit)| {
        let unit = unit.trim_matches(|mark: char| !mark.is_alphabetic());
        number.parse::<u32>().is_ok() && UNITS.contains(&unit)
    })
}

fn finding(message: String) -> Violation {
    let found = Finding {
        path: PATH,
        message,
    };
    found.under("SEC-8")
}
