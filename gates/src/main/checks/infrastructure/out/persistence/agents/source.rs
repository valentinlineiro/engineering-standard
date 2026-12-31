//! A file of the tree an adapter reads, and what else the tree holds.

pub struct Source<'held> {
    pub path: &'held str,
    pub text: &'held str,
    pub tree: &'held [String],
}

impl Source<'_> {
    /// Whether the commit holds the file or folder, which fixes what it has.
    pub fn holds(&self, path: &str) -> bool {
        let folder = format!("{}/", path.trim_end_matches('/'));
        let mut files = self.tree.iter();
        files.any(|file| file == path || file.starts_with(&folder))
    }
}
