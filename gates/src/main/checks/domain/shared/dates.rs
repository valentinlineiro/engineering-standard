pub fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let shaped = parts.iter().map(|part| part.len()).eq([4, 2, 2]);
    shaped && parts.iter().all(|part| is_digits(part))
}

pub fn is_digits(text: &str) -> bool {
    text.chars().all(|digit| digit.is_ascii_digit())
}
