use crate::kit::reach::{Written, found, through};

pub const TEST: &str = "src/test/unit/a.rs";
const IO: &str = "use std::fs;\n";

#[test]
fn shouldReportTestWhenItNamesIoItself() {
    let expected = through(TEST);
    let result = found(&[Written {
        path: TEST,
        text: "#[test]\nfn shouldAWhenB() {\n    std::fs::read(\"a\");\n}\n",
    }]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenAUnitImportedByThePackageDoesIo() {
    let expected = through("src/main/b/c.rs");
    let result = found(&[
        Written {
            path: TEST,
            text: "use sample_app::b::c::Held;\n#[test]\nfn shouldAWhenB() {}\n",
        },
        Written {
            path: "src/main/b/c.rs",
            text: IO,
        },
    ]);
    assert_eq!(result, expected);
}

const TWO_STEPS: [Written<'static>; 4] = [
    Written {
        path: TEST,
        text: "use sample_app::b::Held;\n#[test]\nfn shouldAWhenB() {}\n",
    },
    Written {
        path: "src/main/b/mod.rs",
        text: "mod c;\npub use c::Held;\n",
    },
    Written {
        path: "src/main/b/c.rs",
        text: "use crate::d::Kept;\n",
    },
    Written {
        path: "src/main/d.rs",
        text: IO,
    },
];

#[test]
fn shouldReportTestWhenIoIsTwoStepsAway() {
    let expected = through("src/main/d.rs");
    let result = found(&TWO_STEPS);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenTheCrateRootDoesIo() {
    let expected = through("src/main/lib.rs");
    let result = found(&[
        Written {
            path: TEST,
            text: "use sample_app::Held;\n#[test]\nfn shouldAWhenB() {}\n",
        },
        Written {
            path: "src/main/lib.rs",
            text: IO,
        },
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenTheKitDoesIo() {
    let expected = through("src/test/kit/scratch.rs");
    let result = found(&[
        Written {
            path: TEST,
            text: "use crate::kit::scratch::empty;\n#[test]\nfn shouldAWhenB() {}\n",
        },
        Written {
            path: "src/test/kit/scratch.rs",
            text: IO,
        },
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenAParentModuleDoesIo() {
    let expected = through("src/test/unit/b/mod.rs");
    let result = found(&[
        Written {
            path: "src/test/unit/b/c.rs",
            text: "use super::held;\n#[test]\nfn shouldAWhenB() {}\n",
        },
        Written {
            path: "src/test/unit/b/mod.rs",
            text: "mod c;\nuse std::fs;\n",
        },
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTestWhenUnitsImportEachOtherWithoutIo() {
    let expected: Vec<String> = Vec::new();
    let result = found(&[
        Written {
            path: TEST,
            text: "use sample_app::b::Held;\n#[test]\nfn shouldAWhenB() {}\n",
        },
        Written {
            path: "src/main/b.rs",
            text: "use crate::c::Kept;\n",
        },
        Written {
            path: "src/main/c.rs",
            text: "use crate::b::Held;\n",
        },
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTestWhenItIsAnIntegrationTest() {
    let expected: Vec<String> = Vec::new();
    let result = found(&[Written {
        path: "src/test/it/a.rs",
        text: "use std::fs;\n#[test]\nfn shouldAWhenB() {}\n",
    }]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenTheLibraryHasItsOwnName() {
    let expected = through("src/main/b.rs");
    let result = found(&[
        Written {
            path: TEST,
            text: "use infra::b::go;\n#[test]\nfn shouldAWhenB() {}\n",
        },
        Written {
            path: "other/Cargo.toml",
            text: "[package]\nname = \"wrapped\"\n[lib]\nname = \"infra\"\n",
        },
        Written {
            path: "other/src/main/b.rs",
            text: "use std::fs;\n",
        },
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenAPulledFileDoesIo() {
    let expected = through("src/test/kit/scratch.rs");
    let result = found(&[
        Written {
            path: TEST,
            text: "use crate::scratch::empty;\n#[test]\nfn shouldAWhenB() {}\n",
        },
        Written {
            path: "src/test/unit/main.rs",
            text: "#[path = \"../kit/scratch.rs\"]\nmod scratch;\n",
        },
        Written {
            path: "src/test/kit/scratch.rs",
            text: "use std::fs;\n",
        },
    ]);
    assert_eq!(result, expected);
}
