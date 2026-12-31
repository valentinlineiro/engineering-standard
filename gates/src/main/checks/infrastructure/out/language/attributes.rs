//! What the words of an attribute ask for.

/// Outside and inside a string alternate between quotes.
const EVERY_OTHER: usize = 2;
/// How a test asks for a paused clock, and what that does.
const PAUSING: [&str; 2] = ["start_paused", "true"];
const PAUSED: &str = "tokio::time::pause";
type Says = fn(&[&str]) -> bool;

pub(super) struct Said {
    pub relaxes: bool,
    pub skips: bool,
    /// The title a parameterised test gives this case.
    pub case: Option<String>,
}

pub(super) fn said(written: &str) -> Said {
    let plain = written.replace("r#", "");
    let words = words(&plain);
    Said {
        relaxes: asks(Question {
            words: &words,
            says: relaxes,
        }),
        skips: asks(Question {
            words: &words,
            says: ignores,
        }),
        case: case(Attribute {
            written: &plain,
            words: &words,
        }),
    }
}

struct Question<'held> {
    words: &'held [&'held str],
    says: Says,
}

/// The attribute says it, or a `cfg_attr` adds it.
fn asks(asked: Question<'_>) -> bool {
    let Question { words, says } = asked;
    let added = words.first() == Some(&"cfg_attr");
    says(words) || (added && (1..words.len()).any(|at| says(&words[at..])))
}

fn relaxes(words: &[&str]) -> bool {
    matches!(
        words,
        ["allow" | "expect" | "rustfmt_skip", ..]
            | ["rustfmt" | "mutants", "skip", ..]
            | ["coverage", "off", ..]
    )
}

fn ignores(words: &[&str]) -> bool {
    match words {
        ["ignore", ..] => true,
        ["test_case", rest @ ..] => rest.contains(&"ignore") || rest.contains(&"inconclusive"),
        _ => false,
    }
}

struct Attribute<'held> {
    written: &'held str,
    words: &'held [&'held str],
}

/// `case::name` of rstest, or the `; "name"` of test_case.
fn case(asked: Attribute<'_>) -> Option<String> {
    let Attribute { written, words } = asked;
    if written.starts_with("case::") {
        return words.get(1).map(|name| name.to_string());
    }
    if words.first() != Some(&"test_case") {
        return None;
    }
    let title = written.rsplit_once(';')?.1.trim_start();
    let title = title.strip_prefix('"')?.split('"').next();
    title.map(str::to_string)
}

/// The paths a condition adds, and the clock a paused test fakes.
pub(super) fn added(written: &str) -> Vec<String> {
    let words = words(written);
    let mut pairs = words.windows(PAUSING.len());
    let paused = pairs.any(|pair| pair == PAUSING);
    let paused = paused.then(|| PAUSED.to_string());
    if !matches!(words.first(), Some(&"cfg_attr" | &"derive")) {
        return paused.into_iter().collect();
    }
    let outside = written.split('"').step_by(EVERY_OTHER);
    let parts = outside.flat_map(|part| part.split(|letter: char| !is_of_a_path(letter)));
    let paths = parts.filter(|part| part.contains("::"));
    paths.map(str::to_string).chain(paused).collect()
}

fn is_of_a_path(letter: char) -> bool {
    is_of_a_word(letter) || letter == ':'
}

/// The words outside the quoted strings.
fn words(written: &str) -> Vec<&str> {
    let outside = written.split('"').step_by(EVERY_OTHER);
    let parts = outside.flat_map(|part| part.split(|letter: char| !is_of_a_word(letter)));
    parts.filter(|word| !word.is_empty()).collect()
}

fn is_of_a_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}
