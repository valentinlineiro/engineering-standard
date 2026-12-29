/// The bytes of a unit of UTF-16.
const UNIT: usize = 2;
const LITTLE: [u8; UNIT] = [0xff, 0xfe];
const BIG: [u8; UNIT] = [0xfe, 0xff];

/// UTF-16 with a byte-order mark rewritten as UTF-8, which the scanner reads.
/// Anything else is given back as it is.
pub fn decoded(content: Vec<u8>) -> Vec<u8> {
    let unit: fn([u8; UNIT]) -> u16 = if content.starts_with(&LITTLE) {
        u16::from_le_bytes
    } else if content.starts_with(&BIG) {
        u16::from_be_bytes
    } else {
        return content;
    };
    let pairs = content.as_chunks::<UNIT>().0.iter().skip(1);
    let units = pairs.map(|pair| unit(*pair));
    let characters = char::decode_utf16(units);
    let characters = characters.map(|found| found.unwrap_or(char::REPLACEMENT_CHARACTER));
    characters.collect::<String>().into_bytes()
}
