use super::{Document, Finding, Parts, Violation};

const PATH: &str = "README.md";
const DESCRIPTION_LIMIT: usize = 120;
const CONTENTS_FROM_LINES: usize = 100;
const SECTION_LEVEL: usize = 2;
const EXTRA_RANK: usize = 5;
const ORDER: [(&str, usize); 12] = [
    ("Table of Contents", 0),
    ("Security", 1),
    ("Background", 2),
    ("Install", 3),
    ("Usage", 4),
    ("API", 6),
    ("Maintainer", 7),
    ("Maintainers", 7),
    ("Thanks", 8),
    ("Credits", 8),
    ("Acknowledgements", 8),
    ("Contributing", 9),
];

pub fn check(parts: &Parts) -> Vec<Violation> {
    let Some(readme) = parts.document(PATH) else {
        return vec![finding("missing README.md".to_string())];
    };
    let mut found = header(readme);
    found.extend(missing(parts));
    found.extend(order(readme));
    found.extend(contents(readme));
    found.extend(license(parts));
    found
}

fn finding(message: String) -> Violation {
    let found = Finding {
        path: PATH,
        message,
    };
    found.under("DOC-1")
}

fn header(readme: &Document) -> Vec<Violation> {
    let lead = &readme.outline.lead;
    if lead.preamble {
        return vec![finding("missing title".to_string())];
    }
    let problem = match lead.summary.as_deref() {
        None => "missing short description",
        Some(line) if line.starts_with('>') => "short description is a quote",
        Some(line) if line.chars().count() >= DESCRIPTION_LIMIT => {
            "short description of 120 characters or more"
        }
        Some(_) => return Vec::new(),
    };
    vec![finding(problem.to_string())]
}

fn missing(parts: &Parts) -> Vec<Violation> {
    let listed: Vec<&str> = parts.document(PATH).into_iter().flat_map(titles).collect();
    let code: &[&str] = if parts.has_code() {
        &["Install", "Usage"]
    } else {
        &[]
    };
    let required = code.iter().chain(&["Contributing", "License"]);
    required
        .filter(|title| !listed.contains(title))
        .map(|title| finding(format!("missing section {title}")))
        .collect()
}

fn titles(readme: &Document) -> impl Iterator<Item = &str> {
    let sections = readme.outline.sections.iter();
    let level_two = sections.filter(|section| section.level == SECTION_LEVEL);
    level_two.map(|section| section.title.as_str())
}

fn rank(title: &str) -> usize {
    let known = ORDER.iter().find(|entry| entry.0 == title);
    known.map_or(EXTRA_RANK, |entry| entry.1)
}

fn order(readme: &Document) -> Vec<Violation> {
    let mut highest = 0;
    let mut found = Vec::new();
    for title in titles(readme).take_while(|title| *title != "License") {
        if rank(title) < highest {
            found.push(finding(format!("section out of order: {title}")));
        }
        highest = highest.max(rank(title));
    }
    if readme.section("License").is_some() && last_heading(readme) != Some("License") {
        found.push(finding("License is not last".to_string()));
    }
    found
}

fn contents(readme: &Document) -> Vec<Violation> {
    let Some(table) = readme.section("Table of Contents") else {
        let long = readme.text.lines().count() >= CONTENTS_FROM_LINES;
        let absent = finding("missing table of contents".to_string());
        return long.then_some(absent).into_iter().collect();
    };
    let after = titles(readme).skip_while(|title| *title != "Table of Contents");
    let listed: Vec<&str> = after.skip(1).collect();
    let unlinked = table.body.raw.matches("](#").count() < listed.len();
    let absent = |title: &&&str| unlinked || !table.body.items.iter().any(|item| item == **title);
    let missed = listed.iter().filter(absent);
    missed
        .map(|title| finding(format!("table of contents misses {title}")))
        .collect()
}

fn last_heading(readme: &Document) -> Option<&str> {
    let sections = readme.outline.sections.iter();
    let mut upper = sections.filter(|section| section.level <= SECTION_LEVEL);
    upper.next_back().map(|section| section.title.as_str())
}

fn license(parts: &Parts) -> Option<Violation> {
    let body = &parts.document(PATH)?.section("License")?.body.raw;
    let named = see_file(parts) || body.split_whitespace().any(identifier);
    let owned = ["©", "(c)", "Copyright"]
        .iter()
        .any(|mark| body.contains(mark));
    let problem = "License lacks an identifier or an owner".to_string();
    (!(named && owned)).then(|| finding(problem))
}

fn see_file(parts: &Parts) -> bool {
    let section = parts
        .document(PATH)
        .and_then(|found| found.section("License"));
    let body = section.map_or("", |found| found.body.raw.as_str());
    let named = body.split_once("SEE LICENSE IN ").map(|found| found.1);
    let file = named.and_then(|rest| rest.split_whitespace().next());
    let bare = file.map(|name| name.trim_matches(['[', ']', '.', ',']));
    bare.is_some_and(|name| parts.paths.iter().any(|path| path == name))
}

fn identifier(word: &str) -> bool {
    let bare = word.trim_matches(|mark: char| !mark.is_alphanumeric() && mark != '+');
    bare == "UNLICENSED" || spdx::license_id(bare).is_some()
}
