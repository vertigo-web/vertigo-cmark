use pulldown_cmark::{
    Alignment, BlockQuoteKind, BrokenLink, CodeBlockKind, Event, HeadingLevel, LinkType,
    MetadataBlockKind, Options, Parser, Tag, TagEnd,
};
use vertigo::{
    DomNode,
    dev::inspect::{DomDebugFragment, log_start},
};

use crate::{
    CMarkStyle, SafeHtml, events_from_str, events_to_string, events_to_vertigo, to_vertigo,
};

/// Has all that pulldown-cmark reads, but for the front matter.
const EVERYTHING: &str = r##"
# Cats {#cats .big .soft key=value flag}

## Second
### Third
#### Fourth
##### Fifth
###### Sixth

*Some* **words** ~~gone~~ ~low~ ^high^ `code` $1+1$ $$2+2$$ and<br>a hard  
break.[^1]

[^1]: A footnote.

> A quote

> [!NOTE]
> note

> [!TIP]
> tip

> [!IMPORTANT]
> important

> [!WARNING]
> warning

> [!CAUTION]
> caution

- one
- [x] done
- [ ] not done

7. seven
8. eight

term
: definition

    indented	code

```rust,ignore
fn main() { println!("back\\slash"); }
```

<div class="raw">
<b>html</b>
</div>

---

| none | left | center | right |
| ---- | :--- | :----: | ----: |
| a    | b    | c      |       |

[inline](/a "title") [reference][ref] [ref][] [ref] <https://example.com/> <cat@example.com>
[[wiki]] [[wiki|named]] ![picture](/cat.webp "A cat")

[ref]: /ref 'Reference'
"##;

/// Every name a line may have, the end of a tag aside.
const NAMES: &[&str] = &[
    "p",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "blockquote",
    "note",
    "tip",
    "important",
    "warning",
    "caution",
    "pre",
    "html",
    "ul",
    "ol",
    "li",
    "footnote",
    "dl",
    "dt",
    "dd",
    "table",
    "thead",
    "tr",
    "td",
    "em",
    "strong",
    "del",
    "sup",
    "sub",
    "a",
    "img",
    "yaml",
    "toml",
    "text",
    "code",
    "math",
    "display",
    "raw",
    "inline",
    "ref",
    "soft",
    "br",
    "hr",
    "checked",
    "unchecked",
];

/// All of `events` read back the same; gives the text they went through.
fn read_back(events: Vec<Event>) -> String {
    let written = events_to_string(events.iter().cloned());
    assert_eq!(events_from_str(&written).collect::<Vec<_>>(), events);
    written
}

fn html(node: impl FnOnce() -> DomNode) -> String {
    log_start();
    let _node = node();
    DomDebugFragment::from_log().to_pseudo_html()
}

#[test]
fn every_event_reads_back_the_same() {
    let mut written = String::new();
    for front_matter in ["", "---\nname: Tom\n---\n", "+++\nname = 'Tom'\n+++\n"] {
        let text = [front_matter, EVERYTHING].concat();
        written += &read_back(Parser::new_ext(&text, Options::all()).collect());
    }
    for name in NAMES {
        assert!(
            written
                .lines()
                .any(|line| line.split('\t').next() == Some(name)),
            "no {name} in the text"
        );
    }
}

