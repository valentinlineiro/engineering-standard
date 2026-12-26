use super::reach::TEST;
use crate::kit::reach::{Linked, linked, through};

#[test]
fn shouldReportTestWhenTheModuleIsARawIdentifier() {
    let expected = through("src/main/a/in/mod.rs");
    let result = linked(Linked {
        from: TEST,
        import: "use sample_app::a::r#in::go;",
        at: "src/main/a/in/mod.rs",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenAnImportedModuleLeadsToItsChild() {
    let expected = through("src/main/b/c.rs");
    let result = linked(Linked {
        from: TEST,
        import: "use sample_app::b;\nfn a() { b::c::go(); }",
        at: "src/main/b/c.rs",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenThePathStartsWithColons() {
    let expected = through("src/main/b/c.rs");
    let result = linked(Linked {
        from: TEST,
        import: "use ::sample_app::b::c::go;",
        at: "src/main/b/c.rs",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenCrateNamesAModuleOfItsLevel() {
    let expected = through("src/test/unit/b.rs");
    let result = linked(Linked {
        from: TEST,
        import: "use crate::b::go;",
        at: "src/test/unit/b.rs",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenSuperLeadsOutOfItsLevel() {
    let expected = through("src/test/kit/x.rs");
    let result = linked(Linked {
        from: TEST,
        import: "use super::kit::x::go;",
        at: "src/test/kit/x.rs",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenCrateLeadsOutOfItsLevel() {
    let expected = through("src/test/kit/x.rs");
    let result = linked(Linked {
        from: TEST,
        import: "use crate::kit::x::go;",
        at: "src/test/kit/x.rs",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenTheUnitCrateRootDoesIo() {
    let expected = through("src/test/unit/main.rs");
    let result = linked(Linked {
        from: TEST,
        import: "use crate::go;",
        at: "src/test/unit/main.rs",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTestWhenSuperInAnInlineModuleStaysInTheFile() {
    let expected = Vec::<String>::new();
    let result = linked(Linked {
        from: TEST,
        import: "mod inner { use super::T; }",
        at: "src/test/unit/mod.rs",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenSuperInAnInlineModuleLeavesTheFile() {
    let expected = through("src/test/unit/a/disk.rs");
    let result = linked(Linked {
        from: "src/test/unit/a/pure.rs",
        import: "mod inner { use super::super::disk::T; }",
        at: "src/test/unit/a/disk.rs",
    });
    assert_eq!(result, expected);
}
