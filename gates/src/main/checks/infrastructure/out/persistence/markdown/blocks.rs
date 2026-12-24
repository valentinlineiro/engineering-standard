use super::Step;
use crate::checks::domain::snapshot::Lead;
use pulldown_cmark::{Event, HeadingLevel, Tag, TagEnd};

enum Kind {
    Title,
    Paragraph,
    Quote,
    Skipped,
    Other,
}

struct Block {
    kind: Kind,
    text: String,
}

pub(super) fn lead(steps: &[Step]) -> Lead {
    let mut blocks = blocks(steps).into_iter();
    let mut read = blocks
        .by_ref()
        .filter(|block| !matches!(block.kind, Kind::Skipped));
    let titled = read
        .next()
        .is_some_and(|first| matches!(first.kind, Kind::Title));
    let body = read.find(|block| !is_badges(block));
    Lead {
        summary: body.and_then(summary),
        preamble: !titled,
    }
}

fn is_badges(block: &Block) -> bool {
    matches!(block.kind, Kind::Paragraph) && block.text.trim().is_empty()
}

fn summary(block: Block) -> Option<String> {
    match block.kind {
        Kind::Paragraph => Some(block.text),
        Kind::Quote => Some(">".to_string()),
        _ => None,
    }
}

#[derive(Default)]
struct Reader {
    blocks: Vec<Block>,
    depth: i32,
    image: i32,
}

impl Reader {
    fn read(&mut self, event: &Event) {
        if self.depth == 0 && !matches!(event, Event::End(_)) {
            let text = String::new();
            let kind = kind(event);
            self.blocks.push(Block { kind, text });
        }
        match event {
            Event::Start(Tag::Image { .. }) => self.image += 1,
            Event::End(TagEnd::Image) => self.image -= 1,
            Event::Text(part) | Event::Code(part) if self.image == 0 => self.append(part),
            Event::SoftBreak => self.append(" "),
            _ => {}
        }
        self.depth += nesting(event);
    }

    fn append(&mut self, part: &str) {
        if let Some(block) = self.blocks.last_mut() {
            block.text.push_str(part);
        }
    }
}

fn blocks(steps: &[Step]) -> Vec<Block> {
    let mut reader = Reader::default();
    steps.iter().for_each(|step| reader.read(&step.event));
    reader.blocks
}

fn nesting(event: &Event) -> i32 {
    match event {
        Event::Start(_) => 1,
        Event::End(_) => -1,
        _ => 0,
    }
}

fn kind(event: &Event) -> Kind {
    match event {
        Event::Start(Tag::Heading {
            level: HeadingLevel::H1,
            ..
        }) => Kind::Title,
        Event::Start(Tag::Paragraph) => Kind::Paragraph,
        Event::Start(Tag::BlockQuote(_)) => Kind::Quote,
        Event::Start(Tag::MetadataBlock(_)) => Kind::Skipped,
        Event::Start(Tag::HtmlBlock) => Kind::Skipped,
        _ => Kind::Other,
    }
}
