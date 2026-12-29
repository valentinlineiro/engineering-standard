//! What a comment holds that COM-2 bans.

use super::Comment;

const BANNER: &str = "-=*#~/_+─═";
const BANNER_LENGTH: usize = 4;
/// What an attribution starts with, before the name of a person.
const AUTHORS: [&str; 4] = ["author:", "written by", "created by", "modified by"];
const AUTHOR_TAG: &str = "@author";
/// What a list puts before a line.
const BULLETS: [char; 3] = ['-', '*', ' '];
const WORK: [&str; 3] = ["TODO", "FIXME", "HACK"];
const LINKS: [&str; 2] = ["http://", "https://"];
/// `2026-01-31`: a digit at each `0`.
const DATE: &str = "0000-00-00";

/// A line that starts or ends with a run, or is nothing else.
pub(super) fn is_banner(comment: &Comment) -> bool {
    let mut lines = comment.text.lines().map(str::trim);
    lines.any(|line| {
        let letters: Vec<char> = line.chars().collect();
        let ends = [letters.first_chunk(), letters.last_chunk()];
        let mut drawn = ends.into_iter().flatten().filter(is_run);
        drawn.any(|run| !is_heading(run) || letters.iter().all(|held| is_drawn(*held)))
    })
}

fn is_run(run: &&[char; BANNER_LENGTH]) -> bool {
    run.iter().all(|letter| is_drawn(*letter))
}

fn is_drawn(letter: char) -> bool {
    BANNER.contains(letter)
}

/// `####` opens a heading in documentation.
fn is_heading(run: &[char; BANNER_LENGTH]) -> bool {
    run.iter().all(|letter| *letter == '#')
}

pub(super) fn is_record(comment: &Comment) -> bool {
    comment.text.lines().any(|line| {
        let line = line.trim_start_matches(BULLETS);
        is_dated(line) || is_attributed(line)
    })
}

fn is_attributed(line: &str) -> bool {
    let lower = line.to_lowercase();
    let after = AUTHORS.iter().find_map(|author| {
        let held = lower.starts_with(author).then_some(author.len())?;
        line.get(held..)
    });
    let named = after.map(str::trim_start);
    let named = named.is_some_and(|name| name.starts_with(char::is_uppercase));
    named || lower.starts_with(AUTHOR_TAG)
}

/// A date, and not the start of a timestamp.
fn is_dated(line: &str) -> bool {
    let start = line.chars().take(DATE.len());
    let shape: String = start
        .map(|letter| if letter.is_ascii_digit() { '0' } else { letter })
        .collect();
    let after = line.chars().nth(DATE.len());
    shape == DATE && after != Some('T')
}

pub(super) fn is_loose_work(comment: &Comment) -> bool {
    let mut words = comment
        .text
        .split(|letter: char| !letter.is_ascii_alphabetic());
    let work = words.any(|word| WORK.contains(&word));
    let linked = LINKS.iter().any(|link| comment.text.contains(link));
    let mut numbered = comment.text.split('#').skip(1);
    let numbered = numbered.any(|rest| rest.starts_with(|first: char| first.is_ascii_digit()));
    work && !linked && !numbered && !is_ticketed(&comment.text)
}

/// `ABC-123`, the reference of a tracker.
fn is_ticketed(written: &str) -> bool {
    let parts = written.split(|letter: char| !letter.is_ascii_alphanumeric() && letter != '-');
    let mut pairs = parts.filter_map(|part| part.split_once('-'));
    pairs.any(|(key, number)| {
        let keyed = key.len() > 1 && key.chars().all(|held| held.is_ascii_uppercase());
        let numbered = !number.is_empty() && number.chars().all(|held| held.is_ascii_digit());
        keyed && numbered
    })
}
