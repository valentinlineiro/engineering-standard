use crate::compiled::{File, Layout};
use crate::tested::{edited, ran};

const MANIFEST: File = File {
    path: "Cargo.toml",
    text: "[package]\nname = \"sample\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\
           [lib]\npath = \"src/main/lib.rs\"\n\
           [[test]]\nname = \"small\"\npath = \"src/test/unit/main.rs\"\n\
           [[test]]\nname = \"e2e\"\npath = \"src/test/e2e/main.rs\"\n\
           [workspace]\nmembers = [\"other\"]\n",
};
const LIBRARY: File = File {
    path: "src/main/lib.rs",
    text: "#[test]\nfn shouldBeLeftOut() {}\n",
};
const UNIT: File = File {
    path: "src/test/unit/main.rs",
    text: "mod adding;\n",
};
const PASSING: File = File {
    path: "src/test/unit/adding.rs",
    text: "#[test]\nfn shouldAdd() {}\n",
};
const ENDING: File = File {
    path: "src/test/e2e/main.rs",
    text: "#[test]\nfn shouldBeLeftOut() {}\n",
};
const MEMBER: File = File {
    path: "other/Cargo.toml",
    text: "[package]\nname = \"other\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\
           [lib]\npath = \"lib.rs\"\n\
           [[test]]\nname = \"small\"\npath = \"src/test/unit/main.rs\"\n",
};
const EMPTY: File = File {
    path: "other/lib.rs",
    text: "",
};
const ELSEWHERE: File = File {
    path: "other/src/test/unit/main.rs",
    text: "#[test]\nfn shouldBeLeftOut() {}\n",
};
const FILES: [File; 8] = [
    MANIFEST, LIBRARY, UNIT, PASSING, ENDING, MEMBER, EMPTY, ELSEWHERE,
];

const NESTED: [File; 2] = [
    File {
        path: "tool/Cargo.toml",
        text: crate::compiled::MANIFEST,
    },
    File {
        path: "tool/.cargo/config.toml",
        text: "[build]\n",
    },
];

fn sample(name: &'static str) -> Layout {
    Layout {
        name,
        files: &FILES,
        product: "",
    }
}

#[test]
fn shouldRunOnlyTheStandardLevelsOfTheProductWhenItHoldsOtherTests() {
    let expected = Ok(vec!["unit adding/shouldAdd true".to_string()]);
    let result = ran(sample("runner-levels"));
    assert_eq!(result, expected);
}

#[test]
fn shouldRunTheCommittedTestsWhenTheWorkingFileDiffers() {
    let expected = Ok(vec!["unit adding/shouldAdd true".to_string()]);
    let result = edited(sample("runner-committed"));
    assert_eq!(result, expected);
}

#[test]
fn shouldFailToRunWhenAFolderBelowTheRootConfiguresCargo() {
    let expected = Err(
        "tool/.cargo/config.toml can change what the tests report: move it to the root, \
         where CTL-1 covers it"
            .to_string(),
    );
    let result = ran(Layout {
        name: "runner-configured",
        files: &NESTED,
        product: "tool/",
    });
    assert_eq!(result, expected);
}
