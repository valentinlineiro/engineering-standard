//! Which files are code the gate has no adapter for.

use crate::checks::domain::contents::Tracked;

/// What a `src/` folder may hold besides Rust.
const DATA: [&str; 26] = [
    "bin", "css", "csv", "ftl", "gif", "html", "ico", "jpeg", "jpg", "json", "lock", "md", "otf",
    "png", "po", "snap", "sql", "svg", "toml", "ttf", "txt", "webp", "woff", "woff2", "xml",
    "yaml",
];
/// Code that is told anywhere, not only under `src/`.
const CODE: [&str; 19] = [
    "c", "cc", "cjs", "cpp", "cs", "go", "java", "js", "jsx", "kt", "mjs", "php", "py", "rb",
    "scala", "svelte", "swift", "ts", "vue",
];
const TSX: &str = "tsx";
/// The scripts of the platform that runs the gates are no product.
const PLATFORM: &str = ".github/";

pub(super) fn is_under_source(path: &str) -> bool {
    let mut folders = path.split('/').rev().skip(1);
    folders.any(|folder| folder == "src")
}

pub(super) fn is_unadapted(file: &Tracked) -> bool {
    if file.link {
        return false;
    }
    let name = file.path.rsplit('/').next().unwrap_or_default();
    let extension = name.rsplit_once('.').map(|parts| parts.1.to_lowercase());
    let extension = extension.unwrap_or_default();
    if is_under_source(&file.path) {
        let known = extension == "rs" || extension == "yml" || DATA.contains(&extension.as_str());
        !known && !name.starts_with('.')
    } else {
        let code = extension == TSX || CODE.contains(&extension.as_str());
        code && !file.path.starts_with(PLATFORM)
    }
}
