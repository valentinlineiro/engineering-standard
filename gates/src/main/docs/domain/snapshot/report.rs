#[derive(Clone, Debug, PartialEq)]
pub struct Violation {
    pub rule: &'static str,
    pub path: String,
    pub message: String,
}

#[derive(Debug, PartialEq)]
pub struct Report {
    pub violations: Vec<Violation>,
    pub unassessed: Vec<Violation>,
}

pub struct Finding<'a> {
    pub path: &'a str,
    pub message: String,
}

impl Finding<'_> {
    pub fn under(self, rule: &'static str) -> Violation {
        Violation {
            rule,
            path: self.path.to_string(),
            message: self.message,
        }
    }
}
