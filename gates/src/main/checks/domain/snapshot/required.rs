use super::{Document, Finding, Parts, Violation};

const PLACEHOLDER: &str = "{{fill:";
const QUOTED: &str = "`{{fill:";
/// A document and the headings it must have.
struct Required {
    path: &'static str,
    headings: &'static [&'static str],
}

const DOCUMENTS: [Required; 3] = [
    Required {
        path: "docs/development.md",
        headings: &[
            "Context and Scope",
            "Deployment View",
            "Cross-cutting Concepts",
            "Risks and Technical Debts",
        ],
    },
    Required {
        path: "docs/product.md",
        headings: &[
            "Business Goals",
            "Stakeholder",
            "Scope",
            "Non-goals",
            "Quality Requirements",
            "Constraints",
            "Domain Terminology",
            "Risks & Assumptions",
            "Critical Journeys",
        ],
    },
    Required {
        path: "docs/roadmap.md",
        headings: &["Roadmap"],
    },
];
const RECORD: [&str; 3] = [
    "Context and Problem Statement",
    "Considered Options",
    "Decision Outcome",
];

struct Expected<'held> {
    document: &'held Document,
    headings: &'held [&'held str],
}

pub fn check(parts: &Parts) -> Vec<Violation> {
    let mut found = documents(parts);
    let records = parts.documents.iter().filter(|kept| kept.is_record());
    found.extend(records.flat_map(record));
    let product = parts.document("docs/product.md");
    found.extend(product.into_iter().flat_map(identified));
    found.extend(templated(parts));
    found
}

fn documents(parts: &Parts) -> Vec<Violation> {
    let checked = |&Required { path, headings }: &Required| match parts.document(path) {
        Some(document) => headed(Expected { document, headings }),
        None => vec![finding(Finding {
            path,
            message: "missing document".to_string(),
        })],
    };
    DOCUMENTS.iter().flat_map(checked).collect()
}

fn templated(parts: &Parts) -> Vec<Violation> {
    let checked = parts.documents.iter().filter(|kept| is_checked(kept));
    let unfilled = checked.filter(|kept| is_unfilled(&kept.text));
    let report = |document: &Document| {
        finding(Finding {
            path: &document.path,
            message: "template text".to_string(),
        })
    };
    unfilled.map(report).collect()
}

fn is_unfilled(text: &str) -> bool {
    let unquoted = text.replace(QUOTED, "");
    unquoted.contains(PLACEHOLDER)
}

fn is_checked(document: &Document) -> bool {
    let path = document.path.as_str();
    let listed = DOCUMENTS.iter().any(|entry| entry.path == path);
    listed || path == "README.md" || document.is_record()
}

fn finding(found: Finding) -> Violation {
    found.under("DOC-2")
}

fn headed(expected: Expected) -> Vec<Violation> {
    let document = expected.document;
    let problem = |title: &&str| {
        let message = match document.section(title) {
            None => format!("missing heading {title}"),
            Some(section) if section.body.content.trim().is_empty() => {
                format!("empty section {title}")
            }
            Some(_) => return None,
        };
        let path = &document.path;
        Some(finding(Finding { path, message }))
    };
    expected.headings.iter().filter_map(problem).collect()
}

fn record(document: &Document) -> Vec<Violation> {
    let headings = &RECORD;
    let mut found = headed(Expected { document, headings });
    let absent = finding(Finding {
        path: &document.path,
        message: "record without status".to_string(),
    });
    found.extend(document.status().is_none().then_some(absent));
    found
}

/// A section and the ids it must hold.
struct Identified {
    title: &'static str,
    prefix: &'static str,
    kind: &'static str,
}

fn identified(document: &Document) -> Vec<Violation> {
    let kinds = [
        Identified {
            title: "Business Goals",
            prefix: "G-",
            kind: "goal",
        },
        Identified {
            title: "Critical Journeys",
            prefix: "J-",
            kind: "journey",
        },
    ];
    let problem = |asked: Identified| {
        let Identified {
            title,
            prefix,
            kind,
        } = asked;
        let section = document.section(title)?;
        let named = section.has_id(prefix);
        let message = format!("no {kind} id");
        let path = &document.path;
        (!named).then(|| finding(Finding { path, message }))
    };
    kinds.into_iter().filter_map(problem).collect()
}
