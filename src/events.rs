//! Events written as text and read back, so that a document can be parsed before the app runs.
//!
//! An event is a line: its name and then its fields, each after a tab. A tag goes by the name of
//! the HTML element it renders as, where there is one, and its end has `/` in front. In a field
//! `\n` and `\r` stand for the characters of a line break, `\t` for a tab and `\\` for a backslash.
//! `*Hi*` is, with `⇥` for the tab:
//!
//! ```text
//! p
//! em
//! text⇥Hi
//! /em
//! /p
//! ```

use pulldown_cmark::{
    Alignment, BlockQuoteKind, CodeBlockKind, CowStr, Event, HeadingLevel, LinkType,
    MetadataBlockKind, Tag, TagEnd,
};

/// Writes a stream of pulldown-cmark [events](Event) as text, for [`events_from_str`].
///
/// It is for documents known before the app runs: a build script or a server parses them, and
/// the app only renders the events. The parser isn't in its wasm then.
///
/// ```
/// use vertigo_cmark::{
///     CMarkStyle, Options, SafeHtml, events_from_str, events_to_string, events_to_vertigo,
///     pulldown_cmark::Parser,
/// };
///
/// // In the build script
/// let parser = Parser::new_ext("# News\n\nIt's *live*!", Options::ENABLE_TABLES);
/// let news = events_to_string(parser);
///
/// // In the app
/// let _node = events_to_vertigo(events_from_str(&news), CMarkStyle::default(), &SafeHtml);
/// ```
///
/// Nothing is filtered here. Raw HTML and link destinations go through the
/// [policy](crate::HtmlPolicy) when the events are rendered, as those of the parser do.
///
/// Each event is a line of its own, so the texts of two documents one after another are the text
/// of both. Render those of different authors apart, though: raw HTML left open in one may go on
/// into the next, and an unclosed `<script>` hides the text of all that follow.
///
/// The format won't change before version 0.2 of this crate, so the text may be stored, or read
/// by another 0.1.x version than the one that wrote it.
pub fn events_to_string<'a>(events: impl IntoIterator<Item = Event<'a>>) -> String {
    let mut lines = Lines(String::new());
    for event in events {
        match event {
            Event::Start(tag) => write_fields(lines.name(tag_name(tag.to_end())), &tag),
            Event::End(tag) => lines.name("/").name(tag_name(tag)),
            Event::Text(text) => lines.name("text").field(&text),
            Event::Code(text) => lines.name("code").field(&text),
            Event::InlineMath(text) => lines.name("math").field(&text),
            Event::DisplayMath(text) => lines.name("display").field(&text),
            Event::Html(html) => lines.name("raw").field(&html),
            Event::InlineHtml(html) => lines.name("inline").field(&html),
            Event::FootnoteReference(name) => lines.name("ref").field(&name),
            Event::SoftBreak => lines.name("soft"),
            Event::HardBreak => lines.name("br"),
            Event::Rule => lines.name("hr"),
            Event::TaskListMarker(true) => lines.name("checked"),
            Event::TaskListMarker(false) => lines.name("unchecked"),
        };
        lines.0.push('\n');
    }
    lines.0
}

/// Reads the [events](Event) back from the text of [`events_to_string`], for
/// [`events_to_vertigo`](crate::events_to_vertigo).
///
/// A line that isn't an event is skipped.
///
/// ```
/// use vertigo_cmark::{events_from_str, events_to_string, pulldown_cmark::Parser};
///
/// let text = "Some `code` and a [link](/)";
/// let written = events_to_string(Parser::new(text));
/// assert!(events_from_str(&written).eq(Parser::new(text)));
/// ```
pub fn events_from_str(text: &str) -> impl Iterator<Item = Event<'_>> {
    text.lines().filter_map(read_event)
}

/// The lines written so far, the last one maybe not finished.
struct Lines(String);

impl Lines {
    fn name(&mut self, name: &str) -> &mut Self {
        self.0.push_str(name);
        self
    }

    fn field(&mut self, field: &str) -> &mut Self {
        self.0.push('\t');
        for char in field.chars() {
            match char {
                '\\' => self.0.push_str("\\\\"),
                '\n' => self.0.push_str("\\n"),
                '\r' => self.0.push_str("\\r"),
                '\t' => self.0.push_str("\\t"),
                char => self.0.push(char),
            }
        }
        self
    }
}

/// A field as [`Lines::field`] got it.
fn unescape(field: &str) -> CowStr<'_> {
    if !field.contains('\\') {
        return field.into();
    }
    let mut text = String::with_capacity(field.len());
    let mut chars = field.chars();
    while let Some(char) = chars.next() {
        text.push(match char {
            '\\' => match chars.next() {
                Some('n') => '\n',
                Some('r') => '\r',
                Some('t') => '\t',
                Some(char) => char,
                None => '\\',
            },
            char => char,
        });
    }
    text.into()
}

