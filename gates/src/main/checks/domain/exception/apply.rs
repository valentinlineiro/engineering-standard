use super::unread::{Unexcepted, unexcepted};
use super::unused::{Excepting, excepted};
use super::{Register, Review, expired, malformed, unassessed};
use crate::checks::domain::coverage::assess::{Ran, Window};
use crate::checks::domain::shared::{ReadError, Report};

pub(super) const RULES: [&[&str]; 3] = [&["EXC-1"], &["EXC-2"], &["EXC-3"]];

/// The lines of the file, what the checks found and the dates that count.
pub struct Applying<'held> {
    pub lines: Result<Vec<String>, ReadError>,
    pub standing: Result<Vec<String>, ReadError>,
    pub ran: Vec<Ran>,
    pub window: &'held Window,
}

/// Drops the excepted findings and adds what the lines themselves break.
pub fn applied(asked: Applying<'_>) -> Vec<Ran> {
    match asked.lines {
        Ok(lines) => registered(Registered {
            lines,
            standing: asked.standing,
            ran: asked.ran,
            window: asked.window,
        }),
        Err(error) => unexcepted(Unexcepted {
            ran: asked.ran,
            error,
        }),
    }
}

struct Registered<'held> {
    lines: Vec<String>,
    standing: Result<Vec<String>, ReadError>,
    ran: Vec<Ran>,
    window: &'held Window,
}

fn registered(asked: Registered<'_>) -> Vec<Ran> {
    let Registered {
        lines,
        standing,
        ran,
        window,
    } = asked;
    let register = register(Written {
        lines,
        standing,
        ran: &ran,
    });
    let register = &register;
    under_register(Excepting {
        register,
        ran,
        window,
    })
}

/// Drops what the lines except and adds what they break.
fn under_register(asked: Excepting<'_>) -> Vec<Ran> {
    let (register, window) = (asked.register, asked.window);
    let (mut ran, unused) = excepted(asked);
    ran.extend(of_the_lines(Lines {
        register,
        window,
        unused,
    }));
    ran
}

struct Lines<'held> {
    register: &'held Register,
    window: &'held Window,
    unused: Result<Report, ReadError>,
}

/// What the lines themselves break, one run for each exception rule.
fn of_the_lines(asked: Lines<'_>) -> impl Iterator<Item = Ran> {
    let Lines {
        register,
        window,
        unused,
    } = asked;
    let review = || Review { register, window };
    let first = unassessed(register).map_or_else(|| Ok(malformed(review())), Err);
    let outcomes = [first, Ok(expired(review())), unused];
    let judged = RULES.into_iter().zip(outcomes);
    judged.map(|(rules, outcome)| Ran { rules, outcome })
}

struct Written<'held> {
    lines: Vec<String>,
    standing: Result<Vec<String>, ReadError>,
    ran: &'held [Ran],
}

fn register(found: Written<'_>) -> Register {
    let Written {
        lines,
        standing,
        ran,
    } = found;
    let checked = ran.iter().flat_map(|ran| ran.rules.iter());
    let checked = checked.chain(RULES.into_iter().flatten()).copied();
    Register {
        checked: checked.collect(),
        lines,
        standing,
    }
}
