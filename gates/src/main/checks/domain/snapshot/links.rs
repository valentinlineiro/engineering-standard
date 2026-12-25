use super::{Document, Finding, Parts, Violation};
use percent_encoding::percent_decode_str;

struct Link<'held> {
    from: &'held Document,
    target: &'held str,
}

pub fn check(parts: &Parts) -> Vec<Violation> {
    let links = parts.open_documents().flat_map(|from| {
        let targets = from.outline.links.iter();
        targets.map(move |target| Link { from, target })
    });
    let tree = Tree {
        paths: &parts.paths,
    };
    let broken = links.filter(|link| tree.breaks(link));
    broken.map(finding).collect()
}

fn finding(link: Link) -> Violation {
    let found = Finding {
        path: &link.from.path,
        message: format!("broken link {}", link.target),
    };
    found.under("DOC-3")
}

struct Tree<'held> {
    paths: &'held [String],
}

impl Tree<'_> {
    fn breaks(&self, link: &Link) -> bool {
        let file = link.target.split(['#', '?']).next().unwrap_or_default();
        if file.is_empty() || is_external(file) {
            return false;
        }
        let decoded = percent_decode_str(file).decode_utf8_lossy();
        let from = Link {
            from: link.from,
            target: &decoded,
        };
        !resolve(from).is_some_and(|path| self.holds(&path))
    }

    fn holds(&self, path: &str) -> bool {
        let folder = format!("{path}/");
        let mut paths = self.paths.iter();
        path.is_empty() || paths.any(|kept| kept == path || kept.starts_with(&folder))
    }
}

fn is_external(target: &str) -> bool {
    let first = target.split('/').next().unwrap_or_default();
    target.starts_with("//") || (first.contains(':') && !first.starts_with('.'))
}

fn resolve(link: Link) -> Option<String> {
    let mut folders: Vec<&str> = link.from.path.split('/').collect();
    folders.pop();
    if link.target.starts_with('/') {
        folders.clear();
    }
    for part in link.target.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                folders.pop()?;
            }
            name => folders.push(name),
        }
    }
    Some(folders.join("/"))
}
