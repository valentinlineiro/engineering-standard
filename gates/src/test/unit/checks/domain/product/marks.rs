use super::product;
use gate::checks::domain::product::marks;

struct Written<'held> {
    path: &'held str,
    text: &'held str,
}

/// The rule and line of each mark of a unit at this path with this text.
fn said(found: Written<'_>) -> Vec<String> {
    let Written { path, text } = found;
    let violations = marks(&product(&[(found.path, found.text)]))
        .violations
        .into_iter();
    let line = |message: &str| message.split(':').next().unwrap_or_default().to_string();
    violations
        .map(|found| format!("{} {}", found.rule, line(&found.message)))
        .collect()
}

fn production(text: &str) -> Vec<String> {
    said(Written {
        path: "src/main/a.rs",
        text,
    })
}

fn tested(text: &str) -> Vec<String> {
    said(Written {
        path: "src/test/unit/a.rs",
        text,
    })
}

#[test]
fn shouldReportAllowWhenItIsWrittenOrAddedByCondition() {
    let written = [
        "#[allow(dead_code)]\nfn set() {}\n",
        "#![expect(unused)]\n",
        "#[cfg_attr(\n    all(),\n    allow(dead_code)\n)]\nfn set() {}\n",
        "#[rustfmt::skip]\nfn set() {}\n",
        "#[mutants::skip]\nfn set() {}\n",
        "#[coverage(off)]\nfn set() {}\n",
        "// ast-grep-ignore\nfn set() {}\n",
        "lazy! {\n    #[allow(dead_code)]\n    fn set() {}\n}\n",
    ];
    let expected = vec![1; written.len()];
    let result: Vec<usize> = written.iter().map(|text| production(text).len()).collect();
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
    let text = "#[derive(Debug)]\n#[doc = \"allow\"]\npub struct Held;\nfn set() {\n    check!(found.expect(\"run\"));\n}\n";
    let result = production(text);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSkipWhenATestIsIgnoredOrLeftForLater() {
    let written = [
        "#[test]\n#[ignore]\nfn shouldAWhenB() {}\n",
        "#[test]\n#[cfg_attr(all(), ignore)]\nfn shouldAWhenB() {}\n",
        "fn set() {\n    todo!()\n}\n",
        "fn set() {\n    check!(todo!());\n}\n",
        "// FIXME: #1\nfn set() {}\n",
    ];
    let expected = vec![1; written.len()];
    let result: Vec<usize> = written.iter().map(|text| tested(text).len()).collect();
    assert_eq!(result, expected);
}

#[test]
fn shouldPassSkipWhenItIsAnIteratorMethod() {
    let expected: Vec<String> = Vec::new();
    let result = tested("fn set() {\n    [1].iter().skip(1).count();\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNumberWhenItIsOutsideAConstant() {
    let written = [
        "fn set() {\n    wait(30);\n}\n",
        "struct Held {\n    bytes: [u8; 32],\n}\n",
        "fn set() {\n    check!(size > 2.5);\n}\n",
        "fn set(size: i8) {\n    match size { 2..=9 => (), _ => () }\n}\n",
    ];
    let expected = vec![1, 1, 1, 2];
    let result: Vec<usize> = written.iter().map(|text| production(text).len()).collect();
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNumberWhenItIsNamedATupleIndexOrZero() {
    let expected: Vec<String> = Vec::new();
    let text = "const SIZE: [u8; 32] = [7; 32];\nstatic MOST: u8 = 9;\nenum Held {\n    Full = 2,\n}\nfn set(held: (u8, u8, u8)) {\n    let size = held.2 + 0 + 1u8 + 0x01 - 1;\n    check!(held.2 > -1);\n}\n";
    let result = production(text);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNumberWhenItIsInATest() {
    let expected: Vec<String> = Vec::new();
    let result = tested("fn set() {\n    wait(30);\n}\n");
    assert_eq!(result, expected);
}

/// How many marks each of these production sources gets.
fn counted(written: &[&str]) -> Vec<usize> {
    written.iter().map(|text| production(text).len()).collect()
}

#[test]
fn shouldReportAllowWhenItIsRawOrInsideAMacroModule() {
    let written = [
        "#[r#allow(dead_code)]\nfn set() {}\n",
        "macro_rules! quiet {\n    () => {\n        mod held {\n            #![allow(dead_code)]\n        }\n    };\n}\n",
    ];
    let expected = vec![1, 1];
    let result = counted(&written);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNumberWhenOnlyItsSurroundingsAreNamed() {
    let written = [
        "enum Held {\n    Bytes([u8; 32]),\n}\n",
        "const RUN: fn(u64) -> u64 = |held| held * 86400;\n",
        "static RUN: () = {\n    fn set() {\n        wait(30);\n    }\n};\n",
    ];
    let expected = vec![1, 1, 1];
    let result = counted(&written);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNumberWhenAMacroBodyOrParameterNamesIt() {
    let written = [
        "struct Ring<const SIZE: usize = 32>;\n",
        "thread_local! {\n    static LIMIT: u32 = const { 42 };\n}\n",
        "lazy! {\n    const WAIT: [u8; 2] = [30, 31];\n}\n",
        "lazy! {\n    #[repr(align(64))]\n    enum Held {\n        Left = 7,\n    }\n}\n",
    ];
    let expected = vec![0; written.len()];
    let result = counted(&written);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSkipWhenItIsAPathedTodoOrAnIgnoredCase() {
    let written = [
        "fn set() {\n    std::todo!()\n}\n",
        "#[test_case(1 => ignore)]\nfn shouldAWhenB(held: u8) {}\n",
    ];
    let expected = vec![1, 1];
    let result: Vec<usize> = written.iter().map(|text| tested(text).len()).collect();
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

/// The marks of a unit test whose only test has this body.
fn body(text: &str) -> Vec<String> {
    tested(&format!("#[test]\nfn shouldAWhenB() {{\n{text}\n}}\n"))
}

#[test]
fn shouldReportFlowWhenAUnitTestLoops() {
    let written = [
        "for i in 0..1 {}",
        "while false {}",
        "loop {}",
        "if true {}",
        "match 1 { _ => () }",
        "let Some(found) = None::<u8> else { return };",
        "let kept = || if true { 1 } else { 0 };",
    ];
    let expected = vec!["UT-4 line 3".to_string(); written.len()];
    let result: Vec<String> = written.iter().flat_map(|text| body(text)).collect();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportStateWhenAUnitTestHoldsIt() {
    let written = [
        "static mut COUNT: u8 = 0;\n",
        "static SEEN: std::sync::Mutex<u8> = std::sync::Mutex::new(0);\n",
        "static SEEN: AtomicUsize = AtomicUsize::new(0);\n",
        "thread_local! {\n    static SEEN: u8 = 0;\n}\n",
        "mod held {\n    static SEEN: OnceLock<u8> = OnceLock::new();\n}\n",
    ];
    let expected = vec![1; written.len()];
    let result: Vec<usize> = written.iter().map(|text| tested(text).len()).collect();
    assert_eq!(result, expected);
}

#[test]
fn shouldPassFlowWhenItIsAnIntegrationTest() {
    let expected: Vec<String> = Vec::new();
    let result = said(Written {
        path: "src/test/it/a.rs",
        text: "#[test]\nfn shouldAWhenB() {\n    for i in 0..1 {}\n}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldPassFlowWhenItIsOutsideATestBody() {
    let expected: Vec<String> = Vec::new();
    let result =
        tested("static NAMES: [&str; 1] = [\"a\"];\nfn walk() {\n    for i in 0..1 {}\n}\n");
    assert_eq!(result, expected);
}
