//! A repository of two commits, and its tests with the code of the first.

use crate::compiled::{File, Layout, repository};
use crate::scratch::committed;
use crate::told::told;
use gate::checks::application::runner::{Runner, Unfixed};
use gate::checks::domain::change::Fix;
use gate::checks::infrastructure::out::runner::Nextest;
use std::fs;
use std::path::Path;

/// The first commit, and what the second adds or overwrites.
pub struct Fixed {
    pub before: Layout,
    pub after: &'static [File],
}

/// Writes the files over the repository and commits them.
fn second(files: &'static [File]) -> impl Fn(&Path) {
    move |root| {
        for file in files {
            let path = root.join(file.path);
            fs::create_dir_all(path.parent().expect("folder")).expect("folder");
            fs::write(path, file.text).expect("file");
        }
        committed(root);
    }
}

/// How many unit tests ran on the code of the first commit, and whether they built.
pub fn unfixed(fixed: Fixed) -> Result<String, String> {
    let Fixed { before, after } = fixed;
    let root = repository(&before);
    second(after)(&root);
    let restored = &["src/main".to_string()];
    let levels = &["unit".to_string()];
    let fix = Fix {
        product: "",
        restored,
        levels,
    };
    let found = Nextest::new(root).without(Unfixed {
        base: "HEAD~1",
        fix,
    });
    told(found).map(|rerun| format!("{} {}", rerun.ran.len(), rerun.unbuilt.is_none()))
}
