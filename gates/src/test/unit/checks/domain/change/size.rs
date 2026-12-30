use crate::kit::messages;
use gate::checks::domain::change::{Change, Parts, Size};

fn changing(sizes: &[(&str, usize)]) -> Change {
    let sizes = sizes.iter().map(|&(path, lines)| Size {
        path: path.to_string(),
        lines,
    });
    Change::new(Parts {
        paths: Vec::new(),
        records: Vec::new(),
        control: Vec::new(),
        sizes: sizes.collect(),
    })
}

#[test]
fn shouldReportNothingWhenTheSizeIsTheLimit() {
    let expected: Vec<String> = Vec::new();
    let result = messages(
        changing(&[("a.rs", 600), ("b.md", 400)])
            .oversize()
            .violations,
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheSizeWhenItIsOverTheLimit() {
    let expected = vec!["1001 lines, limit 1000"];
    let result = messages(
        changing(&[("a.rs", 600), ("b.md", 401)])
            .oversize()
            .violations,
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldNotCountWhenTheFileIsARecordOrAList() {
    let expected: Vec<String> = Vec::new();
    let sizes = [
        ("changes/63", 900),
        ("pending-rules", 900),
        ("exceptions", 900),
    ];
    let result = messages(changing(&sizes).oversize().violations);
    assert_eq!(result, expected);
}

#[test]
fn shouldCountWhenTheFileUnderChangesIsMarkdown() {
    let expected = vec!["1001 lines, limit 1000"];
    let result = messages(
        changing(&[("changes/notes.md", 1001)])
            .oversize()
            .violations,
    );
    assert_eq!(result, expected);
}
