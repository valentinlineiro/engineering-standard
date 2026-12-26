use crate::kit::marks::{counted, production, tested};

#[test]
fn shouldReportSuppressionWhenItIsAnAllow() {
    let expected = 1;
    let result = production("#[allow(dead_code)]\nfn set() {}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSuppressionWhenItIsAnExpectationOfTheCrate() {
    let expected = 1;
    let result = production("#![expect(unused)]\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSuppressionWhenItIsAddedByCondition() {
    let expected = 1;
    let result =
        production("#[cfg_attr(\n    all(),\n    allow(dead_code)\n)]\nfn set() {}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSuppressionWhenItIsAFormatterSkip() {
    let expected = 1;
    let result = production("#[rustfmt::skip]\nfn set() {}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSuppressionWhenItIsAMutationSkip() {
    let expected = 1;
    let result = production("#[mutants::skip]\nfn set() {}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSuppressionWhenItIsACoverageSkip() {
    let expected = 1;
    let result = production("#[coverage(off)]\nfn set() {}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSuppressionWhenItIsASilencingComment() {
    let expected = 1;
    let result = production("// ast-grep-ignore\nfn set() {}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSuppressionWhenItIsInsideAMacro() {
    let expected = 1;
    let result = production("lazy! {\n    #[allow(dead_code)]\n    fn set() {}\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportCastWhenItTransmutes() {
    let expected = vec!["SUP-1 line 2".to_string()];
    let result =
        production("fn set(size: u8) {\n    unsafe { std::mem::transmute::<u8, i8>(size) };\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassAttributeWhenItRelaxesNothing() {
    let expected: Vec<String> = Vec::new();
    let result = production(
        "#[derive(Debug)]\n#[doc = \"allow\"]\npub struct Held;\nfn set() {\n    check!(found.expect(\"run\"));\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSkipWhenATestIsIgnored() {
    let expected = 1;
    let result = tested("#[test]\n#[ignore]\nfn shouldAWhenB() {}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSkipWhenATestIsIgnoredByCondition() {
    let expected = 1;
    let result = tested("#[test]\n#[cfg_attr(all(), ignore)]\nfn shouldAWhenB() {}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSkipWhenABodyIsLeftToDo() {
    let expected = 1;
    let result = tested("fn set() {\n    todo!()\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSkipWhenAMacroHoldsWorkToDo() {
    let expected = 1;
    let result = tested("fn set() {\n    check!(todo!());\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSkipWhenACommentAsksForAFix() {
    let expected = 1;
    let result = tested("// FIXME: #1\nfn set() {}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldPassSkipWhenItIsAnIteratorMethod() {
    let expected: Vec<String> = Vec::new();
    let result = tested("fn set() {\n    [1].iter().skip(1).count();\n}\n");
    assert_eq!(result, expected);
}

/// How many marks each of these production sources gets.
#[test]
fn shouldReportSuppressionWhenItIsRaw() {
    let expected = vec![1];
    let result = counted(&["#[r#allow(dead_code)]\nfn set() {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSuppressionWhenItIsInsideAMacroModule() {
    let expected = vec![1];
    let result = counted(&[
        "macro_rules! quiet {\n    () => {\n        mod held {\n            #![allow(dead_code)]\n        }\n    };\n}\n",
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSkipWhenTodoIsPathed() {
    let expected = 1;
    let result = tested("fn set() {\n    std::todo!()\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSkipWhenACaseIsIgnored() {
    let expected = 1;
    let result = tested("#[test_case(1 => ignore)]\nfn shouldAWhenB(held: u8) {}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTransmuteWhenTheCompilerChecksIt() {
    let expected = vec![0];
    let result = counted(&[
        "use zerocopy::transmute;\nfn set(size: u8) {\n    zerocopy::transmute!(size);\n}\n",
    ]);
    assert_eq!(result, expected);
}
