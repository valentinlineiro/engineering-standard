use crate::kit::banned::Written;
use crate::kit::branching::{core, elsewhere, faults};

#[test]
fn shouldReportChainWhenFourFieldsAreRead() {
    let expected: Vec<&str> = vec!["DEM-1"];
    let result = core("fn read(held: Held) {\n    held.a.b.c.d;\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassChainWhenThreeFieldsAreRead() {
    let expected: Vec<&str> = Vec::new();
    let result = core("fn read(held: Held) {\n    held.a.b.c.len();\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportChainWhenACallStandsBetween() {
    let expected: Vec<&str> = vec!["DEM-1"];
    let result = core("fn read(held: Held) {\n    held.a.b.first().c.d[0];\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportChainWhenItIsInsideAMacro() {
    let expected: Vec<&str> = vec!["DEM-1"];
    let result = core("fn read(held: Held) {\n    check!(held.a.b.c.d);\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassChainWhenAnAdapterReadsIt() {
    let expected: Vec<&str> = Vec::new();
    let result = faults(Written {
        path: "src/main/a/infrastructure/out/b/c.rs",
        text: "fn read(held: Held) {\n    held.a.b.c.d;\n}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportBranchWhenAMatchNamesAVariant() {
    let expected: Vec<&str> = vec!["OCP-1"];
    let result = core(
        "enum Kind {\n    One,\n    Two { size: u8 },\n}\nfn read(kind: Kind) {\n    match kind {\n        Kind::One => (),\n        _ => (),\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportBranchWhenAPatternHasFields() {
    let expected: Vec<&str> = vec!["OCP-1"];
    let result = core(
        "enum Kind {\n    One,\n    Two { size: u8 },\n}\nfn read(kind: Kind) {\n    if let Kind::Two { .. } = kind {}\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportBranchWhenVariantsAreCompared() {
    let expected: Vec<&str> = vec!["OCP-1"];
    let result = core(
        "enum Kind {\n    One,\n    Two { size: u8 },\n}\nfn read(kind: Option<&Kind>) -> bool {\n    kind == Some(&Kind::One)\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportBranchWhenMatchesNamesAVariant() {
    let expected: Vec<&str> = vec!["OCP-1"];
    let result = core(
        "enum Kind {\n    One,\n    Two { size: u8 },\n}\nfn read(kind: Kind) -> bool {\n    matches!(kind, Kind::One | Kind::Two { .. })\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportBranchWhenLetElseNamesAVariant() {
    let expected: Vec<&str> = vec!["OCP-1"];
    let result = core(
        "enum Kind {\n    One,\n    Two { size: u8 },\n}\nfn read(kind: Kind) {\n    let Kind::One = kind else { return };\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassBranchWhenTheEnumerationBranchesOnItself() {
    let expected: Vec<&str> = Vec::new();
    let result = core(
        "enum Kind {\n    One,\n    Two { size: u8 },\n}\nimpl Kind {\n    fn one(&self) -> bool {\n        matches!(self, Kind::One)\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassBranchWhenATraitImplementationBranches() {
    let expected: Vec<&str> = Vec::new();
    let result = core(
        "enum Kind {\n    One,\n    Two { size: u8 },\n}\nimpl Held for Kind {\n    fn one(&self) -> bool {\n        match self {\n            Self::One => true,\n            _ => false,\n        }\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassBranchWhenTheEnumerationIsNotOwn() {
    let expected: Vec<&str> = Vec::new();
    let result = core("fn read(order: Ordering) -> bool {\n    order == Ordering::Less\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassBranchWhenAVariantIsOnlyPassed() {
    let expected: Vec<&str> = Vec::new();
    let result = core(
        "enum Kind {\n    One,\n    Two { size: u8 },\n}\nfn read(kept: Held) -> bool {\n    kept == held(Kind::One)\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportBranchWhenATypeIsTested() {
    let expected: Vec<&str> = vec!["OCP-1"];
    let result =
        core("fn read(held: &dyn Held) -> bool {\n    held.downcast_ref::<u8>().is_some()\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportHandlingWhenAResultIsMatchedAmongOthers() {
    let expected: Vec<&str> = vec!["FUN-1"];
    let result = core(
        "fn read() -> u8 {\n    let held = load();\n    match held {\n        Ok(found) => found,\n        Err(_) => 0,\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportHandlingWhenAnErrorIsTranslatedAmongOthers() {
    let expected: Vec<&str> = vec!["FUN-1"];
    let result = core(
        "fn read() -> Result<u8, Fault> {\n    let held = load().map_err(fault)?;\n    Ok(held)\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportHandlingWhenLetElseTakesAResult() {
    let expected: Vec<&str> = vec!["FUN-1"];
    let result =
        core("fn read() {\n    let Ok(held) = load() else { return };\n    keep(held);\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassHandlingWhenItIsTheOnlyStatement() {
    let expected: Vec<&str> = Vec::new();
    let result = core(
        "fn read() -> u8 {\n    // Absent counts as none.\n    match load() {\n        Ok(found) => found,\n        Err(_) => 0,\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassHandlingWhenTheErrorIsPropagated() {
    let expected: Vec<&str> = Vec::new();
    let result =
        core("fn read() -> Result<u8, Fault> {\n    let held = load()?;\n    Ok(held)\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassHandlingWhenANestedFunctionHoldsIt() {
    let expected: Vec<&str> = Vec::new();
    let result = core(
        "fn read() {\n    fn loaded() -> bool {\n        if let Ok(_) = load() {}\n    }\n    loaded();\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassBranchWhenAnotherProductDeclaresTheName() {
    let expected: Vec<&str> = Vec::new();
    let result = elsewhere(Written {
        path: "other/src/main/a/domain/b.rs",
        text: "enum Ordering {\n    Less,\n}\n",
    });
    assert_eq!(result, expected);
}
