use super::{Token, Unit};
use crate::checks::domain::shared::{Finding, Report};
use std::collections::HashMap;

const TOKENS: usize = 100;

/// A token of a unit, by the unit's order and the token's position.
#[derive(Clone, Copy)]
struct Spot {
    unit: usize,
    at: usize,
}

/// A later run and the earlier one it repeats.
#[derive(Clone, Copy)]
struct Pair {
    later: Spot,
    earlier: Spot,
}

struct Tree<'held> {
    units: Vec<&'held Unit>,
}

/// CC-1, duplicated code.
pub fn duplication(units: &[Unit]) -> Report {
    let mut ordered: Vec<&Unit> = units.iter().collect();
    ordered.sort_by(|a, b| a.path.cmp(&b.path));
    let tree = Tree { units: ordered };
    let copies = tree.copies();
    let violations = copies.into_iter().map(|copy| {
        let (pair, length) = copy;
        let (later, earlier) = (tree.units[pair.later.unit], tree.units[pair.earlier.unit]);
        let line = |spot: Spot| tree.tokens(spot.unit)[spot.at].line;
        let message = format!(
            "line {}: {length} tokens repeat {} line {}",
            line(pair.later),
            earlier.path,
            line(pair.earlier)
        );
        let path = &later.path;
        Finding { path, message }.under("CC-1")
    });
    Report {
        violations: violations.collect(),
    }
}

impl<'held> Tree<'held> {
    fn tokens(&self, unit: usize) -> &'held [Token] {
        &self.units[unit].facts.measured.tokens
    }

    /// Each repeated run once, with its length.
    fn copies(&self) -> Vec<(Pair, usize)> {
        let mut seen: HashMap<Vec<&str>, Spot> = HashMap::new();
        let mut found = Vec::new();
        for unit in 0..self.units.len() {
            let tokens = self.tokens(unit);
            let mut free = 0;
            for (at, window) in tokens.windows(TOKENS).enumerate() {
                let words = window.iter().map(|token| token.text.as_str()).collect();
                let later = Spot { unit, at };
                let earlier = *seen.entry(words).or_insert(later);
                let apart = earlier.unit != unit || earlier.at + TOKENS <= at;
                if at >= free && apart {
                    let pair = Pair { later, earlier };
                    let length = self.length(pair);
                    free = at + length;
                    found.push((pair, length));
                }
            }
        }
        found
    }

    /// How far the two runs stay equal without one reaching into the other.
    fn length(&self, pair: Pair) -> usize {
        let Pair { later, earlier } = pair;
        let first = &self.tokens(earlier.unit)[earlier.at..];
        let second = &self.tokens(later.unit)[later.at..];
        let room = if later.unit == earlier.unit {
            later.at - earlier.at
        } else {
            first.len()
        };
        let both = first.iter().take(room).zip(second);
        both.take_while(|(a, b)| a.text == b.text).count()
    }
}
