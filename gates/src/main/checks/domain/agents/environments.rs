use crate::checks::domain::shared::{Finding, Listing, ReadError, Report, Violation, is_listed};

/// The agent environments a change shows and those `agents` states.
pub struct Environments {
    /// The files of the change that mark an agent environment.
    pub found: Vec<String>,
    /// Those of the files that the change adds or modifies.
    pub changed: Vec<String>,
    /// The paths `agents` names on the base.
    pub base: Result<Vec<String>, ReadError>,
    /// The paths `agents` names in the change.
    pub head: Vec<String>,
}

impl Environments {
    /// AGT-8: a change lists what it leaves, and cannot list what it brings.
    pub fn unlisted(&self) -> Report {
        let found = self.found.iter().filter(|path| !self.is_stated(path));
        Report {
            violations: found.map(|path| unlisted(path)).collect(),
        }
    }

    fn is_stated(&self, path: &str) -> bool {
        let head = self.head.iter().collect();
        let base = self.base.iter().flatten().collect();
        let lists = [head, base].map(|list: Vec<&String>| {
            let entries: Vec<&str> = list.into_iter().map(String::as_str).collect();
            let entries = &entries;
            is_listed(Listing { path, entries })
        });
        let [in_the_change, on_the_base] = lists;
        let brought = self.changed.iter().any(|changed| changed == path);
        in_the_change && (on_the_base || !brought)
    }
}

fn unlisted(path: &str) -> Violation {
    let message =
        "agent environment that agents does not list; what a change brings is listed first";
    let found = Finding {
        path,
        message: message.to_string(),
    };
    found.under("AGT-8")
}
