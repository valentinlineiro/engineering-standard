use crate::kit::told::told;
use gate::checks::domain::coverage::Rule;
use gate::checks::infrastructure::out::persistence::tables::{entries, rules, unique};

const TABLE: &str =
    "| id | class | phase | measure |\n|---|---|---|---|\n| ARC-1 | A | hook | graph |\n";

fn message(text: &str) -> Option<String> {
    entries(text).err().map(|error| error.message)
}

#[test]
fn shouldReadThreeColumnsWhenTableListsRules() {
    let expected = Ok(vec![Rule {
        id: "ARC-1".to_string(),
        class: "A".to_string(),
        phase: "hook".to_string(),
    }]);
    let result = rules(TABLE);
    assert_eq!(result, expected);
}

#[test]
fn shouldIgnoreTableWhenHeaderHasNoPhase() {
    let expected = Ok(Vec::new());
    let result = rules("| file | standard |\n|---|---|\n| a | b |\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenPhaseIsUnknown() {
    let expected = Some("unknown phase in rule ARC-1".to_string());
    let result = rules(&TABLE.replace("hook", "someday"))
        .err()
        .map(|error| error.message);
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenRuleIsRepeated() {
    let expected = Some("repeated rule: ARC-1".to_string());
    let result = rules(&format!("{TABLE}\n{TABLE}"))
        .and_then(unique)
        .err()
        .map(|error| error.message);
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenDateIsMalformed() {
    let expected = Some("malformed pending line: DOC-4 2027-6-1".to_string());
    let result = message("DOC-4 2027-6-1\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenEntryIsRepeated() {
    let expected = Some("repeated pending rule: DOC-4".to_string());
    let result = message("DOC-4 2027-06-01\nDOC-4 2027-06-02\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReadOneEntryWhenListHasCommentsAndBlankLines() {
    let expected = Ok(1);
    let result = entries("# why\n\nDOC-4 2027-06-01\n").map(|found| found.len());
    assert_eq!(result, expected);
}

fn count(text: &str) -> Result<usize, String> {
    told(rules(text)).map(|found| found.len())
}

#[test]
fn shouldReadRuleWhenTableIsIndented() {
    let expected = Ok(1);
    let result = count(&TABLE.replace("| ", "  | ").replace("\n|---", "\n  |---"));
    assert_eq!(result, expected);
}

#[test]
fn shouldReadRuleWhenHeaderIsCapitalised() {
    let expected = Ok(1);
    let result = count(&TABLE.replace("id | class | phase", "ID | Class | Phase"));
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenRuleRowIsOutsideARuleTable() {
    let expected = Some("rule row outside a rule table: | NEW-1 | A | hook |".to_string());
    let result = rules(&format!("{TABLE}\n| NEW-1 | A | hook |\n"))
        .err()
        .map(|error| error.message);
    assert_eq!(result, expected);
}
