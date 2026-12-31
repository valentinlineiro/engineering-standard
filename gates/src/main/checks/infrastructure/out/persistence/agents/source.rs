//! A file of the tree an adapter reads, and what else the tree holds.

use crate::checks::domain::agents::{Form, Named};

/// Something a file names, before the file is put to it.
pub(super) struct Claim {
    pub identifier: String,
    pub form: Form,
}

impl Claim {
    /// What nothing can fix.
    pub fn loose(what: &str) -> Self {
        Self {
            identifier: what.to_string(),
            form: Form::Unfixable,
        }
    }
}

pub struct Source<'held> {
    pub path: &'held str,
    pub text: &'held str,
    pub tree: &'held [String],
}

impl Source<'_> {
    pub(super) fn claimed(&self, claims: Vec<Claim>) -> Vec<Named> {
        let named = claims.into_iter().map(|claim| Named {
            path: self.path.to_string(),
            identifier: claim.identifier,
            form: claim.form,
        });
        named.collect()
    }

    /// Whether the commit holds the file or folder, which fixes what it has.
    pub fn holds(&self, path: &str) -> bool {
        let folder = format!("{}/", path.trim_end_matches('/'));
        let mut files = self.tree.iter();
        files.any(|file| file == path || file.starts_with(&folder))
    }
}
