/// What a format writes and where.
struct Mark {
    at: usize,
    bytes: &'static [u8],
}

/// The formats whose first bytes alone tell them.
const OPENINGS: &[&[u8]] = &[
    b"\x89PNG\r\n\x1a\n",
    b"\xFF\xD8\xFF",
    b"GIF87a",
    b"GIF89a",
    b"II*\0",
    b"MM\0*",
    // TrueType and OpenType: fewer than 256 tables.
    b"\0\x01\0\0\0",
    b"OTTO\0",
    b"wOFF",
    b"wOF2",
    b"OggS\0",
    b"fLaC\0",
    b"ID3\x02\0",
    b"ID3\x03\0",
    b"ID3\x04\0",
    b"\xFF\xFB",
    b"\xFF\xF3",
    b"\xFF\xF2",
    b"\x1a\x45\xdf\xa3",
];

/// Images, fonts, sound and video: where each format writes its mark. Short
/// marks also ask for the zeros a real header has, so chance does not match.
// ponytail: the header only, so a binary behind a real one passes; parsing
// every format is the upgrade if that must stop too.
const MEDIA: &[&[Mark]] = &[
    &[
        Mark {
            at: 0,
            bytes: b"BM",
        },
        Mark {
            at: 6,
            bytes: b"\0\0\0\0",
        },
    ],
    &[
        Mark {
            at: 0,
            bytes: b"RIFF",
        },
        Mark {
            at: 8,
            bytes: b"WEBP",
        },
    ],
    &[
        Mark {
            at: 0,
            bytes: b"RIFF",
        },
        Mark {
            at: 8,
            bytes: b"WAVE",
        },
    ],
    &[
        Mark {
            at: 0,
            bytes: b"RIFF",
        },
        Mark {
            at: 8,
            bytes: b"AVI ",
        },
    ],
    // ICO: fewer than 256 images, and the reserved byte of the first.
    &[
        Mark {
            at: 0,
            bytes: b"\0\0\x01\0",
        },
        Mark {
            at: 5,
            bytes: b"\0",
        },
        Mark {
            at: 9,
            bytes: b"\0",
        },
    ],
    // MP4 and its kin: a first box shorter than 256 bytes.
    &[
        Mark {
            at: 0,
            bytes: b"\0\0\0",
        },
        Mark {
            at: 4,
            bytes: b"ftyp",
        },
    ],
];

pub(super) fn is_media(bytes: &[u8]) -> bool {
    let marked = |mark: &Mark| {
        let rest = bytes.get(mark.at..);
        rest.is_some_and(|rest| rest.starts_with(mark.bytes))
    };
    let opens = OPENINGS.iter().any(|opening| bytes.starts_with(opening));
    opens || MEDIA.iter().any(|format| format.iter().all(marked))
}
