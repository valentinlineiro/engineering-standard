use crate::kit::banned::{DOMAIN, TEST, Written, banned};

#[test]
fn shouldReportNullWhenTheDomainReturnsANullPointer() {
    let expected: Vec<&str> = vec!["NUL-1"];
    let result = banned(Written {
        path: DOMAIN,
        text: "fn a() -> *const u8 {\n    std::ptr::null()\n}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNullWhenTheModuleIsImported() {
    let expected: Vec<&str> = vec!["NUL-1"];
    let result = banned(Written {
        path: DOMAIN,
        text: "use core::ptr;\nfn a() -> *mut u8 {\n    ptr::null_mut::<u8>()\n}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNullWhenAnAdapterHoldsIt() {
    let expected: Vec<&str> = Vec::new();
    let result = banned(Written {
        path: "src/main/a/infrastructure/out/b/c.rs",
        text: "fn a() -> *const u8 {\n    std::ptr::null()\n}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportMockWhenACrateIsImported() {
    let expected: Vec<&str> = vec!["TST-4"];
    let result = banned(Written {
        path: TEST,
        text: "use mockall::predicate;\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportMockWhenAnAttributeNamesIt() {
    let expected: Vec<&str> = vec!["TST-4"];
    let result = banned(Written {
        path: DOMAIN,
        text: "#[mockall::automock]\ntrait A {}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportMockWhenTheClockIsPaused() {
    let expected: Vec<&str> = vec!["TST-4"];
    let result = banned(Written {
        path: TEST,
        text: "fn a() {\n    tokio::time::pause();\n}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportWaitWhenATestSleeps() {
    let expected: Vec<&str> = vec!["TST-5"];
    let result = banned(Written {
        path: TEST,
        text: "use std::thread;\nfn a() {\n    thread::sleep(PAUSE);\n}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportWaitWhenItIsInsideAMacro() {
    let expected: Vec<&str> = vec!["TST-5"];
    let result = banned(Written {
        path: TEST,
        text: "fn a() {\n    check!(std::thread::sleep(PAUSE));\n}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldPassWaitWhenProductionSleeps() {
    let expected: Vec<&str> = Vec::new();
    let result = banned(Written {
        path: DOMAIN,
        text: "fn a() {\n    std::thread::sleep(PAUSE);\n}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldPassPathWhenItOnlyStartsAlike() {
    let expected: Vec<&str> = Vec::new();
    let result = banned(Written {
        path: TEST,
        text: "use mockallow::Held;\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportMockWhenTheCrateIsDeclaredExtern() {
    let expected: Vec<&str> = vec!["TST-4"];
    let result = banned(Written {
        path: TEST,
        text: "extern crate mockall;\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportMockWhenAConditionAddsIt() {
    let expected: Vec<&str> = vec!["TST-4"];
    let result = banned(Written {
        path: DOMAIN,
        text: "#[cfg_attr(test, mockall::automock)]\ntrait A {}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportMockWhenATestStartsPaused() {
    let expected: Vec<&str> = vec!["TST-4"];
    let result = banned(Written {
        path: TEST,
        text: "#[tokio::test(start_paused = true)]\nasync fn a() {}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportMockWhenAModuleIsReplaced() {
    let expected: Vec<&str> = vec!["TST-4"];
    let result = banned(Written {
        path: TEST,
        text: "use mockall_double::double;\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNullWhenAnAdapterFolderIsNamedDomain() {
    let expected: Vec<&str> = Vec::new();
    let result = banned(Written {
        path: "src/main/a/infrastructure/out/domain/c.rs",
        text: "fn a() -> *const u8 {\n    std::ptr::null()\n}\n",
    });
    assert_eq!(result, expected);
}
