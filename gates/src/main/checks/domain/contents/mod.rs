use crate::checks::domain::shared::{Report, Violation, is_fixture};

const RULE: &str = "SEC-14";

/// Images, fonts, sound and video: where each format writes its mark. Short
/// marks also ask for the zeros a real header has, so chance does not match.
// ponytail: the header only, so a binary behind a real one passes; parsing
// every format is the upgrade if that must stop too.
const MEDIA: &[&[(usize, &[u8])]] = &[
    &[(0, b"\x89PNG\r\n\x1a\n")],
    &[(0, b"\xFF\xD8\xFF")],
    &[(0, b"GIF87a")],
    &[(0, b"GIF89a")],
    &[(0, b"BM"), (6, b"\0\0\0\0")],
    &[(0, b"II*\0")],
    &[(0, b"MM\0*")],
    &[(0, b"RIFF"), (8, b"WEBP")],
    &[(0, b"RIFF"), (8, b"WAVE")],
    &[(0, b"RIFF"), (8, b"AVI ")],
    // ICO: fewer than 256 images, and the reserved byte of the first.
    &[(0, b"\0\0\x01\0"), (5, b"\0"), (9, b"\0")],
    // TrueType and OpenType: fewer than 256 tables.
    &[(0, b"\0\x01\0\0\0")],
    &[(0, b"OTTO\0")],
    &[(0, b"wOFF")],
    &[(0, b"wOF2")],
    &[(0, b"OggS\0")],
    &[(0, b"fLaC\0")],
    &[(0, b"ID3\x02\0")],
    &[(0, b"ID3\x03\0")],
    &[(0, b"ID3\x04\0")],
    &[(0, b"\xFF\xFB")],
    &[(0, b"\xFF\xF3")],
    &[(0, b"\xFF\xF2")],
    &[(0, b"\x1a\x45\xdf\xa3")],
    // MP4 and its kin: a first box shorter than 256 bytes.
    &[(0, b"\0\0\0"), (4, b"ftyp")],
];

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

fn is_media(bytes: &[u8]) -> bool {
    let marked = |mark: &(usize, &[u8])| {
        let rest = bytes.get(mark.0..);
        rest.is_some_and(|rest| rest.starts_with(mark.1))
    };
    MEDIA.iter().any(|format| format.iter().all(marked))
}

fn violation(file: &Tracked) -> Violation {
    Violation {
        rule: RULE,
        path: file.path.clone(),
        message: "not text".to_string(),
        subject: format!("{} {}", file.path, file.blob),
    }
}
