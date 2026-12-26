/// What the part of a rule asks of a line that excepts one of its findings.
pub enum Policy {
    /// A path and the digest of its content, with no expiry.
    NoDate,
}

/// Git names content by a SHA-1 or a SHA-256.
const DIGEST_DIGITS: [usize; 2] = [40, 64];

pub fn policy(rule: &str) -> Option<Policy> {
    (rule == "SEC-14").then_some(Policy::NoDate)
}

impl Policy {
    pub(super) fn is_subject(&self, subject: &str) -> bool {
        match self {
            Policy::NoDate => subject
                .rsplit_once(' ')
                .is_some_and(|(path, digest)| is_of_content(Named { path, digest })),
        }
    }
}

struct Named<'held> {
    path: &'held str,
    digest: &'held str,
}

fn is_of_content(named: Named<'_>) -> bool {
    let Named { path, digest } = named;
    let digits = digest.chars().all(|digit| digit.is_ascii_hexdigit());
    !path.is_empty() && digits && DIGEST_DIGITS.contains(&digest.len())
}
