mod blocks;
mod spans;

use crate::checks::domain::snapshot::{Body, Document, Outline, Section};
use pulldown_cmark::{Event, Options, Parser};
use spans::{Heading, Piece, Spans};
use std::ops::Range;

pub struct Source {
    pub path: String,
    pub text: String,
}

struct Step<'held> {
    event: Event<'held>,
    span: Range<usize>,
}

pub fn parse(source: Source) -> Document {
    let options = Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
    let events = Parser::new_ext(&source.text, options).into_offset_iter();
    let steps: Vec<Step> = events.map(|(event, span)| Step { event, span }).collect();
    let spans = Spans::of(&steps);
    let outline = Outline {
        sections: sections((&source.text, spans).into()),
        links: spans::links(&steps),
        lead: blocks::lead(&steps),
    };
    Document {
        path: source.path,
        text: source.text,
        outline,
    }
}

/// A heading and its place among them.
struct Placed<'held> {
    index: usize,
    heading: &'held Heading,
}

struct Page<'held> {
    text: &'held str,
    spans: Spans,
}

impl<'held> From<(&'held String, Spans)> for Page<'held> {
    fn from((text, spans): (&'held String, Spans)) -> Self {
        Self { text, spans }
    }
}

fn sections(page: Page) -> Vec<Section> {
    let headings = page.spans.headings.iter().enumerate();
    headings
        .map(|(index, heading)| page.section(Placed { index, heading }))
        .collect()
}

impl Page<'_> {
    fn section(&self, found: Placed<'_>) -> Section {
        let Placed { index, heading } = found;
        let mut later = self.spans.headings.iter().skip(index + 1);
        let next = later.find(|other| other.level <= heading.level);
        let end = next.map_or(self.text.len(), |other| other.span.start);
        let range = heading.span.end..end;
        let inside = |piece: &&Piece| range.contains(&piece.at);
        let content = self.spans.content.iter().filter(inside);
        let items = self.spans.items.iter().filter(inside);
        let body = Body {
            raw: self.text[range.clone()].to_string(),
            content: content.map(|piece| piece.text.as_str()).collect(),
            items: items.map(|piece| piece.text.clone()).collect(),
        };
        Section {
            level: heading.level,
            title: heading.title.clone(),
            body,
        }
    }
}
