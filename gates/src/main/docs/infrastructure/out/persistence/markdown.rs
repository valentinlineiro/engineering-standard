use crate::docs::domain::snapshot::{Document, Section};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use std::ops::Range;

pub struct Source {
    pub path: String,
    pub text: String,
}

struct Heading {
    level: usize,
    title: String,
    span: Range<usize>,
}

#[derive(Default)]
struct Reader {
    headings: Vec<Heading>,
    links: Vec<String>,
    open: Option<Heading>,
}

impl Reader {
    fn read(&mut self, step: (Event, Range<usize>)) {
        let (event, span) = step;
        match event {
            Event::Start(tag) => self.start((tag, span)),
            Event::End(TagEnd::Heading(_)) => self.headings.extend(self.open.take()),
            Event::Text(text) | Event::Code(text) => self.append(&text),
            _ => {}
        }
    }

    fn start(&mut self, step: (Tag, Range<usize>)) {
        let (tag, span) = step;
        match tag {
            Tag::Heading { level, .. } => {
                let level = level as usize;
                let title = String::new();
                self.open = Some(Heading { level, title, span });
            }
            Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => {
                self.links.push(dest_url.into_string());
            }
            _ => {}
        }
    }

    fn append(&mut self, text: &str) {
        if let Some(heading) = self.open.as_mut() {
            heading.title.push_str(text);
        }
    }
}

pub fn parse(source: Source) -> Document {
    let mut reader = Reader::default();
    let options = Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
    let events = Parser::new_ext(&source.text, options).into_offset_iter();
    events.for_each(|step| reader.read(step));
    let sections = sections((&source.text, &reader.headings));
    Document {
        path: source.path,
        text: source.text,
        sections,
        links: reader.links,
    }
}

fn sections(page: (&str, &[Heading])) -> Vec<Section> {
    let (text, headings) = page;
    let section = |(index, heading): (usize, &Heading)| {
        let mut later = headings.iter().skip(index + 1);
        let next = later.find(|other| other.level <= heading.level);
        let end = next.map_or(text.len(), |other| other.span.start);
        Section {
            level: heading.level,
            title: heading.title.clone(),
            body: text[heading.span.end..end].to_string(),
        }
    };
    headings.iter().enumerate().map(section).collect()
}
