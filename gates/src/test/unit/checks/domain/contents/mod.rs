use gate::checks::domain::contents::{Tracked, binaries};

struct Held<'held> {
    path: &'held str,
    bytes: &'held [u8],
}

fn file(found: Held<'_>) -> Tracked {
    let Held { path, bytes } = found;
    Tracked {
        path: path.to_string(),
        blob: "0123".to_string(),
        link: false,
        bytes: bytes.to_vec(),
    }
}

fn reported(found: Held<'_>) -> Vec<String> {
    let Held { path, bytes } = found;
    let violations = binaries(&[file(found)]).violations.into_iter();
    violations.map(|violation| violation.path).collect()
}

#[test]
fn shouldReportFileWhenItHoldsANulByte() {
    let expected = vec!["a.bin".to_string()];
    let result = reported(Held {
        path: "a.bin",
        bytes: b"a\0b",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFileWhenItIsNotUtf8() {
    let expected = vec!["a.bin".to_string()];
    let result = reported(Held {
        path: "a.bin",
        bytes: b"\xC3\x28",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenFileIsEmpty() {
    let expected: Vec<String> = Vec::new();
    let result = reported(Held {
        path: "a.txt",
        bytes: b"",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenFileIsAPng() {
    let expected: Vec<String> = Vec::new();
    let result = reported(Held {
        path: "a.bin",
        bytes: b"\x89PNG\r\n\x1a\n\0",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFileWhenOnlyItsContainerIsRiff() {
    let expected = vec!["a.avi".to_string()];
    let result = reported(Held {
        path: "a.avi",
        bytes: b"RIFF\0\0\0\0XXXX\0",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenPathIsAFixture() {
    let expected: Vec<String> = Vec::new();
    let result = reported(Held {
        path: "fixtures/a.bin",
        bytes: b"\0",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldNameTheBlobWhenFileIsReported() {
    let expected = vec!["a.bin 0123".to_string()];
    let result: Vec<String> = binaries(&[file(Held {
        path: "a.bin",
        bytes: b"\0",
    })])
    .violations
    .into_iter()
    .map(|found| found.subject)
    .collect();
    assert_eq!(result, expected);
}

/// Each of these opens like a media format and is none.
#[test]
fn shouldReportFileWhenItOnlyResemblesJet() {
    let expected = 1;
    let result = reported(Held {
        path: "a",
        bytes: b"\x00\x01\x00\x00Standard Jet DB\0",
    })
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFileWhenItOnlyResemblesOpenType() {
    let expected = 1;
    let result = reported(Held {
        path: "a",
        bytes: b"OTTO\x7fELF\0",
    })
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFileWhenItOnlyResemblesIcon() {
    let expected = 1;
    let result = reported(Held {
        path: "a",
        bytes: b"\x00\x00\x01\x00\x7fELF\0",
    })
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFileWhenItOnlyResemblesId3() {
    let expected = 1;
    let result = reported(Held {
        path: "a",
        bytes: b"ID3\x7fELF\0",
    })
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFileWhenItOnlyResemblesMp4() {
    let expected = 1;
    let result = reported(Held {
        path: "a",
        bytes: b"aaaaftypELF\0",
    })
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFileWhenItOnlyResemblesBitmap() {
    let expected = 1;
    let result = reported(Held {
        path: "a",
        bytes: b"BM\x7fELF\x02\x01\x01\0",
    })
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenFileIsMatroska() {
    let expected = 0;
    let result = reported(Held {
        path: "a",
        bytes: b"\x1aE\xdf\xa3\0",
    })
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenFileIsMpegAudio() {
    let expected = 0;
    let result = reported(Held {
        path: "a",
        bytes: b"\xff\xf3\x90\0",
    })
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenFileIsBitmapWithAHeader() {
    let expected = 0;
    let result = reported(Held {
        path: "a",
        bytes: b"BM\x36\0\0\0\0\0\0\0\x36\0",
    })
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenFileIsLittleEndianTiff() {
    let expected = 0;
    let result = reported(Held {
        path: "a",
        bytes: b"II*\0\x08\0\0\0",
    })
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenFileIsBigEndianTiff() {
    let expected = 0;
    let result = reported(Held {
        path: "a",
        bytes: b"MM\0*\0\0\0\x08",
    })
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenFileIsAvi() {
    let expected = 0;
    let result = reported(Held {
        path: "a",
        bytes: b"RIFF\0\0\0\0AVI \0",
    })
    .len();
    assert_eq!(result, expected);
}
