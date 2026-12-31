use super::Step;
use pulldown_cmark::{Event, Tag, TagEnd};
use std::ops::Range;

pub(super) struct Heading {
    pub level: usize,
    pub title: String,
    pub span: Range<usize>,
}

pub(super) struct Piece {
    pub at: usize,
    pub text: String,
}

pub(super) struct Spans {
    pub headings: Vec<Heading>,
    pub content: Vec<Piece>,
    pub items: Vec<Piece>,
}

impl Spans {
    pub fn of(steps: &[Step]) -> Self {
        Self {
            headings: headings(steps),
            content: content(steps),
            items: items(steps),
        }
    }
}

#[derive(Default)]
struct Headings {
    found: Vec<Heading>,
    nested: i32,
    open: Option<Heading>,
}

impl Headings {
    fn read(&mut self, step: &Step) {
        match &step.event {
            Event::Start(Tag::BlockQuote(_) | Tag::List(_)) => self.nested += 1,
            Event::End(TagEnd::BlockQuote(_) | TagEnd::List(_)) => self.nested -= 1,
            Event::Start(Tag::Heading { level, .. }) if self.nested == 0 => {
                self.open = Some(Heading {
                    level: *level as usize,
                    title: String::new(),
                    span: step.span.clone(),
                });
            }
            Event::End(TagEnd::Heading(_)) => self.found.extend(self.open.take()),
            Event::Text(text) | Event::Code(text) => self.extend(text),
            _ => {}
        }
    }

    fn extend(&mut self, text: &str) {
        if let Some(heading) = self.open.as_mut() {
            heading.title.push_str(text);
        }
    }
}

fn headings(steps: &[Step]) -> Vec<Heading> {
    let mut reader = Headings::default();
    steps.iter().for_each(|step| reader.read(step));
    reader.found
}

const OPENS: &str = "<!--";
const CLOSES: &str = "-->";

/// HTML arrives a line at a time: a comment stays open until it is closed.
#[derive(Default)]
struct Commenting {
    open: bool,
}

impl Commenting {
    /// What the HTML holds outside comments.
    fn outside(&mut self, html: &str) -> String {
        let mut rest = html;
        let mut kept = String::new();
        loop {
            let marker = if self.open { CLOSES } else { OPENS };
            let Some((before, after)) = rest.split_once(marker) else {
                break;
            };
            if !self.open {
                kept.push_str(before);
            }
            self.open = !self.open;
            rest = after;
        }
        if !self.open {
            kept.push_str(rest);
        }
        kept
    }

    fn visible(&mut self, step: &Step) -> Option<Piece> {
        let text = match &step.event {
            Event::Text(text) | Event::Code(text) => text.to_string(),
            Event::Html(html) | Event::InlineHtml(html) => self.outside(html),
            Event::SoftBreak | Event::HardBreak | Event::End(TagEnd::Paragraph) => " ".to_string(),
            Event::Start(Tag::Image { .. }) => "image".to_string(),
            _ => return None,
        };
        let at = step.span.start;
        Some(Piece { at, text })
    }
}

fn content(steps: &[Step]) -> Vec<Piece> {
    let mut heading = false;
    let outside = steps.iter().filter(move |step| {
        match step.event {
            Event::Start(Tag::Heading { .. }) => heading = true,
            Event::End(TagEnd::Heading(_)) => heading = false,
            _ => {}
        }
        !heading
    });
    let mut commenting = Commenting::default();
    outside
        .filter_map(|step| commenting.visible(step))
        .collect()
}

pub(super) fn is_comment(html: &str) -> bool {
    html.trim_start().starts_with("<!--")
}

#[derive(Default)]
struct Items {
    found: Vec<Piece>,
    depth: i32,
    text: String,
}

impl Items {
    fn read(&mut self, step: &Step) {
        match &step.event {
            Event::Start(Tag::Item) => self.depth += 1,
            Event::End(TagEnd::Item) => self.close(step.span.start),
            Event::Text(part) | Event::Code(part) if self.depth > 0 => self.text.push_str(part),
            Event::SoftBreak | Event::HardBreak | Event::Start(Tag::List(_)) => self.text.push(' '),
            _ => {}
        }
    }

    fn close(&mut self, at: usize) {
        self.depth -= 1;
        if self.depth == 0 {
            let whole = std::mem::take(&mut self.text);
            let text = whole.trim().to_string();
            self.found.push(Piece { at, text });
        }
    }
}

fn items(steps: &[Step]) -> Vec<Piece> {
    let mut reader = Items::default();
    steps.iter().for_each(|step| reader.read(step));
    reader.found
}

pub(super) fn links(steps: &[Step]) -> Vec<String> {
    let found = steps.iter().flat_map(|step| match &step.event {
        Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => {
            vec![dest_url.to_string()]
        }
        Event::Html(html) | Event::InlineHtml(html) if !is_comment(html) => attributes(html),
        _ => Vec::new(),
    });
    found.collect()
}

fn attributes(html: &str) -> Vec<String> {
    let quoted = ["href=\"", "src=\""].iter();
    let values = quoted.flat_map(|name| html.split(name).skip(1));
    let ends = values.filter_map(|rest| rest.split('"').next());
    ends.map(str::to_string).collect()
}
