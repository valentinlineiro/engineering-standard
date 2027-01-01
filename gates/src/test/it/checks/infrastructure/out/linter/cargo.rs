use crate::compiled::{File, Layout, MANIFEST, found, targeted};

const METHODS: &str = "fn load() -> Result<u8, u8> {\n    Err(1)\n}\npub fn read() {\n    let _a = load().ok();\n    let _b = load().unwrap_or(0);\n    let _c = load().unwrap_or_default();\n    let _d = load().unwrap_or_else(|e| e);\n    let _e = load().map_or(0, |v| v);\n    let _f = load().map_or_else(|e| e, |v| v);\n    load();\n}\n";

const TESTED: &str = "#[cfg(test)]\nmod t {\n    #[test]\n    fn run() {\n        let _ = std::fs::read(\"a\");\n    }\n}\n";

const FLAGGED: &str = "#[cfg(not(custom))]\ncompile_error!(\"flag\");\n";

const DENIED: &str = "#![deny(clippy::needless_return)]\n#![deny(warnings)]\npub fn read() -> u8 {\n    return 1;\n}\n";

const LISTED: [File; 2] = [
    File {
        path: "p/Cargo.toml",
        text: MANIFEST,
    },
    File {
        path: "p/src/lib.rs",
        text: METHODS,
    },
];

const UNDER_TEST: [File; 2] = [
    File {
        path: "p/Cargo.toml",
        text: MANIFEST,
    },
    File {
        path: "p/src/lib.rs",
        text: TESTED,
    },
];

const CONFIGURED: [File; 3] = [
    File {
        path: "p/Cargo.toml",
        text: MANIFEST,
    },
    File {
        path: "p/.cargo/config.toml",
        text: "[build]\nrustflags = [\"--cfg\", \"custom\"]\n",
    },
    File {
        path: "p/src/lib.rs",
        text: FLAGGED,
    },
];

const STRICT: [File; 2] = [
    File {
        path: "p/Cargo.toml",
        text: MANIFEST,
    },
    File {
        path: "p/src/lib.rs",
        text: DENIED,
    },
];

#[test]
fn shouldBuildApartWhenTheProductHasItsOwnTarget() {
    let expected = vec!["gate".to_string()];
    let result = targeted(Layout {
        name: "apart",
        files: &LISTED,
        product: "p/",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldNameEveryLineWhenEachMethodDiscards() {
    let expected: Result<Vec<String>, String> = Ok((5..=11)
        .map(|line| format!("p/src/lib.rs:{line}"))
        .collect());
    let result = found(Layout {
        name: "methods",
        files: &LISTED,
        product: "p/",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldNameTheLineWhenATestDiscards() {
    let expected = Ok(vec!["p/src/lib.rs:5".to_string()]);
    let result = found(Layout {
        name: "tested",
        files: &UNDER_TEST,
        product: "p/",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldAssessTheProductWhenItNeedsItsFlags() {
    let expected: Result<Vec<String>, String> = Ok(Vec::new());
    let result = found(Layout {
        name: "flagged",
        files: &CONFIGURED,
        product: "p/",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldAssessTheProductWhenItDeniesItsOwnLints() {
    let expected: Result<Vec<String>, String> = Ok(Vec::new());
    let result = found(Layout {
        name: "denying",
        files: &STRICT,
        product: "p/",
    });
    assert_eq!(result, expected);
}
