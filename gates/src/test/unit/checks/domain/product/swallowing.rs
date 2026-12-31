use crate::checks::domain::product::product;
use crate::kit::banned::{DOMAIN, Written};
use crate::kit::messages;
use crate::kit::swallowing::faults;
use gate::checks::domain::product::swallowing;

const DROPPING: &str = "fn read() {\n    if let Err(_) = load() {}\n}\n";
const INBOUND: &str = "src/main/a/infrastructure/in/cli/run.rs";
const MAPPER: &str = "src/main/a/infrastructure/in/cli/error_mapper.rs";
const FORMATTING: &str = "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(fault) => code(format!(\"{fault}\")),\n    }\n}\n";
const TRANSLATING: &str =
    "fn read() -> Result<u8, Lost> {\n    load().map_err(|fault| Lost(fault.to_string()))\n}\n";

#[test]
fn shouldReportTheAdapterWhenItFormatsAnArm() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = faults(Written {
        path: INBOUND,
        text: FORMATTING,
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAdapterWhenItFormatsATranslation() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = faults(Written {
        path: INBOUND,
        text: TRANSLATING,
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheFormatWhenTheErrorMapperDoesIt() {
    let expected: Vec<&str> = Vec::new();
    let result = faults(Written {
        path: MAPPER,
        text: TRANSLATING,
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheFormatWhenTheDomainDoesIt() {
    let expected: Vec<&str> = Vec::new();
    let result = faults(Written {
        path: DOMAIN,
        text: TRANSLATING,
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAdapterWhenItTranslatesThroughAPath() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = faults(Written {
        path: INBOUND,
        text: "fn read() -> Result<u8, Lost> {\n    Result::map_err(load(), |fault| Lost(fault.to_string()))\n}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAdapterWhenItTranslatesWithItsTypeWritten() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = faults(Written {
        path: INBOUND,
        text: "fn read() -> Result<u8, Lost> {\n    load().map_err::<Lost, _>(|fault| Lost(fault.to_string()))\n}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAdapterWhenItFormatsInsideAMacro() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = faults(Written {
        path: INBOUND,
        text: "fn read() -> Result<u8, Lost> {\n    load().map_err(|fault| Lost(vec![fault.to_string()]))\n}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAdapterWhenItLogsTheError() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = faults(Written {
        path: INBOUND,
        text: "fn read() -> Result<u8, Lost> {\n    load().map_err(|fault| {\n        log::error!(\"{fault}\");\n        Lost\n    })\n}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheTranslationWhenItFormatsNothing() {
    let expected: Vec<&str> = Vec::new();
    let result = faults(Written {
        path: INBOUND,
        text: "fn read() -> Result<u8, Lost> {\n    load().map_err(|_| Lost)\n}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheFormatWhenNoErrorIsTaken() {
    let expected: Vec<&str> = Vec::new();
    let result = faults(Written {
        path: INBOUND,
        text: "fn read() -> Result<u8, Lost> {\n    Ok(load()?.to_string())\n}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheFormatWhenTheSideIsOut() {
    let expected: Vec<&str> = Vec::new();
    let result = faults(Written {
        path: "src/main/a/infrastructure/out/db/db.rs",
        text: TRANSLATING,
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAdapterWhenItsNameOnlyEndsInMapper() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = faults(Written {
        path: "src/main/a/infrastructure/in/cli/dto_error_mapper.rs",
        text: TRANSLATING,
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheFormatWhenTheMapperIsAFolder() {
    let expected: Vec<&str> = Vec::new();
    let result = faults(Written {
        path: "src/main/a/infrastructure/in/cli/error_mapper/mod.rs",
        text: TRANSLATING,
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldSayTheLineAndTheArmWhenItDropsAnError() {
    let expected = vec!["line 2: `Err(_)` swallows the error"];
    let result = messages(swallowing(&product(&[(DOMAIN, DROPPING)])).violations);
    assert_eq!(result, expected);
}