#[test]
fn the_format_stays_the_same_until_0_2() {
    // The text may be stored, or read by another version of this crate. Until 0.2 a line may be
    // added here, but none of these may change, not even together with the code that reads it
    let heading = |level| Tag::Heading {
        level,
        id: None,
        classes: vec![],
        attrs: vec![],
    };
    let link = |link_type| Tag::Link {
        link_type,
        dest_url: "/url".into(),
        title: "title".into(),
        id: "id".into(),
    };
    let tags = [
        ("p", Tag::Paragraph),
        (
            "h1\t#id\t.one\t.two\t@key\t=value\t@flag",
            Tag::Heading {
                level: HeadingLevel::H1,
                id: Some("id".into()),
                classes: vec!["one".into(), "two".into()],
                attrs: vec![("key".into(), Some("value".into())), ("flag".into(), None)],
            },
        ),
        ("h2", heading(HeadingLevel::H2)),
        ("h3", heading(HeadingLevel::H3)),
        ("h4", heading(HeadingLevel::H4)),
        ("h5", heading(HeadingLevel::H5)),
        ("h6", heading(HeadingLevel::H6)),
        ("blockquote", Tag::BlockQuote(None)),
        ("note", Tag::BlockQuote(Some(BlockQuoteKind::Note))),
        ("tip", Tag::BlockQuote(Some(BlockQuoteKind::Tip))),
        (
            "important",
            Tag::BlockQuote(Some(BlockQuoteKind::Important)),
        ),
        ("warning", Tag::BlockQuote(Some(BlockQuoteKind::Warning))),
        ("caution", Tag::BlockQuote(Some(BlockQuoteKind::Caution))),
        ("pre", Tag::CodeBlock(CodeBlockKind::Indented)),
        (
            "pre\trust",
            Tag::CodeBlock(CodeBlockKind::Fenced("rust".into())),
        ),
        ("html", Tag::HtmlBlock),
        ("ul", Tag::List(None)),
        ("ol\t42", Tag::List(Some(42))),
        ("li", Tag::Item),
        ("footnote\tname", Tag::FootnoteDefinition("name".into())),
        ("dl", Tag::DefinitionList),
        ("dt", Tag::DefinitionListTitle),
        ("dd", Tag::DefinitionListDefinition),
        (
            "table\t-lcr",
            Tag::Table(vec![
                Alignment::None,
                Alignment::Left,
                Alignment::Center,
                Alignment::Right,
            ]),
        ),
        ("thead", Tag::TableHead),
        ("tr", Tag::TableRow),
        ("td", Tag::TableCell),
        ("em", Tag::Emphasis),
        ("strong", Tag::Strong),
        ("del", Tag::Strikethrough),
        ("sup", Tag::Superscript),
        ("sub", Tag::Subscript),
        ("a\ti\t/url\ttitle\tid", link(LinkType::Inline)),
        ("a\tr\t/url\ttitle\tid", link(LinkType::Reference)),
        ("a\tR\t/url\ttitle\tid", link(LinkType::ReferenceUnknown)),
        ("a\tc\t/url\ttitle\tid", link(LinkType::Collapsed)),
        ("a\tC\t/url\ttitle\tid", link(LinkType::CollapsedUnknown)),
        ("a\ts\t/url\ttitle\tid", link(LinkType::Shortcut)),
        ("a\tS\t/url\ttitle\tid", link(LinkType::ShortcutUnknown)),
        ("a\ta\t/url\ttitle\tid", link(LinkType::Autolink)),
        ("a\te\t/url\ttitle\tid", link(LinkType::Email)),
        (
            "a\tw\t/url\ttitle\tid",
            link(LinkType::WikiLink { has_pothole: false }),
        ),
        (
            "a\tW\t/url\ttitle\tid",
            link(LinkType::WikiLink { has_pothole: true }),
        ),
        (
            "img\ti\t/cat.webp\ttitle\tid",
            Tag::Image {
                link_type: LinkType::Inline,
                dest_url: "/cat.webp".into(),
                title: "title".into(),
                id: "id".into(),
            },
        ),
        ("yaml", Tag::MetadataBlock(MetadataBlockKind::YamlStyle)),
        ("toml", Tag::MetadataBlock(MetadataBlockKind::PlusesStyle)),
    ];
    let others = [
        (
            "text\tone\\ntwo\\r\\tthree\\\\",
            Event::Text("one\ntwo\r\tthree\\".into()),
        ),
        ("code\tx", Event::Code("x".into())),
        ("math\tx", Event::InlineMath("x".into())),
        ("display\tx", Event::DisplayMath("x".into())),
        ("raw\t<hr>", Event::Html("<hr>".into())),
        ("inline\t<br>", Event::InlineHtml("<br>".into())),
        ("ref\tname", Event::FootnoteReference("name".into())),
        ("soft", Event::SoftBreak),
        ("br", Event::HardBreak),
        ("hr", Event::Rule),
        ("checked", Event::TaskListMarker(true)),
        ("unchecked", Event::TaskListMarker(false)),
    ];

    let name = |line: &'static str| line.split('\t').next().unwrap_or_default();
    let mut names = vec![];
    for (line, tag) in tags {
        let end = Event::End(tag.to_end());
        let written = read_back(vec![Event::Start(tag), end]);
        assert_eq!(written, format!("{line}\n/{}\n", name(line)));
        names.push(name(line));
    }
    for (line, event) in others {
        assert_eq!(read_back(vec![event]), format!("{line}\n"));
        names.push(name(line));
    }
    names.dedup();
    assert_eq!(names, NAMES, "a name without its line here");
}

#[test]
fn a_tag_keeps_all_it_says() {
    let heading = |id: Option<&'static str>, attrs: Vec<(&'static str, Option<&'static str>)>| {
        Event::Start(Tag::Heading {
            level: HeadingLevel::H2,
            id: id.map(Into::into),
            classes: vec![".dot".into(), "tab\there".into()],
            attrs: attrs
                .into_iter()
                .map(|(name, value)| (name.into(), value.map(Into::into)))
                .collect(),
        })
    };
    read_back(vec![
        heading(None, vec![]),
        heading(
            Some("#id"),
            vec![("a", None), ("b", Some("")), ("=", Some("="))],
        ),
        heading(Some(""), vec![("@", Some("@"))]),
        Event::Start(Tag::CodeBlock(CodeBlockKind::Indented)),
        Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced("".into()))),
        Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced("rust\tignore".into()))),
        Event::Start(Tag::List(None)),
        Event::Start(Tag::List(Some(0))),
        Event::Start(Tag::List(Some(u64::MAX))),
        Event::Start(Tag::Table(vec![])),
        Event::Start(Tag::Table(vec![
            Alignment::None,
            Alignment::Left,
            Alignment::Center,
            Alignment::Right,
        ])),
    ]);
}

