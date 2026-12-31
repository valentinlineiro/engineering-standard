use crate::kit::swallowing::judged;

#[test]
fn shouldReportTheArmWhenItIsEmpty() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(_) => {},\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheArmWhenItGivesAValue() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(_) => 0,\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheArmWhenItNamesTheErrorAndDropsIt() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(fault) => 0,\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheArmWhenItUsesTheError() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(fault) => code(fault),\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheArmWhenAMessageCapturesTheError() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(fault) => code(format!(\"{fault}\")),\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheArmWhenItGivesAnotherError() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(_) => return Err(Lost),\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheArmWhenItsBlockEndsInAnError() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(_) => {\n            close();\n            Err(Lost)\n        },\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheArmWhenItStopsTheRun() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(_) => panic!(),\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheCatchAllWhenItStandsForTheError() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        _ => 0,\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheCatchAllWhenNoArmTakesAResult() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Some(found) => found,\n        _ => 0,\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheBranchWhenNothingTakesTheFailure() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    if let Ok(found) = load() {\n        keep(found);\n    }\n    0\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheElseWhenItGivesAValue() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    if let Ok(found) = load() {\n        found\n    } else {\n        0\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheElseWhenItGivesAnError() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    if let Ok(found) = load() {\n        found\n    } else {\n        return Err(Lost);\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheBindingWhenItsElseGivesAValue() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    let Ok(found) = load() else {\n        return 0;\n    };\n    found\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheBindingWhenItsElseGivesAnError() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    let Ok(found) = load() else {\n        return Err(Lost);\n    };\n    found\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheTestOfAnErrorWhenItDropsIt() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    if let Err(_) = load() {\n        count();\n    }\n    0\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheArmWhenAnOwnEnumerationHasTheNames() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match held {\n        Token::Err(_) => 0,\n        Token::Ok(at) => at,\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheArmWhenOnlyTheVariantIsNamed() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(_) => count(Err),\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheArmWhenItsGuardAsksTheError() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(fault) if is_absent(fault) => 0,\n    }\n}\n",
    );
    assert_eq!(result, expected);
}
