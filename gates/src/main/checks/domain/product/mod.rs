//! The source units of each product, as the Rust adapter recognises them.

mod format;
mod layout;
mod placement;

pub use format::format;
pub use layout::layout;
pub use placement::placement;

use crate::checks::domain::contents::Tracked;
use crate::checks::domain::shared::{ReadError, is_fixture};

const MANIFEST: &str = "Cargo.toml";
/// Code in these has no adapter yet, so nothing about it can be told.
const UNADAPTED: [&str; 14] = [
    "c", "cc", "cpp", "cs", "go", "java", "js", "jsx", "kt", "php", "py", "rb", "ts", "tsx",
];

pub struct Unit {
    /// The path in the repository.
    pub path: String,
    /// The folder of its product, empty or ending in a slash.
    pub root: String,
    /// The path inside its product.
    pub name: String,
    pub edition: String,
    pub text: String,
}

struct Product<'a> {
    root: &'a str,
    manifest: &'a Tracked,
}

pub fn units(files: &[Tracked]) -> Result<Vec<Unit>, ReadError> {
    let judged = || files.iter().filter(|file| !is_fixture(&file.path));
    if let Some(file) = judged().find(|file| is_unadapted(&file.path)) {
        return unreadable(format!("{}: no adapter for its language", file.path));
    }
    let products: Vec<Product> = judged().filter_map(product).collect();
    let sources = judged().filter(|file| file.path.ends_with(".rs"));
    sources.map(|file| unit((file, &products))).collect()
}

fn product(file: &Tracked) -> Option<Product<'_>> {
    let root = file.path.strip_suffix(MANIFEST)?;
    let whole = root.is_empty() || root.ends_with('/');
    whole.then_some(Product {
        root,
        manifest: file,
    })
}

fn is_unadapted(path: &str) -> bool {
    let code = path.rsplit_once('.').map(|parts| parts.1);
    let in_source = path.split('/').any(|folder| folder == "src");
    in_source && code.is_some_and(|extension| UNADAPTED.contains(&extension))
}

fn unit(asked: (&Tracked, &[Product])) -> Result<Unit, ReadError> {
    let (file, products) = asked;
    let holding = products.iter().filter(|p| file.path.starts_with(p.root));
    let Some(product) = holding.max_by_key(|product| product.root.len()) else {
        return unreadable(format!("{}: no Cargo.toml above it", file.path));
    };
    Ok(Unit {
        path: file.path.clone(),
        root: product.root.to_string(),
        name: file.path[product.root.len()..].to_string(),
        edition: edition(product.manifest)?,
        text: text(file)?,
    })
}

fn text(file: &Tracked) -> Result<String, ReadError> {
    let text = String::from_utf8(file.bytes.clone());
    text.or_else(|_| unreadable(format!("{}: not UTF-8", file.path)))
}

/// Cargo takes 2015 when a manifest names none.
fn edition(manifest: &Tracked) -> Result<String, ReadError> {
    let text = text(manifest)?;
    let mut lines = text.lines().map(str::trim);
    let Some(line) = lines.find(|line| line.starts_with("edition")) else {
        return Ok("2015".to_string());
    };
    match line.split('"').nth(1) {
        Some(edition) => Ok(edition.to_string()),
        None => unreadable(format!("{}: the edition is not written", manifest.path)),
    }
}

fn unreadable<T>(message: String) -> Result<T, ReadError> {
    Err(ReadError { message })
}

/// Whether a unit holds nothing but `mod` and `use` declarations.
fn declares_only(text: &str) -> bool {
    let code = text.lines().map(str::trim).filter(|line| {
        let attribute = line.starts_with('#') && line.ends_with(']');
        !line.starts_with("//") && !attribute
    });
    let code: Vec<&str> = code.collect();
    let code = code.join("\n");
    code.split(';').all(is_declaration)
}

fn is_declaration(statement: &str) -> bool {
    let statement = statement.trim();
    let bare = match statement.strip_prefix("pub(") {
        Some(rest) => rest.split_once(')').map_or(statement, |found| found.1),
        None => statement.strip_prefix("pub ").unwrap_or(statement),
    };
    let bare = bare.trim_start();
    let module = bare.starts_with("mod ") && !bare.contains('{');
    bare.is_empty() || bare.starts_with("use ") || module
}
