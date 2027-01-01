use crate::kit::{Line, Repo, conformant, messages, violation};

#[test]
fn shouldReportDifferenceWhenJourneyNameDiffers() {
    let expected = vec![violation(Line {
        rule: "DOC-7",
        path: "journeys",
        message: "differs from docs/product.md",
    })];
    let result = conformant()
        .with_journeys(&["J-1 Something else"])
        .violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportRepeatedIdWhenJourneysListItTwice() {
    let expected = vec![
        violation(Line {
            rule: "DOC-7",
            path: "journeys",
            message: "differs from docs/product.md",
        }),
        violation(Line {
            rule: "DOC-7",
            path: "journeys",
            message: "repeated id J-1",
        }),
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