fn read_event(line: &str) -> Option<Event<'_>> {
    let mut fields = line.split('\t');
    let name = fields.next()?;
    if let Some(name) = name.strip_prefix('/') {
        return read_tag(name, fields).map(|tag| Event::End(tag.to_end()));
    }
    let mut text = || unescape(fields.next().unwrap_or_default());
    Some(match name {
        "text" => Event::Text(text()),
        "code" => Event::Code(text()),
        "math" => Event::InlineMath(text()),
        "display" => Event::DisplayMath(text()),
        "raw" => Event::Html(text()),
        "inline" => Event::InlineHtml(text()),
        "ref" => Event::FootnoteReference(text()),
        "soft" => Event::SoftBreak,
        "br" => Event::HardBreak,
        "hr" => Event::Rule,
        "checked" => Event::TaskListMarker(true),
        "unchecked" => Event::TaskListMarker(false),
        name => return read_tag(name, fields).map(Event::Start),
    })
}

/// The name of a tag, the same at its start and at its end.
fn tag_name(tag: TagEnd) -> &'static str {
    match tag {
        TagEnd::Paragraph => "p",
        TagEnd::Heading(HeadingLevel::H1) => "h1",
        TagEnd::Heading(HeadingLevel::H2) => "h2",
        TagEnd::Heading(HeadingLevel::H3) => "h3",
        TagEnd::Heading(HeadingLevel::H4) => "h4",
        TagEnd::Heading(HeadingLevel::H5) => "h5",
        TagEnd::Heading(HeadingLevel::H6) => "h6",
        TagEnd::BlockQuote(None) => "blockquote",
        TagEnd::BlockQuote(Some(BlockQuoteKind::Note)) => "note",
        TagEnd::BlockQuote(Some(BlockQuoteKind::Tip)) => "tip",
        TagEnd::BlockQuote(Some(BlockQuoteKind::Important)) => "important",
        TagEnd::BlockQuote(Some(BlockQuoteKind::Warning)) => "warning",
        TagEnd::BlockQuote(Some(BlockQuoteKind::Caution)) => "caution",
        TagEnd::CodeBlock => "pre",
        TagEnd::HtmlBlock => "html",
        TagEnd::List(false) => "ul",
        TagEnd::List(true) => "ol",
        TagEnd::Item => "li",
        TagEnd::FootnoteDefinition => "footnote",
        TagEnd::DefinitionList => "dl",
        TagEnd::DefinitionListTitle => "dt",
        TagEnd::DefinitionListDefinition => "dd",
        TagEnd::Table => "table",
        TagEnd::TableHead => "thead",
        TagEnd::TableRow => "tr",
        TagEnd::TableCell => "td",
        TagEnd::Emphasis => "em",
        TagEnd::Strong => "strong",
        TagEnd::Strikethrough => "del",
        TagEnd::Superscript => "sup",
        TagEnd::Subscript => "sub",
        TagEnd::Link => "a",
        TagEnd::Image => "img",
        TagEnd::MetadataBlock(MetadataBlockKind::YamlStyle) => "yaml",
        TagEnd::MetadataBlock(MetadataBlockKind::PlusesStyle) => "toml",
    }
}

/// What the start of a tag says besides its name.
fn write_fields<'a>(lines: &'a mut Lines, tag: &Tag<'_>) -> &'a mut Lines {
    match tag {
        Tag::Heading {
            level: _,
            id,
            classes,
            attrs,
        } => {
            if let Some(id) = id {
                lines.field(&["#", id].concat());
            }
            for class in classes {
                lines.field(&[".", class].concat());
            }
            for (name, value) in attrs {
                lines.field(&["@", name].concat());
                if let Some(value) = value {
                    lines.field(&["=", value].concat());
                }
            }
            lines
        }
        Tag::CodeBlock(CodeBlockKind::Fenced(info)) => lines.field(info),
        Tag::List(Some(first)) => lines.field(&first.to_string()),
        Tag::FootnoteDefinition(name) => lines.field(name),
        Tag::Table(alignments) => {
            let signs = alignments.iter().map(|alignment| match alignment {
                Alignment::None => '-',
                Alignment::Left => 'l',
                Alignment::Center => 'c',
                Alignment::Right => 'r',
            });
            lines.field(&signs.collect::<String>())
        }
        Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }
        | Tag::Image {
            link_type,
            dest_url,
            title,
            id,
        } => {
            let sign = match link_type {
                LinkType::Inline => "i",
                LinkType::Reference => "r",
                LinkType::ReferenceUnknown => "R",
                LinkType::Collapsed => "c",
                LinkType::CollapsedUnknown => "C",
                LinkType::Shortcut => "s",
                LinkType::ShortcutUnknown => "S",
                LinkType::Autolink => "a",
                LinkType::Email => "e",
                LinkType::WikiLink { has_pothole: false } => "w",
                LinkType::WikiLink { has_pothole: true } => "W",
            };
            lines.field(sign).field(dest_url).field(title).field(id)
        }
        // Listed one by one, so that a tag new in pulldown-cmark doesn't compile without its fields
        Tag::Paragraph
        | Tag::BlockQuote(_)
        | Tag::CodeBlock(CodeBlockKind::Indented)
        | Tag::HtmlBlock
        | Tag::List(None)
        | Tag::Item
        | Tag::DefinitionList
        | Tag::DefinitionListTitle
        | Tag::DefinitionListDefinition
        | Tag::TableHead
        | Tag::TableRow
        | Tag::TableCell
        | Tag::Emphasis
        | Tag::Strong
        | Tag::Strikethrough
        | Tag::Superscript
        | Tag::Subscript
        | Tag::MetadataBlock(_) => lines,
    }
}

