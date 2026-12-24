use crate::kit::{Repo, conformant, messages, violation};

#[test]
fn shouldReportDifferenceWhenJourneyNameDiffers() {
    let expected = vec![violation((
        "DOC-7",
        "journeys",
        "differs from docs/product.md",
    ))];
    let result = conformant()
        .with_journeys(&["J-1 Something else"])
        .violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportRepeatedIdWhenJourneysListItTwice() {
    let expected = vec![
        violation(("DOC-7", "journeys", "differs from docs/product.md")),
        violation(("DOC-7", "journeys", "repeated id J-1")),
    ];
    let result = conformant()
        .with_journeys(&["J-1 A thing is done"; 2])
        .violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenBothListsEndInAPeriod() {
    let expected: Vec<&str> = Vec::new();
    let result = messages(
        conformant()
            .with_journeys(&["J-1 A thing is done."])
            .violations(),
    );
    assert_eq!(result, expected);
}
