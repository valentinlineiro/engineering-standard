const RECORD_DIGITS: usize = 4;

#[derive(Clone)]
pub struct Body {
    pub raw: String,
    pub content: String,
    pub items: Vec<String>,
}

#[derive(Clone)]
pub struct Section {
    pub level: usize,
    pub title: String,
    pub body: Body,
}

#[derive(Clone)]
pub struct Lead {
    pub summary: Option<String>,
    pub preamble: bool,
}

#[derive(Clone)]
pub struct Outline {
    pub sections: Vec<Section>,
    pub links: Vec<String>,
    pub lead: Lead,
}

#[derive(Clone)]
pub struct Document {
    pub path: String,
    pub text: String,
    pub outline: Outline,
}

impl Document {
    pub fn section(&self, title: &str) -> Option<&Section> {
        let below_title = self.outline.sections.iter().filter(|found| found.level > 1);
        let mut named = below_title.filter(|found| found.title == title);
        named.next()
    }

    pub fn is_record(&self) -> bool {
        let name = self
            .path
            .strip_prefix("docs/decisions/")
            .unwrap_or_default();
        let digits = name.chars().take_while(char::is_ascii_digit).count();
        digits == RECORD_DIGITS && name[digits..].starts_with('-')
    }

    pub fn status(&self) -> Option<&str> {
        let (front, _) = self.text.strip_prefix("---\n")?.split_once("\n---")?;
        let line = front
            .lines()
            .find_map(|line| line.strip_prefix("status:"))?;
        let value = line.trim().trim_matches(['"', '\'']);
        (!value.is_empty()).then_some(value)
    }

    pub fn is_settled(&self) -> bool {
        let settled = ["accepted", "deprecated", "superseded"];
        let status = self.status().unwrap_or_default();
        self.is_record() && settled.iter().any(|word| status.starts_with(word))
    }
}

impl Section {
    pub fn has_id(&self, prefix: &str) -> bool {
        self.body.items.iter().any(|item| {
            let number = item.strip_prefix(prefix);
            number.is_some_and(|rest| rest.starts_with(|digit: char| digit.is_ascii_digit()))
        })
    }
}
