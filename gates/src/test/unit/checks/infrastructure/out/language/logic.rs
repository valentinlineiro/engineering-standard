use crate::kit::marks::{Written, body, said, tested};

#[test]
fn shouldReportFlowWhenAForLoops() {
    let expected = vec!["UT-4 line 3".to_string()];
    let result = body("for i in 0..1 {}");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFlowWhenAWhileLoops() {
    let expected = vec!["UT-4 line 3".to_string()];
    let result = body("while false {}");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFlowWhenALoopRuns() {
    let expected = vec!["UT-4 line 3".to_string()];
    let result = body("loop {}");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFlowWhenAnIfBranches() {
    let expected = vec!["UT-4 line 3".to_string()];
    let result = body("if true {}");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFlowWhenAMatchBranches() {
    let expected = vec!["UT-4 line 3".to_string()];
    let result = body("match 1 { _ => () }");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFlowWhenALetElseBranches() {
    let expected = vec!["UT-4 line 3".to_string()];
    let result = body("let Some(found) = None::<u8> else { return };");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFlowWhenAClosureBranches() {
    let expected = vec!["UT-4 line 3".to_string()];
    let result = body("let kept = || if true { 1 } else { 0 };");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFlowWhenAnOperandBranches() {
    let expected = vec!["UT-4 line 3".to_string()];
    let result = body("assert_eq!(if true { 1 } else { 2 }, 1);");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFlowWhenAListHoldsAMatch() {
    let expected = vec!["UT-4 line 3".to_string()];
    let result = body("let kept = vec![match 1 { _ => 2 }];");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFlowWhenAnAssertionLoops() {
    let expected = vec!["UT-4 line 3".to_string()];
    let result = body("assert!({ for i in 0..3 {} true });");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFlowWhenAnAssertedListLoops() {
    let expected = vec!["UT-4 line 3".to_string()];
    let result = body("assert!(vec![loop {}].is_empty());");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportStateWhenItIsAMutableStatic() {
    let expected = 1;
    let result = tested("static mut COUNT: u8 = 0;\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportStateWhenItIsALock() {
    let expected = 1;
    let result = tested("static SEEN: std::sync::Mutex<u8> = std::sync::Mutex::new(0);\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportStateWhenItIsAnAtomic() {
    let expected = 1;
    let result = tested("static SEEN: AtomicUsize = AtomicUsize::new(0);\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportStateWhenItIsASingleRun() {
    let expected = 1;
    let result = tested("static ONCE: std::sync::Once = std::sync::Once::new();\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportStateWhenItIsThreadLocalByPath() {
    let expected = 1;
    let result = tested("std::thread_local! {\n    static SEEN: u8 = 0;\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportStateWhenItIsThreadLocal() {
    let expected = 1;
    let result = tested("thread_local! {\n    static SEEN: u8 = 0;\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportStateWhenItIsInsideAModule() {
    let expected = 1;
    let result = tested("mod held {\n    static SEEN: OnceLock<u8> = OnceLock::new();\n}\n").len();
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
