use crate::compiled::{File, Layout};
use crate::unfixed::{Fixed, unfixed};

const MANIFEST: File = File {
    path: "Cargo.toml",
    text: "[package]\nname = \"sample\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\
           [lib]\npath = \"src/main/lib.rs\"\n\
           [[test]]\nname = \"unit\"\npath = \"src/test/unit/main.rs\"\n\
           [[test]]\nname = \"it\"\npath = \"src/test/it/main.rs\"\n",
};
const LIBRARY: File = File {
    path: "src/main/lib.rs",
    text: "",
};
const UNIT: File = File {
    path: "src/test/unit/main.rs",
    text: "#[test]\nfn shouldRun() {}\n",
};
const LATER: File = File {
    path: "src/test/it/main.rs",
    text: "#[test]\nfn shouldRun() {\n    sample::added();\n}\n",
};
const ADDED: File = File {
    path: "src/main/lib.rs",
    text: "pub fn added() {}\n",
};
const NOTE: File = File {
    path: "README.md",
    text: "x\n",
};

#[test]
fn shouldRunOnlyTheCitedLevelsWhenAnotherNeedsTheNewCode() {
    let expected = Ok("1 true".to_string());
    let result = unfixed(Fixed {
        before: Layout {
            name: "unfixed-levels",
            files: &[MANIFEST, LIBRARY, UNIT],
            product: "",
        },
        after: &[ADDED, LATER],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldSayTheTestsDoNotBuildWhenTheBaseHadNoProductionCode() {
    let expected = Ok("0 false".to_string());
    let result = unfixed(Fixed {
        before: Layout {
            name: "unfixed-new",
            files: &[NOTE],
            product: "",
        },
        after: &[MANIFEST, ADDED, UNIT, LATER],
    });
    assert_eq!(result, expected);
}
