use super::{Token, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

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

/// A repeated run and how many tokens it has.
#[derive(Clone, Copy)]
struct Copied {
    pair: Pair,
    length: usize,
}

struct Search<'held> {
    tree: &'held Tree<'held>,
    /// The first place of each window of tokens.
    seen: HashMap<u64, Spot>,
    found: Vec<Copied>,
    /// Where the next run of the unit may start.
    free: usize,
}

/// CC-1, duplicated code.
pub fn duplication(units: &[Unit]) -> Report {
    let mut ordered: Vec<&Unit> = units.iter().collect();
    ordered.sort_by(|left, right| left.path.cmp(&right.path));
    let tree = Tree { units: ordered };
    let copies = tree.copies().into_iter();
    Report {
        violations: copies.map(|copy| tree.violation(copy)).collect(),
    }
}

impl<'held> Tree<'held> {
    fn tokens(&self, unit: usize) -> &'held [Token] {
        &self.units[unit].facts.form.measured.tokens
    }

    /// Each repeated run once.
    fn copies(&'held self) -> Vec<Copied> {
        let mut search = Search {
            tree: self,
            seen: HashMap::new(),
            found: Vec::new(),
            free: 0,
        };
        (0..self.units.len()).for_each(|unit| search.scan(unit));
        search.found
    }

    fn violation(&self, copy: Copied) -> Violation {
        let Copied { pair, length } = copy;
        let line = |spot: Spot| self.tokens(spot.unit)[spot.at].line;
        let message = format!(
            "line {}: {length} tokens repeat {} line {}",
            line(pair.later),
            self.units[pair.earlier.unit].path,
            line(pair.earlier)
        );
        let path = &self.units[pair.later.unit].path;
        Finding { path, message }.under("CC-1")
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
        both.take_while(|(left, right)| left.text == right.text)
            .count()
    }
}

impl Search<'_> {
    fn scan(&mut self, unit: usize) {
        self.free = 0;
        let count = self.tree.tokens(unit).len().saturating_sub(TOKENS - 1);
        (0..count).for_each(|at| self.visit(Spot { unit, at }));
    }

    fn visit(&mut self, later: Spot) {
        let window = &self.tree.tokens(later.unit)[later.at..later.at + TOKENS];
        let mut hasher = DefaultHasher::new();
        window.iter().for_each(|token| token.text.hash(&mut hasher));
        let earlier = *self.seen.entry(hasher.finish()).or_insert(later);
        let apart = earlier.unit != later.unit || earlier.at + TOKENS <= later.at;
        if later.at >= self.free && apart {
            let pair = Pair { later, earlier };
            let length = self.tree.length(pair);
            if length >= TOKENS {
                self.free = later.at + length;
                self.found.push(Copied { pair, length });
            }
        }
    }
}
