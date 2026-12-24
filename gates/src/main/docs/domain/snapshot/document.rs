#[derive(Clone)]
pub struct Section {
    pub level: usize,
    pub title: String,
    pub body: String,
}

#[derive(Clone)]
pub struct Document {
    pub path: String,
    pub text: String,
    pub sections: Vec<Section>,
    pub links: Vec<String>,
}

impl Document {
    pub fn section(&self, title: &str) -> Option<&Section> {
        self.sections.iter().find(|section| section.title == title)
    }

    pub fn is_record(&self) -> bool {
        self.path.starts_with("docs/decisions/")
    }

    pub fn status(&self) -> Option<&str> {
        let front = self.text.strip_prefix("---\n")?.split("\n---").next()?;
        front
            .lines()
            .find_map(|line| line.strip_prefix("status:"))
            .map(str::trim)
    }

    pub fn is_settled(&self) -> bool {
        let settled = ["accepted", "deprecated", "superseded"];
        let status = self.status().unwrap_or_default();
        self.is_record() && settled.iter().any(|word| status.starts_with(word))
    }
}

impl Section {
    pub fn items(&self) -> impl Iterator<Item = &str> {
        self.body.lines().filter_map(item)
    }
}

fn item(line: &str) -> Option<&str> {
    let numbered = line.trim_start_matches(|digit: char| digit.is_ascii_digit());
    line.strip_prefix("- ")
        .or_else(|| numbered.strip_prefix(". "))
}
