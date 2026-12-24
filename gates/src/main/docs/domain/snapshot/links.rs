use super::{Document, Finding, Parts, Violation};

struct Link<'a> {
    from: &'a Document,
    target: &'a str,
}

pub fn check(parts: &Parts) -> Vec<Violation> {
    let open = parts
        .documents
        .iter()
        .filter(|document| !document.is_settled());
    let links = open.flat_map(|from| {
        let targets = from.links.iter();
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

struct Tree<'a> {
    paths: &'a [String],
}

impl Tree<'_> {
    fn breaks(&self, link: &Link) -> bool {
        let file = link.target.split('#').next().unwrap_or_default();
        if file.is_empty() || file.contains(':') {
            return false;
        }
        let from = Link {
            from: link.from,
            target: file,
        };
        !resolve(from).is_some_and(|path| self.holds(&path))
    }

    fn holds(&self, path: &str) -> bool {
        let folder = format!("{path}/");
        let mut paths = self.paths.iter();
        path.is_empty() || paths.any(|kept| kept == path || kept.starts_with(&folder))
    }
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
