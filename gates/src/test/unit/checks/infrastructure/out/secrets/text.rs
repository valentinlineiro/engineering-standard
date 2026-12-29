use gate::checks::infrastructure::out::secrets::text::decoded;

#[test]
fn shouldRewriteTextWhenItIsBigEndianUtf16() {
    let expected = b"ab".to_vec();
    let result = decoded(vec![0xfe, 0xff, 0, b'a', 0, b'b']);
    assert_eq!(result, expected);
}

#[test]
fn shouldKeepContentWhenItHasNoByteOrderMark() {
    let expected = vec![0, b'a'];
    let result = decoded(vec![0, b'a']);
    assert_eq!(result, expected);
}
