use crate::kit::branching::core;

#[test]
fn shouldReportHandlingWhenBracesWrapTheBody() {
    let expected: Vec<&str> = vec!["FUN-1"];
    let result = core(
        "fn read(held: Held) {\n    {\n        start();\n        let _ = load().map_err(fault);\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportHandlingWhenALoopDoesMore() {
    let expected: Vec<&str> = vec!["FUN-1"];
    let result = core(
        "fn read(held: Held) {\n    for one in held {\n        start();\n        if let Err(_) = send(one) {}\n    }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportHandlingWhenAnAsyncBlockDoesMore() {
    let expected: Vec<&str> = vec!["FUN-1"];
    let result = core(
        "fn read(held: Held) {\n    run(async move {\n        start();\n        load().map_err(fault)\n    });\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassHandlingWhenAnInnerAttributePrecedesIt() {
    let expected: Vec<&str> = Vec::new();
    let result =
        core("fn read(held: Held) {\n    #![allow(dead_code)]\n    if let Err(_) = load() {}\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassHandlingWhenASemicolonTrailsIt() {
    let expected: Vec<&str> = Vec::new();
    let result = core("fn read(held: Held) {\n    if let Err(_) = load() {};\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassHandlingWhenAnOwnEnumerationHasTheNames() {
    let expected: Vec<&str> = Vec::new();
    let result =
        core("fn read(held: Held) {\n    start();\n    if let Token::Err(at) = held {}\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportHandlingWhenTheResultIsNamed() {
    let expected: Vec<&str> = vec!["FUN-1"];
    let result =
        core("fn read(held: Held) {\n    start();\n    if let Result::Err(at) = held {}\n}\n");
    assert_eq!(result, expected);
}
