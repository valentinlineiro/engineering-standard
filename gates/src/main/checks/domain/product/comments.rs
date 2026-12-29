use super::Unit;
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::BTreeSet;

const BANNER: &str = "-=*#~";
const BANNER_LENGTH: usize = 4;
const AUTHORS: [&str; 5] = [
    "@author",
    "author:",
    "written by",
    "created by",
    "modified by",
];
const WORK: [&str; 3] = ["TODO", "FIXME", "HACK"];
const LINKS: [&str; 2] = ["http://", "https://"];
const ARTICLES: [&str; 3] = ["a", "an", "the"];
/// `2026-01-31`: a digit at each `0`.
const DATE: &str = "0000-00-00";

/// A comment, or the run of line comments that reads as one.
pub struct Comment {
    pub line: usize,
    /// What it says, without its markers.
    pub text: String,
    /// Whether it parses as code.
    pub code: bool,
    pub around: Around,
}

pub struct Around {
    /// Whether it follows a `}` on its line.
    pub follows_brace: bool,
    /// The name declared right after it.
    pub next: Option<String>,
}

/// A rule, what it says of a comment, and whether a comment breaks it.
struct Judged {
    rule: &'static str,
    fault: &'static str,
    breaks: fn(&Comment) -> bool,
}

const RULES: [Judged; 6] = [
    Judged {
        rule: "COM-1",
        fault: "is commented-out code",
        breaks: |comment| comment.code,
    },
    Judged {
        rule: "COM-1",
        fault: "restates the next name",
        breaks: restates,
    },
    Judged {
        rule: "COM-2",
        fault: "is a banner",
        breaks: is_banner,
    },
    Judged {
        rule: "COM-2",
        fault: "closes a brace",
        breaks: |comment| comment.around.follows_brace,
    },
    Judged {
        rule: "COM-2",
        fault: "is a journal or an attribution",
        breaks: is_record,
    },
    Judged {
        rule: "COM-2",
        fault: "leaves work with no issue",
        breaks: is_loose_work,
    },
];

/// COM-1 and COM-2.
pub fn comments(units: &[Unit]) -> Report {
    Report {
        violations: units.iter().flat_map(judged).collect(),
    }
}

fn judged(unit: &Unit) -> Vec<Violation> {
    let comments = unit.facts.form.comments.iter();
    let found = comments.flat_map(|comment| {
        let broken = RULES.iter().filter(|judged| (judged.breaks)(comment));
        broken.map(|judged| {
            let message = format!("line {}: the comment {}", comment.line, judged.fault);
            let finding = Finding {
                path: &unit.path,
                message,
            };
            finding.under(judged.rule)
        })
    });
    found.collect()
}

fn restates(comment: &Comment) -> bool {
    let Some(name) = comment.around.next.as_deref() else {
        return false;
    };
    let named = words(name);
    let said = words(&comment.text);
    let mut said = said
        .iter()
        .filter(|word| !ARTICLES.contains(&word.as_str()))
        .peekable();
    said.peek().is_some() && said.all(|word| named.contains(word))
}

/// The words of prose or of a name, in lower case.
fn words(written: &str) -> BTreeSet<String> {
    let parts = written.split(|letter: char| !letter.is_alphanumeric());
    let found = parts.flat_map(humps).filter(|word| !word.is_empty());
    found.map(|word| word.to_lowercase()).collect()
}

/// A capital after a small letter starts a word.
fn humps(written: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut word = String::new();
    for letter in written.chars() {
        if letter.is_uppercase() && word.ends_with(char::is_lowercase) {
            found.push(std::mem::take(&mut word));
        }
        word.push(letter);
    }
    found.push(word);
    found
}

fn is_banner(comment: &Comment) -> bool {
    let letters: Vec<char> = comment.text.chars().collect();
    let mut runs = letters.windows(BANNER_LENGTH);
    runs.any(|run| run.iter().all(|letter| BANNER.contains(*letter)))
}

fn is_record(comment: &Comment) -> bool {
    comment.text.lines().any(|line| {
        let line = line.trim();
        let lower = line.to_lowercase();
        is_dated(line) || AUTHORS.iter().any(|author| lower.starts_with(author))
    })
}

fn is_dated(line: &str) -> bool {
    let start = line.chars().take(DATE.len());
    let shape: String = start
        .map(|letter| if letter.is_ascii_digit() { '0' } else { letter })
        .collect();
    shape == DATE
}

fn is_loose_work(comment: &Comment) -> bool {
    let mut words = comment
        .text
        .split(|letter: char| !letter.is_ascii_alphabetic());
    let work = words.any(|word| WORK.contains(&word));
    let linked = LINKS.iter().any(|link| comment.text.contains(link));
    let mut numbered = comment.text.split('#').skip(1);
    let numbered = numbered.any(|rest| rest.starts_with(|first: char| first.is_ascii_digit()));
    work && !linked && !numbered
}
