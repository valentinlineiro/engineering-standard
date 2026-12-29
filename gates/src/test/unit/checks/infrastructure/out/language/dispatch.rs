use crate::kit::branching::core;

#[test]
fn shouldPassTypeTestWhenAFieldIsNamedAlike() {
    let expected: Vec<&str> = Vec::new();
    let result = core(
        "struct Event {\n    type_id: u32,\n}\nfn read(event: Event) {\n    keep(event.type_id);\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTypeTestWhenAnOwnTypeIsNamedAny() {
    let expected: Vec<&str> = Vec::new();
    let result = core("struct Any;\nfn read() -> Any {\n    Any\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTypeTestWhenATypeIdIsAsked() {
    let expected: Vec<&str> = vec!["OCP-1"];
    let result = core("fn read(held: Held) {\n    keep(TypeId::of::<u8>());\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTypeTestWhenAnErrorIsAskedItsType() {
    let expected: Vec<&str> = vec!["OCP-1"];
    let result = core("fn read(held: Held) {\n    keep(held.is::<NotFound>());\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTypeTestWhenATypeNameIsAsked() {
    let expected: Vec<&str> = vec!["OCP-1"];
    let result = core("fn read(held: Held) {\n    keep(std::any::type_name::<u8>());\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTypeTestWhenAnyIsHeld() {
    let expected: Vec<&str> = vec!["OCP-1"];
    let result = core("fn read(held: &dyn Any) {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassBranchWhenAMacroOfItsOwnMethodBranches() {
    let expected: Vec<&str> = Vec::new();
    let result = core(
        "enum Kind {\n    One,\n    Two { size: u8 },\n}\nimpl Named for Kind {\n    fn read(&self) {\n        debug_assert!(*self != Kind::Two);\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassBranchWhenAMacroOfItsOwnMethodMatches() {
    let expected: Vec<&str> = Vec::new();
    let result = core(
        "enum Kind {\n    One,\n    Two { size: u8 },\n}\nimpl Named for Kind {\n    fn read(&self) {\n        write!(out, \"{}\", match self { Kind::One => 1, _ => 2 });\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassBranchWhenAReferenceImplementsTheTrait() {
    let expected: Vec<&str> = Vec::new();
    let result = core(
        "enum Kind {\n    One,\n    Two { size: u8 },\n}\nimpl Named for &Kind {\n    fn read(&self) {\n        matches!(self, Kind::One);\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassBranchWhenAGuardOnlyPassesAVariant() {
    let expected: Vec<&str> = Vec::new();
    let result = core(
        "enum Kind {\n    One,\n    Two { size: u8 },\n}\nfn read(kind: Kind) {\n    match held {\n        Some(found) if found.takes(Kind::One) => (),\n        _ => (),\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassBranchWhenAMatchesGuardPassesAVariant() {
    let expected: Vec<&str> = Vec::new();
    let result = core(
        "enum Kind {\n    One,\n    Two { size: u8 },\n}\nfn read(kind: Kind) {\n    keep(matches!(held, Some(found) if found.takes(Kind::One)));\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportBranchWhenAPathHasATurbofish() {
    let expected: Vec<&str> = vec!["OCP-1"];
    let result = core(
        "enum Kind {\n    One,\n    Two { size: u8 },\n}\nfn read(kind: Kind) {\n    keep(matches!(kind, Kind::<u8>::One));\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportBranchWhenAVariantWithFieldsIsCompared() {
    let expected: Vec<&str> = vec!["OCP-1"];
    let result = core(
        "enum Kind {\n    One,\n    Two { size: u8 },\n}\nfn read(kind: Kind) {\n    keep(kind == Kind::Two { size: 1 });\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportBranchWhenVariantsAreComparedAsNumbers() {
    let expected: Vec<&str> = vec!["OCP-1"];
    let result = core(
        "enum Kind {\n    One,\n    Two { size: u8 },\n}\nfn read(kind: Kind) {\n    keep(kind as u8 == Kind::One as u8);\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportBranchWhenAComparedVariantIsBoxed() {
    let expected: Vec<&str> = vec!["OCP-1"];
    let result = core(
        "enum Kind {\n    One,\n    Two { size: u8 },\n}\nfn read(kind: Kind) {\n    keep(kind == Box::new(Kind::One));\n}\n",
    );
    assert_eq!(result, expected);
}
