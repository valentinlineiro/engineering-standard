#[derive(Clone, Debug, PartialEq)]
pub struct Violation {
    pub rule: &'static str,
    pub path: String,
    pub message: String,
    pub subject: String,
}

#[derive(Debug, Default, PartialEq)]
pub struct Report {
    pub violations: Vec<Violation>,
}

pub struct Finding<'held> {
    pub path: &'held str,
    pub message: String,
}

impl Finding<'_> {
    pub fn under(self, rule: &'static str) -> Violation {
        Violation {
            rule,
            path: self.path.to_string(),
            message: self.message,
            subject: String::new(),
        }
    }
}