/// The tag with this name and these fields. The end of a tag is read the same way: it has no
/// fields, and what they are for isn't in a [`TagEnd`].
fn read_tag<'a>(name: &str, mut fields: impl Iterator<Item = &'a str>) -> Option<Tag<'a>> {
    let mut field = || unescape(fields.next().unwrap_or_default());
    Some(match name {
        "p" => Tag::Paragraph,
        "h1" => read_heading(HeadingLevel::H1, fields),
        "h2" => read_heading(HeadingLevel::H2, fields),
        "h3" => read_heading(HeadingLevel::H3, fields),
        "h4" => read_heading(HeadingLevel::H4, fields),
        "h5" => read_heading(HeadingLevel::H5, fields),
        "h6" => read_heading(HeadingLevel::H6, fields),
        "blockquote" => Tag::BlockQuote(None),
        "note" => Tag::BlockQuote(Some(BlockQuoteKind::Note)),
        "tip" => Tag::BlockQuote(Some(BlockQuoteKind::Tip)),
        "important" => Tag::BlockQuote(Some(BlockQuoteKind::Important)),
        "warning" => Tag::BlockQuote(Some(BlockQuoteKind::Warning)),
        "caution" => Tag::BlockQuote(Some(BlockQuoteKind::Caution)),
        "pre" => Tag::CodeBlock(match fields.next() {
            Some(info) => CodeBlockKind::Fenced(unescape(info)),
            None => CodeBlockKind::Indented,
        }),
        "html" => Tag::HtmlBlock,
        "ul" => Tag::List(None),
        "ol" => Tag::List(Some(field().parse().unwrap_or(1))),
        "li" => Tag::Item,
        "footnote" => Tag::FootnoteDefinition(field()),
        "dl" => Tag::DefinitionList,
        "dt" => Tag::DefinitionListTitle,
        "dd" => Tag::DefinitionListDefinition,
        "table" => Tag::Table(
            field()
                .chars()
                .map(|sign| match sign {
                    'l' => Alignment::Left,
                    'c' => Alignment::Center,
                    'r' => Alignment::Right,
                    _ => Alignment::None,
                })
                .collect(),
        ),
        "thead" => Tag::TableHead,
        "tr" => Tag::TableRow,
        "td" => Tag::TableCell,
        "em" => Tag::Emphasis,
        "strong" => Tag::Strong,
        "del" => Tag::Strikethrough,
        "sup" => Tag::Superscript,
        "sub" => Tag::Subscript,
        "a" => Tag::Link {
            link_type: link_type(&field()),
            dest_url: field(),
            title: field(),
            id: field(),
        },
        "img" => Tag::Image {
            link_type: link_type(&field()),
            dest_url: field(),
            title: field(),
            id: field(),
        },
        "yaml" => Tag::MetadataBlock(MetadataBlockKind::YamlStyle),
        "toml" => Tag::MetadataBlock(MetadataBlockKind::PlusesStyle),
        _ => return None,
    })
}

fn link_type(sign: &str) -> LinkType {
    match sign {
        "r" => LinkType::Reference,
        "R" => LinkType::ReferenceUnknown,
        "c" => LinkType::Collapsed,
        "C" => LinkType::CollapsedUnknown,
        "s" => LinkType::Shortcut,
        "S" => LinkType::ShortcutUnknown,
        "a" => LinkType::Autolink,
        "e" => LinkType::Email,
        "w" => LinkType::WikiLink { has_pothole: false },
        "W" => LinkType::WikiLink { has_pothole: true },
        _ => LinkType::Inline,
    }
}

fn read_heading<'a>(level: HeadingLevel, fields: impl Iterator<Item = &'a str>) -> Tag<'a> {
    let mut id = None;
    let mut classes = vec![];
    let mut attrs = vec![];
    for field in fields {
        if let Some(field) = field.strip_prefix('#') {
            id = Some(unescape(field));
        } else if let Some(field) = field.strip_prefix('.') {
            classes.push(unescape(field));
        } else if let Some(field) = field.strip_prefix('@') {
            attrs.push((unescape(field), None));
        } else if let Some(field) = field.strip_prefix('=')
            && let Some((_, value)) = attrs.last_mut()
        {
            *value = Some(unescape(field));
        }
    }
    Tag::Heading {
        level,
        id,
        classes,
        attrs,
    }
}
