use crate::checks::domain::product::product;
use crate::kit::banned::{DOMAIN, Written};
use crate::kit::messages;
use crate::kit::swallowing::{INBOUND, faults, reported, silent, unreported};
use gate::checks::domain::product::swallowing;

const DROPPING: &str = "fn read() {\n    if let Err(_) = load() {}\n}\n";
const MAPPER: &str = "src/main/a/infrastructure/in/cli/error_mapper.rs";
const FORMATTING: &str = "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(fault) => code(format!(\"{fault}\")),\n    }\n}\n";
const TRANSLATING: &str =
    "fn read() -> Result<u8, Lost> {\n    load().map_err(|fault| Lost(fault.to_string()))\n}\n";

const MACROS: [&str; 22] = [
    "format",
    "format_args",
    "write",
    "writeln",
    "print",
    "println",
    "eprint",
    "eprintln",
    "panic",
    "unreachable",
    "todo",
    "unimplemented",
    "anyhow",
    "bail",
    "error",
    "warn",
    "info",
    "debug",
    "trace",
    "log",
    "event",
    "dbg",
];
const FORMATTED: [&str; 8] = [
    "load().or_else(|fault| Err(Lost(format!(\"{fault}\"))))",
    "load().inspect_err(|fault| eprintln!(\"{fault}\"))",
    "match load() { Ok(found) => found, Err(fault) if fault.to_string().is_empty() => Lost, Err(_) => return Err(Lost) }",
    "load().map_err(|fault| fault.fmt(out))",
    "load().map_err(|fault| out.write_fmt(args(fault)))",
    "load().map_err(ToString::to_string)",
    "load().map_err(|fault| Lost(vec![format!(\"{fault}\")]))",
    "load().\n    // why\n    map_err(|fault| fault.to_string())",
];
const PLAIN: [&str; 5] = [
    "load(id).map_err(|fault| Lost(self.to_string, fault))",
    "load(id.to_string()).map_err(|_| Lost)",
    "load().map_err(|fault| Lost(std::fmt::Error, fault))",
    "load().map_err(|fault| Lost(vec![error, fault]))",
    "find().or_else(|| Some(id.to_string()))",
];
const SECOND: &str = "fn read() -> u8 {\n    match load() {\n        Ok(found) => found,\n        Err(Fault::A(f)) => code(f.to_string()),\n        Err(Fault::B(f)) => code(f.to_string()),\n    }\n}\n";
const SPLIT: &str = "fn read() {\n    load()\n        .map_err(|fault| fault.to_string());\n}\n";
const ROLELESS: &str = "src/main/a/infrastructure/in/error_mapper.rs";
const NESTED: &str = "src/main/a/infrastructure/in/cli/deep/error_mapper.rs";
const DEEPER: &str = "src/main/a/infrastructure/out/in/x.rs";

#[test]
fn shouldReportTheAdapterWhenAnyMacroFormats() {
    let expected: Vec<&str> = Vec::new();
    let result = silent(&MACROS);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAdapterWhenTheErrorBecomesText() {
    let expected: Vec<&str> = Vec::new();
    let result = unreported(&FORMATTED);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheAdapterWhenNoErrorBecomesText() {
    let expected: Vec<&str> = Vec::new();
    let result = reported(&PLAIN);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEveryArmWhenTwoFormat() {
    let expected: Vec<&str> = vec!["ERR-3", "ERR-3"];
    let result = faults(Written {
        path: INBOUND,
        text: SECOND,
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldSayTheLineOfTheCallWhenAChainIsSplit() {
    let expected = vec!["line 3: `map_err` formats an error outside the error mapper"];
    let result = messages(swallowing(&product(&[(INBOUND, SPLIT)])).violations);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheMapperWhenNoRoleHoldsIt() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = faults(Written {
        path: ROLELESS,
        text: TRANSLATING,
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheMapperWhenItIsNested() {
    let expected: Vec<&str> = vec!["ERR-3"];
    let result = faults(Written {
        path: NESTED,
        text: TRANSLATING,
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTheFormatWhenInIsDeeper() {
    let expected: Vec<&str> = Vec::new();
    let result = faults(Written {
        path: DEEPER,
        text: TRANSLATING,
    });
    assert_eq!(result, expected);
}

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
