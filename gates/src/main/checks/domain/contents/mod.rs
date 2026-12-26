mod media;

use crate::checks::domain::shared::{Report, Violation, is_fixture};
use media::is_media;

const RULE: &str = "SEC-14";

pub struct Tracked {
    pub path: String,
    pub blob: String,
    pub link: bool,
    pub bytes: Vec<u8>,
}

pub fn binaries(files: &[Tracked]) -> Report {
    let judged = files.iter().filter(|file| !is_fixture(&file.path));
    let found = judged.filter(|file| !is_text(&file.bytes) && !is_media(&file.bytes));
    Report {
        violations: found.map(violation).collect(),
    }
}

fn is_text(bytes: &[u8]) -> bool {
    !bytes.contains(&0) && std::str::from_utf8(bytes).is_ok()
}

fn violation(file: &Tracked) -> Violation {
    Violation {
        rule: RULE,
        path: file.path.clone(),
        message: "not text".to_string(),
        subject: format!("{} {}", file.path, file.blob),
    }
}
