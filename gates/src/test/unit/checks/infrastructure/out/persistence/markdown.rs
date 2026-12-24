use gate::checks::infrastructure::out::persistence::markdown::{Source, parse};

const PAGE: &str = "---\nstatus: proposed\ndate: 2026-01-01\n---\n# T\n\n```\n# not a heading [x](no.md)\n```\n\n## A\n\n[a](a.md)\n\n### B\n\nb\n\n## C\n";

fn page() -> Source {
    Source {
        path: "p.md".to_string(),
        text: PAGE.to_string(),
    }
}

#[test]
fn shouldListHeadingsWhenPageHasFrontMatterAndCode() {
    let expected = vec!["T", "A", "B", "C"];
    let result = parse(page())
        .outline
        .sections
        .into_iter()
        .map(|section| section.title)
        .collect::<Vec<_>>();
    assert_eq!(result, expected);
}

#[test]
fn shouldKeepSubsectionsInBodyWhenSectionHasThem() {
    let expected = Some("\n[a](a.md)\n\n### B\n\nb\n\n".to_string());
    let result = parse(page())
        .section("A")
        .map(|section| section.body.raw.clone());
    assert_eq!(result, expected);
}

#[test]
fn shouldListLinksWhenPageHasThemOutsideCode() {
    let expected = vec!["a.md".to_string()];
    let result = parse(page()).outline.links;
    assert_eq!(result, expected);
}
