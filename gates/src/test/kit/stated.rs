//! The values a fixture states instead of making them: the lines of each file
//! in `sizes`, the moments the clock reads in `clock`.

use crate::changes::StatedChanges;
use crate::clock::StatedClock;
use gate::checks::application::run_phase::Sources;
use gate::checks::domain::change::Size;
use std::cell::RefCell;
use std::fs;
use std::path::Path;

pub struct Stated {
    pub sizes: Option<String>,
    pub clock: Option<String>,
}

impl Stated {
    pub fn read(folder: &Path) -> Self {
        Self {
            sizes: written(&folder.join("sizes")),
            clock: written(&folder.join("clock")),
        }
    }

    /// The sources with what the fixture states in place of what is measured.
    pub fn sources(&self, sources: Sources) -> Sources {
        self.timed(self.sized(sources))
    }

    fn sized(&self, sources: Sources) -> Sources {
        let Some(sizes) = &self.sizes else {
            return sources;
        };
        let sizes = sizes.lines().map(size);
        Sources {
            changes: Box::new(StatedChanges {
                sizes: sizes.collect(),
                standing: Vec::new(),
            }),
            ..sources
        }
    }

    fn timed(&self, sources: Sources) -> Sources {
        let Some(clock) = &self.clock else {
            return sources;
        };
        let moments = clock.lines().map(|line| line.parse().expect("seconds"));
        let moments: Vec<u64> = moments.collect();
        Sources {
            clock: Box::new(StatedClock(RefCell::new(moments))),
            ..sources
        }
    }
}

/// A line of `sizes`: the lines and the path.
fn size(line: &str) -> Size {
    let (lines, path) = line.split_once(' ').expect("lines and path");
    Size {
        path: path.to_string(),
        lines: lines.parse().expect("lines"),
        added: false,
        deleted: false,
    }
}

/// The text of a file a fixture may have.
fn written(file: &Path) -> Option<String> {
    let there = file.exists();
    there.then(|| fs::read_to_string(file).expect("stated file"))
}
