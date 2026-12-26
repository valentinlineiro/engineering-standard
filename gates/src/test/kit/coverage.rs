use gate::checks::domain::coverage::assess::{Evidence, Line, Ran, Status, Window, assess};
use gate::checks::domain::coverage::{Book, Entry, Rule};
use gate::checks::domain::shared::{ReadError, Report, Violation};

pub fn rule(id: &str) -> Rule {
    Rule {
        id: id.to_string(),
        class: "A".to_string(),
        phase: "pr".to_string(),
    }
}

pub fn moved(id: &str) -> Rule {
    Rule {
        phase: "nightly".to_string(),
        ..rule(id)
    }
}

pub struct Listed<'held> {
    pub id: &'held str,
    pub until: &'held str,
}

pub fn entry(listed: Listed<'_>) -> Entry {
    let Listed { id, until } = listed;
    Entry {
        id: id.to_string(),
        until: until.to_string(),
    }
}

pub fn book(rules: Vec<Rule>) -> Book {
    Book {
        rules,
        base_rules: Vec::new(),
        pending: Vec::new(),
        base_pending: None,
    }
}

pub fn evidence(book: Book) -> Evidence {
    Evidence {
        phase: "pr".to_string(),
        book,
        ran: Vec::new(),
        window: Window {
            today: "2027-01-01".to_string(),
            latest: "2027-06-30".to_string(),
        },
    }
}

pub fn ran(violations: Vec<Violation>) -> Ran {
    Ran {
        rules: &["DOC-1", "CTL-1"],
        outcome: Ok(Report { violations }),
    }
}

pub fn unreadable() -> Ran {
    Ran {
        rules: &["DOC-1"],
        outcome: Err(ReadError {
            message: "boom".to_string(),
        }),
    }
}

pub fn violation(rule: &'static str) -> Violation {
    Violation {
        rule,
        path: "a.md".to_string(),
        message: "bad".to_string(),
        subject: String::new(),
    }
}

pub fn found(evidence: Evidence) -> Vec<(Status, String)> {
    let lines = assess(evidence).into_iter();
    lines.map(|line: Line| (line.status, line.detail)).collect()
}

pub struct Said<'held> {
    pub status: Status,
    pub detail: &'held str,
}

pub fn only(line: Said<'_>) -> Vec<(Status, String)> {
    let Said { status, detail } = line;
    vec![(status, detail.to_string())]
}

pub struct Checked<'held> {
    pub id: &'held str,
    pub check: Ran,
}

pub fn with_check(check: Checked<'_>) -> Evidence {
    let Checked { id, check } = check;
    Evidence {
        ran: vec![check],
        ..evidence(book(vec![rule(id)]))
    }
}