#[test]
fn every_kind_of_a_link_reads_back_the_same() {
    for link_type in [
        LinkType::Inline,
        LinkType::Reference,
        LinkType::ReferenceUnknown,
        LinkType::Collapsed,
        LinkType::CollapsedUnknown,
        LinkType::Shortcut,
        LinkType::ShortcutUnknown,
        LinkType::Autolink,
        LinkType::Email,
        LinkType::WikiLink { has_pothole: false },
        LinkType::WikiLink { has_pothole: true },
    ] {
        read_back(vec![
            Event::Start(Tag::Link {
                link_type,
                dest_url: "/a?b=c&d".into(),
                title: "A \"title\"\nin two lines".into(),
                id: "id".into(),
            }),
            Event::Start(Tag::Image {
                link_type,
                dest_url: "".into(),
                title: "".into(),
                id: "".into(),
            }),
            Event::End(TagEnd::Image),
            Event::End(TagEnd::Link),
        ]);
    }
}

#[test]
fn a_link_completed_by_the_app_reads_back_the_same() {
    let mut complete = |link: BrokenLink| Some((format!("/{}", link.reference).into(), "".into()));
    let options = Options::empty();
    let parser = Parser::new_with_broken_link_callback(
        "[cat] and [a dog][dog]",
        options,
        Some(&mut complete),
    );
    read_back(parser.collect());
}

#[test]
fn a_text_with_the_signs_of_the_format_reads_back_the_same() {
    for text in [
        "",
        " ",
        "\t",
        "\n",
        "\r\n",
        "\r",
        "a\tb\nc\r\nd\re",
        "\\",
        "\\\\",
        "C:\\new\\temp\\read",
        "ends with \\",
        "/p",
        "text\tnot a field\n/p\n",
        "zażółć gęślą jaźń 猫\u{2028}\u{85}\0",
    ] {
        let written = read_back(vec![Event::Text(text.into()), Event::Code(text.into())]);
        assert_eq!(written.lines().count(), 2, "{written:?}");
    }
}

#[test]
fn events_out_of_order_read_back_the_same() {
    read_back(vec![
        Event::End(TagEnd::Link),
        Event::Start(Tag::Paragraph),
        Event::End(TagEnd::List(true)),
        Event::End(TagEnd::List(false)),
        Event::End(TagEnd::Heading(HeadingLevel::H4)),
        Event::Start(Tag::Item),
    ]);
}

#[test]
fn texts_of_two_documents_are_the_text_of_both() {
    let one = events_to_string(Parser::new("One"));
    let two = events_to_string(Parser::new("*Two*"));
    let both = [one, two].concat();
    assert!(events_from_str(&both).eq(Parser::new("One\n\n*Two*")));
}

#[test]
fn a_line_that_is_not_an_event_is_skipped() {
    let text = "text\tA\n\nwhat\n/\n/what\n/text\n\ttext\nTEXT\tB\n p\ntext\tC";
    let events = events_from_str(text).collect::<Vec<_>>();
    assert_eq!(
        events,
        [Event::Text("A".into()), Event::Text("C".into())],
        "{text:?}"
    );
    assert_eq!(events_from_str("<!DOCTYPE html>\n<html></html>").count(), 0);
    assert_eq!(events_from_str("").count(), 0);
}

#[test]
fn a_file_with_windows_line_ends_reads_the_same() {
    let written = events_to_string(Parser::new(EVERYTHING));
    let windows = written.replace('\n', "\r\n");
    assert!(events_from_str(&windows).eq(events_from_str(&written)));
}

#[test]
fn a_text_cut_anywhere_reads_and_renders() {
    let written = events_to_string(Parser::new_ext(EVERYTHING, Options::all()));
    for (end, _) in written.char_indices() {
        let events = events_from_str(&written[..end]);
        events_to_vertigo(events, CMarkStyle::default(), &SafeHtml);
    }
}

#[test]
fn renders_as_the_markdown_does() {
    // with what the policy takes away
    let text = [
        EVERYTHING,
        "[bad](javascript:alert(1)) <a onclick=\"alert(1)\">x</a>\n\n<script>alert(1)</script>\n",
    ]
    .concat();
    let written = events_to_string(Parser::new_ext(&text, Options::ENABLE_TABLES));
    let ahead =
        html(|| events_to_vertigo(events_from_str(&written), CMarkStyle::default(), &SafeHtml));
    assert_eq!(ahead, html(|| to_vertigo(&text)));
    assert!(!ahead.contains("javascript:"), "{ahead}");
}
