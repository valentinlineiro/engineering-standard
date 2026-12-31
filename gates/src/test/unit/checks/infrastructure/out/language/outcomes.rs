use crate::kit::swallowing::judged;

#[test]
fn shouldReportTheArmWhenItOnlyDropsTheError() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(fault) => drop(fault),\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheArmWhenItBindsTheErrorToNothing() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(fault) => {\n            let _ = fault;\n            0\n        },\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheArmWhenAPathHasTheNameOfTheError() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(io) => io::empty(),\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheArmWhenAPlainStringHasTheName() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(fault) => code(\"{fault}\"),\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheArmWhenTheBracesAreEscaped() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(fault) => code(format!(\"{{fault}}\")),\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheArmWhenARawStringCapturesTheError() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(fault) => code(format!(r\"{fault}\")),\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheArmWhenAWidthCapturesTheError() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(fault) => code(format!(\"{fault:?}\")),\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheArmWhenAFieldPatternBindsTheError() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(Fault { cause }) => code(cause),\n    }\n}\n",
    );
    assert_eq!(result, expected);
}
