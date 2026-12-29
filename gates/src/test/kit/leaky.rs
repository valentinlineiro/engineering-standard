use crate::scratch::{Run, empty, git};
use gate::checks::application::scanner::Scanner;
use gate::checks::infrastructure::out::secrets::Betterleaks;
use std::collections::hash_map::RandomState;
use std::fs;
use std::hash::BuildHasher;
use std::path::{Path, PathBuf};

const LETTERS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
const TOKEN_LETTERS: u64 = 36;

/// A token of the right shape that no provider issued, new on every call.
pub fn token() -> String {
    let random = RandomState::new();
    let letters = (0..TOKEN_LETTERS).map(|position| {
        let drawn = random.hash_one(position) as usize % LETTERS.len();
        char::from(LETTERS[drawn])
    });
    format!("ghp_{}", letters.collect::<String>())
}

pub fn line() -> String {
    format!("token = \"{}\"\n", token())
}

pub struct Written<'held> {
    pub path: PathBuf,
    pub text: &'held str,
}

pub fn write(file: Written<'_>) {
    let Written { path, text } = file;
    fs::create_dir_all(path.parent().expect("parent")).expect("folder");
    fs::write(path, text).expect("file");
}

pub fn run(root: &Path) -> impl Fn(&[&str]) + '_ {
    move |arguments| git(Run { root, arguments })
}

/// A new repository with the file staged.
pub fn staged(name: &str) -> PathBuf {
    let root = empty(name);
    let path = root.join("a.rs");
    write(Written {
        path,
        text: &line(),
    });
    run(&root)(&["add", "-A"]);
    root
}

pub fn committed(name: &str) -> PathBuf {
    let root = staged(name);
    run(&root)(&["commit", "-qm", "state"]);
    root
}

/// Where each secret was found, and whether a commit holds it.
pub fn seen(root: PathBuf) -> Vec<String> {
    let leaks = Betterleaks::new(root).leaks().expect("scan");
    let places = leaks.into_iter().map(|leak| {
        let held = leak.commit.map_or("staged", |_| "committed");
        format!("{} {held}", leak.path.as_deref().unwrap_or("-"))
    });
    places.collect()
}
