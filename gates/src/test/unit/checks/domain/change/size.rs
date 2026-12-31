use crate::kit::messages;
use gate::checks::domain::change::{Change, Parts, Records, Size};

fn changing(sizes: &[(&str, usize)]) -> Change {
    let sizes = sizes.iter().map(|&(path, lines)| Size {
        path: path.to_string(),
        lines,
        added: true,
        deleted: false,
    });
    sized(sizes.collect())
}

fn sized(sizes: Vec<Size>) -> Change {
    Change::new(Parts {
        paths: Vec::new(),
        records: Records::default(),
        control: Vec::new(),
        sizes,
    })
}

const UNCOUNTED: [(&str, usize); 3] = [
    ("changes/63", 1900),
    ("pending-rules", 900),
    ("exceptions", 900),
];

const TWO_RECORDS: [(&str, usize); 2] = [("changes/63", 600), ("changes/64", 600)];

fn edited() -> Size {
    Size {
        path: "changes/63".to_string(),
        lines: 1001,
        added: false,
        deleted: false,
    }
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
    let result = messages(changing(&UNCOUNTED).oversize().violations);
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

#[test]
fn shouldCountWhenMoreThanOneFileIsAddedUnderChanges() {
    let expected = vec!["1200 lines, limit 1000"];
    let result = messages(changing(&TWO_RECORDS).oversize().violations);
    assert_eq!(result, expected);
}

#[test]
fn shouldCountWhenTheFileUnderChangesWasNotAdded() {
    let expected = vec!["1001 lines, limit 1000"];
    let result = messages(sized(vec![edited()]).oversize().violations);
    assert_eq!(result, expected);
}
