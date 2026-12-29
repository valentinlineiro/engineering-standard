use crate::kit::banned::commented;

#[test]
fn shouldReportCodeWhenAStatementIsCommentedOut() {
    let expected: Vec<&str> = vec!["COM-1"];
    let result = commented("fn a() {\n    // let held = 1;\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportCodeWhenAFunctionIsCommentedOutOverLines() {
    let expected: Vec<&str> = vec!["COM-1"];
    let result = commented("// fn gone() {\n//     run();\n// }\nfn a() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassCodeWhenProseEndsInASemicolon() {
    let expected: Vec<&str> = Vec::new();
    let result = commented("// The first byte is the length;\nfn a() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassCodeWhenItIsAnExampleInDocumentation() {
    let expected: Vec<&str> = Vec::new();
    let result = commented("/// let held = 1;\nfn a() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassCommentWhenItIsInsideAString() {
    let expected: Vec<&str> = Vec::new();
    let result = commented("const A: &str = \"// let held = 1;\";\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportRestatementWhenItRepeatsTheName() {
    let expected: Vec<&str> = vec!["COM-1"];
    let result = commented("/// The unit name.\n#[must_use]\nfn unit_name() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportRestatementWhenTheNameIsAType() {
    let expected: Vec<&str> = vec!["COM-1"];
    let result = commented("// A held line\nstruct HeldLine;\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassCommentWhenItSaysMoreThanTheName() {
    let expected: Vec<&str> = Vec::new();
    let result = commented("/// The unit name, without its root.\nfn unit_name() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportBannerWhenItIsARunOfDashes() {
    let expected: Vec<&str> = vec!["COM-2"];
    let result = commented("// ----\nfn a() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportClosingCommentWhenItFollowsABrace() {
    let expected: Vec<&str> = vec!["COM-2"];
    let result = commented("fn a() {\n} // end of a\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportJournalWhenALineStartsWithADate() {
    let expected: Vec<&str> = vec!["COM-2"];
    let result = commented("// 2026-01-31 moved here\nfn a() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportAttributionWhenItNamesAnAuthor() {
    let expected: Vec<&str> = vec!["COM-2"];
    let result = commented("/* Written by Ada */\nfn a() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportWorkWhenItNamesNoIssue() {
    let expected: Vec<&str> = vec!["COM-2"];
    let result = commented("// TODO: split this\nfn a() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassWorkWhenItNamesAnIssue() {
    let expected: Vec<&str> = Vec::new();
    let result = commented("// HACK: see #12\nfn a() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassWorkWhenTheWordIsProse() {
    let expected: Vec<&str> = Vec::new();
    let result = commented("// A hack around the parser.\nfn a() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassCommentWhenTheBraceIsFollowedByCode() {
    let expected: Vec<&str> = Vec::new();
    let result = commented("fn a() {\n    if b { return } // guard\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportClosingCommentWhenACallCloses() {
    let expected: Vec<&str> = vec!["COM-2"];
    let result = commented("fn a() {\n    b(|| {\n    }); // end of b\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassBannerWhenItIsATableInDocumentation() {
    let expected: Vec<&str> = Vec::new();
    let result = commented("/// |-------|-----|\nfn a() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassBannerWhenTheRunIsInsideProse() {
    let expected: Vec<&str> = Vec::new();
    let result = commented("// Uses a `-----BEGIN KEY-----` header.\nfn a() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassCodeWhenItIsARoute() {
    let expected: Vec<&str> = Vec::new();
    let result = commented("// GET /users/{id}\nfn a() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassCodeWhenItIsAWordAndASemicolon() {
    let expected: Vec<&str> = Vec::new();
    let result = commented("// done;\nfn a() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassAttributionWhenTheSentenceGoesOn() {
    let expected: Vec<&str> = Vec::new();
    let result = commented("// Created by the factory, never by hand.\nfn a() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassJournalWhenItIsATimestamp() {
    let expected: Vec<&str> = Vec::new();
    let result = commented("// 2026-01-31T00:00:00Z is read as UTC.\nfn a() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportJournalWhenTheDateIsAListItem() {
    let expected: Vec<&str> = vec!["COM-2"];
    let result = commented("// - 2026-01-31 moved\nfn a() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassWorkWhenItNamesATicket() {
    let expected: Vec<&str> = Vec::new();
    let result = commented("// TODO(JIRA-123): split\nfn a() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassRestatementWhenItDocumentsTheModule() {
    let expected: Vec<&str> = Vec::new();
    let result = commented("//! Bans.\nmod bans;\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassRestatementWhenABlankLineSeparatesThem() {
    let expected: Vec<&str> = Vec::new();
    let result = commented("// Unit\n\nstruct Unit;\n");
    assert_eq!(result, expected);
}
