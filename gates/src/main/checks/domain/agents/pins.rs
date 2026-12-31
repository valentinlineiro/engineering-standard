//! What an agent environment is built from, and whether its name fixes it.

use crate::checks::domain::shared::{Finding, Report, Violation};

const COMMIT_LENGTH: usize = 40;
const DIGEST_LENGTH: usize = 64;
const DIGEST: &str = "sha256:";
const VERSION_PARTS: usize = 3;
/// What marks a package as fetched from an address, where a tag can move.
const ADDRESS: &str = "://";

/// What a name has to hold to keep standing for the same content.
#[derive(Clone, Copy)]
pub enum Form {
    /// An exact version.
    Version,
    /// A commit or a digest.
    Commit,
    /// A package with its exact version, or with its digest.
    Package,
    /// An identifier that its provider does not reuse.
    Snapshot,
    /// Nothing about the name can fix it.
    Unfixable,
}

/// Something a file names for an environment to run.
pub struct Named {
    pub path: String,
    pub identifier: String,
    pub form: Form,
}

impl Form {
    fn fixes(self, identifier: &str) -> bool {
        let after_at = identifier.rsplit('@').next().unwrap_or_default();
        match self {
            Self::Version => is_version(identifier),
            Self::Commit => names_content(after_at),
            Self::Package if identifier.contains(ADDRESS) => names_content(after_at),
            Self::Package => is_pinned(identifier),
            Self::Snapshot => true,
            Self::Unfixable => false,
        }
    }
}

impl Named {
    pub fn is_fixed(&self) -> bool {
        self.form.fixes(&self.identifier)
    }
}

/// AGT-4: each name that can come to stand for other content.
pub fn unfixed(named: &[Named]) -> Report {
    let loose = named.iter().filter(|named| !named.is_fixed());
    Report {
        violations: loose.map(violation).collect(),
    }
}

fn violation(named: &Named) -> Violation {
    let message = format!(
        "`{}` can change under the same name; name it by digest, commit, exact version or full model id",
        named.identifier
    );
    let found = Finding {
        path: &named.path,
        message,
    };
    found.under("AGT-4")
}

fn names_content(text: &str) -> bool {
    is_commit(text) || is_digest(text)
}

/// `x.y.z`, with a pre-release after `-` if it has one.
fn is_version(text: &str) -> bool {
    let (text, release) = match text.split_once('-') {
        Some((version, release)) => (version, Some(release)),
        None => (text, None),
    };
    if release.is_some_and(str::is_empty) {
        return false;
    }
    let is_number = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    text.split('.').count() == VERSION_PARTS && text.split('.').all(is_number)
}

fn is_hexadecimal(text: &str) -> bool {
    text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn is_commit(text: &str) -> bool {
    text.len() == COMMIT_LENGTH && is_hexadecimal(text)
}

fn is_digest(text: &str) -> bool {
    let digest = text.strip_prefix(DIGEST);
    digest.is_some_and(|hex| hex.len() == DIGEST_LENGTH && is_hexadecimal(hex))
}

fn is_pinned(package: &str) -> bool {
    let stated = package
        .rsplit_once("==")
        .or_else(|| package.rsplit_once('@'));
    stated.is_some_and(|(name, last)| !name.is_empty() && (is_version(last) || names_content(last)))
}
