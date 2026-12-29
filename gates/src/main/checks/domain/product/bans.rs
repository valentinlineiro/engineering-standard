use super::{Banned, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};

const PRODUCTION: &str = "src/main/";
const TESTS: &str = "src/test/";
const CORE: [&str; 2] = ["domain", "application"];

/// A rule that bans paths, what it says of one, and where it judges.
struct Ban {
    rule: &'static str,
    fault: &'static str,
    applies: fn(&Unit) -> bool,
}

const RULES: [Ban; 3] = [
    Ban {
        rule: "NUL-1",
        fault: "reaches a null value",
        applies: is_core,
    },
    Ban {
        rule: "TST-4",
        fault: "reaches a mocking library",
        applies: |_| true,
    },
    Ban {
        rule: "TST-5",
        fault: "reaches a fixed wait",
        applies: |unit| unit.name().starts_with(TESTS),
    },
];

/// NUL-1, TST-4 and TST-5.
pub fn bans(units: &[Unit]) -> Report {
    Report {
        violations: units.iter().flat_map(judged).collect(),
    }
}

fn judged(unit: &Unit) -> impl Iterator<Item = Violation> {
    let banned = unit.facts.wiring().reach.banned.iter();
    banned.filter_map(|banned| violation(Named { unit, banned }))
}

struct Named<'held> {
    unit: &'held Unit,
    banned: &'held Banned,
}

fn violation(found: Named<'_>) -> Option<Violation> {
    let Named { unit, banned } = found;
    let mut rules = RULES.iter().filter(|ban| ban.rule == banned.rule);
    let ban = rules.find(|ban| (ban.applies)(unit))?;
    let message = format!(
        "line {}: `{}` {}",
        banned.mark.line, banned.mark.text, ban.fault
    );
    let finding = Finding {
        path: &unit.path,
        message,
    };
    Some(finding.under(ban.rule))
}

/// `src/main/<name>/domain` or `application`, the folder or the module file.
pub(super) fn is_core(unit: &Unit) -> bool {
    let inside = unit.name().strip_prefix(PRODUCTION);
    let layer = inside.and_then(|path| path.split('/').nth(1));
    layer.is_some_and(|layer| CORE.contains(&layer.trim_end_matches(".rs")))
}
