use super::{Document, Finding, Parts, Section, Violation};

const PATH: &str = "README.md";
const DESCRIPTION_LIMIT: usize = 120;
const CONTENTS_FROM_LINES: usize = 100;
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
    found.extend(license(readme));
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
    let Some(title) = readme.sections.first().filter(|first| first.level == 1) else {
        return vec![finding("missing title".to_string())];
    };
    let problem = match description(title) {
        None => "missing short description",
        Some(line) if line.starts_with('>') => "short description is a quote",
        Some(line) if line.chars().count() >= DESCRIPTION_LIMIT => {
            "short description of 120 characters or more"
        }
        Some(_) => return Vec::new(),
    };
    vec![finding(problem.to_string())]
}

fn description(title: &Section) -> Option<&str> {
    let intro = title.body.lines().take_while(|line| !line.starts_with('#'));
    let mut text = intro.map(str::trim).filter(|line| !line.is_empty());
    text.find(|line| !line.starts_with("![") && !line.starts_with("[!["))
}

fn missing(parts: &Parts) -> Vec<Violation> {
    let readme = parts.document(PATH);
    let code: &[&str] = if parts.has_code() {
        &["Install", "Usage"]
    } else {
        &[]
    };
    let required = code.iter().chain(&["Contributing", "License"]);
    required
        .filter(|title| readme.and_then(|found| found.section(title)).is_none())
        .map(|title| finding(format!("missing section {title}")))
        .collect()
}

fn titles(readme: &Document) -> impl Iterator<Item = &str> {
    let level_two = readme.sections.iter().filter(|section| section.level == 2);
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
    let last = titles(readme).last();
    if readme.section("License").is_some() && last != Some("License") {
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
    let listed = titles(readme).skip_while(|title| *title != "Table of Contents");
    listed
        .skip(1)
        .filter(|title| !table.body.contains(&format!("[{title}]")))
        .map(|title| finding(format!("table of contents misses {title}")))
        .collect()
}

fn license(readme: &Document) -> Option<Violation> {
    let body = &readme.section("License")?.body;
    let named = body.contains("SEE LICENSE IN ") || body.split_whitespace().any(identifier);
    let owned = ["©", "(c)", "Copyright"]
        .iter()
        .any(|mark| body.contains(mark));
    let problem = "License lacks an identifier or an owner".to_string();
    (!(named && owned)).then(|| finding(problem))
}

fn identifier(word: &str) -> bool {
    let bare = word.trim_matches(|mark: char| !mark.is_alphanumeric() && mark != '+');
    bare == "UNLICENSED" || spdx::license_id(bare).is_some()
}
