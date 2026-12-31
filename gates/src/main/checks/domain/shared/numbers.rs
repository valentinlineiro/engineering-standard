const RADIX: u64 = 10;

/// The number a run of digits writes, and none for anything else.
pub fn written_number(text: &str) -> Option<u64> {
    let mut sum = (!text.is_empty()).then_some(0_u64);
    text.chars().for_each(|digit| {
        let value = digit.to_digit(RADIX as u32).map(u64::from);
        let shifted = sum.and_then(|sum| sum.checked_mul(RADIX));
        sum = shifted
            .zip(value)
            .and_then(|both| both.0.checked_add(both.1));
    });
    sum
}
