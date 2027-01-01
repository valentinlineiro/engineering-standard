use crate::kit::banned::Written;
use crate::kit::swallowing::{INBOUND, faults, formatting_at, reported, silent, unreported};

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

const NO_MAPPERS: [&str; 3] = [
    "src/main/a/infrastructure/in/error_mapper.rs",
    "src/main/a/infrastructure/in/cli/deep/error_mapper.rs",
    "src/main/a/infrastructure/in/cli/dto_error_mapper.rs",
];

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
fn shouldReportEveryPathWhenItIsNoMapperOfARole() {
    let expected = NO_MAPPERS.len();
    let result = formatting_at(&NO_MAPPERS);
    assert_eq!(result, expected);
}
