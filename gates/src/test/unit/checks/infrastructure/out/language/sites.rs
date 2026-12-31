use crate::kit::swallowing::judged;

#[test]
fn shouldReportTheCatchAllWhenAnErrArmTakesOnlySome() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(Fault::A(held)) => code(held),\n        _ => 0,\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheCatchAllWhenAnErrArmTakesEvery() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(fault) => code(fault),\n        _ => 0,\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheCatchAllWhenItIsNamed() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        rest => 0,\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheCatchAllWhenItNamesAVariant() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match next() {\n        Some(Ok(found)) => found,\n        None => 1,\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheTestOfAnErrorWhenItUsesIt() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    if let Err(fault) = load() {\n        keep(fault);\n    }\n    0\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheTestOfAnErrorWhenItsChainAsksIt() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    if let Err(fault) = load()\n        && is_absent(&fault)\n    {\n        count();\n    }\n    0\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheElseWhenACommentPrecedesItsBlock() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    if let Ok(found) = load() {\n        found\n    } else /* why */ {\n        return Err(Lost);\n    }\n}\n",
    );
    assert_eq!(result, expected);
}
