use crate::checks::domain::shared::is_declaration;

/// What the part of a rule asks of a line that excepts one of its findings.
pub enum Policy {
    /// A path and the digest of its content, with no expiry.
    NoDate,
    /// The SHA-256 of a secret's value, with no expiry.
    Secret,
    /// A change record, with no expiry, judged on what one change does.
    Record,
}

/// Git names content by a SHA-1 or a SHA-256.
const DIGEST_DIGITS: [usize; 2] = [40, 64];
const SHA_256_DIGITS: usize = 64;

pub fn policy(rule: &str) -> Option<Policy> {
    match rule {
        "LOOP-5" => Some(Policy::Record),
        "SEC-1" => Some(Policy::Secret),
        "SEC-14" => Some(Policy::NoDate),
        _ => None,
    }
}

impl Policy {
    pub(super) fn takes_no_date(&self) -> bool {
        matches!(self, Policy::NoDate | Policy::Secret | Policy::Record)
    }

    /// Whether its rule finds nothing once the change has merged.
    pub(super) fn judges_one_change(&self) -> bool {
        matches!(self, Policy::Record)
    }

    pub(super) fn is_subject(&self, subject: &str) -> bool {
        match self {
            Policy::NoDate => subject
                .rsplit_once(' ')
                .is_some_and(|(path, digest)| is_of_content(Named { path, digest })),
            Policy::Record => is_declaration(subject),
            Policy::Secret => subject.len() == SHA_256_DIGITS && is_hexadecimal(subject),
        }
    }
}

struct Named<'held> {
    path: &'held str,
    digest: &'held str,
}

fn is_of_content(named: Named<'_>) -> bool {
    let Named { path, digest } = named;
    !path.is_empty() && is_hexadecimal(digest) && DIGEST_DIGITS.contains(&digest.len())
}

fn is_hexadecimal(text: &str) -> bool {
    text.chars().all(|digit| digit.is_ascii_hexdigit())
}
