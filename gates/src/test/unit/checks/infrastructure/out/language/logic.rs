use crate::kit::marks::{Written, body, said, tested};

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
        "assert_eq!(if true { 1 } else { 2 }, 1);",
        "let kept = vec![match 1 { _ => 2 }];",
        "assert!({ for i in 0..3 {} true });",
        "assert!(vec![loop {}].is_empty());",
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
        "static ONCE: std::sync::Once = std::sync::Once::new();\n",
        "std::thread_local! {\n    static SEEN: u8 = 0;\n}\n",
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

#[test]
fn shouldPassStateWhenATypeOnlySharesLetters() {
    let expected: Vec<String> = Vec::new();
    let result =
        tested("static CELLAR: Cellar = Cellar;\nstatic HELD: BlockLocked = BlockLocked;\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassAssertionWhenOnlyAPatternHasACondition() {
    let expected: Vec<String> = Vec::new();
    let result = body("assert!(matches!(found, Some(kept) if kept > 0));");
    assert_eq!(result, expected);
}
