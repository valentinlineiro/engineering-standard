use crate::kit::swallowing::judged;

#[test]
fn shouldPassTheArmWhenEveryBranchGivesAnError() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(_) => if again() {\n            Err(A)\n        } else {\n            match held() {\n                Held::One => Err(B),\n                _ => Err(A),\n            }\n        },\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheArmWhenABranchGivesAValue() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(_) => if again() { Err(A) } else { 0 },\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheArmWhenItsErrorIsWrapped() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(_) => Poll::Ready(Some(Err(Lost))),\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheArmWhenItsErrorIsInAnUnsafeBlock() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(_) => unsafe { (Err(Lost).map_err(wrap)) },\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheArmWhenTheErrorItMakesIsDropped() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(_) => {\n            Err(Lost);\n        },\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheArmWhenAnOwnVariantIsCalledErr() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(_) => Token::Err(0),\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheArmWhenItReturnsAValueEarly() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(_) => {\n            if a() {\n                return Ok(0);\n            }\n            Err(Lost)\n        },\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheArmWhenACommentEndsItsBlock() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(_) => {\n            Err(Lost) // lost\n        },\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheArmWhenItAsksForTheError() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(_) => Err(Lost)?,\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheArmWhenItIsUnreachable() {
    let expected: Vec<&str> = Vec::new();
    let result = judged(
        "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(_) => unreachable!(),\n    }\n}\n",
    );
    assert_eq!(result, expected);
}
