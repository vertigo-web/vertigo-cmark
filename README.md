# vertigo-cmark

Converts CommonMark string into rendered vertigo DomElement.

[![crates.io](https://img.shields.io/crates/v/vertigo-cmark)](https://crates.io/crates/vertigo-cmark)
[![Documentation](https://docs.rs/vertigo-cmark/badge.svg)](https://docs.rs/vertigo-cmark)
![MIT or Apache 2.0 licensed](https://img.shields.io/crates/l/vertigo-cmark.svg)
[![Dependency Status](https://deps.rs/crate/vertigo-cmark/0.1.8/status.svg)](https://deps.rs/crate/vertigo-cmark/0.1.8)
[![CI](https://github.com/vertigo-web/vertigo-cmark/actions/workflows/pipeline.yaml/badge.svg)](https://github.com/vertigo-web/vertigo-cmark/actions/workflows/pipeline.yaml)
[![downloads](https://img.shields.io/crates/d/vertigo-cmark.svg)](https://crates.io/crates/vertigo-cmark)

See [Changelog](https://github.com/vertigo-web/vertigo-cmark/blob/master/CHANGES.md) for recent features.

## Example

Dependencies:

```toml
vertigo = "0.15"
vertigo-cmark = "0.1"
```

```rust
use vertigo::{DomNode, dom, main};

const CONTENT: &str = r#"
# Hello world

## Paragraph

Lorem ipsum dolor sit amet, __consectetur__ adipiscing elit, sed do
```eiusmod tempor incididunt```
ut *labore* et dolore magna aliqua.

## List

* Lorem ipsum
* dolor sit amet
* consectetur adipiscing elit

## Table

| Lorem           | Ipsum          |
| --------------- | -------------- |
| dolor sit amet  | consectetur    |
| adipiscing elit | sed do eiusmod |
"#;

#[main]
fn app() -> DomNode {
    let content = vertigo_cmark::to_vertigo(CONTENT);
    dom! {
        <html>
            <head/>
            <body>{ content }</body>
        </html>
    }
}
```

![image](example.png)

## Features

- [x] Regular, bold, italic, strike-through text
- [x] Headings
- [x] Paragraphs
- [x] Tables
- [x] Tables with merged cells and several header rows (`table_spans`)
- [x] Blockquotes
- [x] Codeblocks
- [x] Code highlighting (with `syntect` feature)
- [x] Lists (numbers, bullets)
- [x] Rules
- [x] Task list markers
- [x] Footnotes
- [x] Soft/hard breaks
- [x] Inline text, f. ex. a title, in a `<span>` without a paragraph (`to_vertigo_inline`),
  or in any other element
- [x] Links
- [x] Images
- [x] Html (with `html` feature), sanitized by default
- [x] Html read by a small tokenizer (`simple_html` feature instead of `html`), for
  hand-written HTML: about 150 KB less wasm, see below
- [x] Metadata block (front matter, `---` YAML or `+++` TOML), read apart and not rendered

## Raw HTML and the size of the wasm

The `html` feature, on by default, reads raw HTML with `html5tokenizer`, as browsers read it.
That is about 155 KB of an app's wasm (~30KB brotli), most of it the table
of HTML's 2231 named character references.

For HTML written by hand, the `simple_html` feature reads it with a small tokenizer of this
crate's instead:

```toml
vertigo-cmark = { version = "0.1", default-features = false, features = ["simple_html"] }
```

It knows tags, attributes, comments, numeric character references (`&#233;`, `&#xE9;`) and
the common named ones (`&amp;`, `&lt;`, `&nbsp;`, `&mdash;`, `&copy;`…). What it leaves out:

- another named character reference, f. ex. `&eacute;`, stays as it is written
- a numeric reference into the C1 controls, f. ex. `&#150;`, is that control and not the
  Windows-1252 character browsers make of it
- a malformed tag may come out as other tags and text than in a browser

Whichever reads, every element and attribute goes through the `HtmlPolicy`. With both
features on, `html` reads.

## Security

Markdown can carry raw HTML and links to any address, and vertigo-cmark builds
DOM from them directly — there is no HTML string to clean afterwards. So by
default everything goes through `SafeHtml`: elements and attributes from
`ammonia`'s default whitelist and links and images only with safe schemes.
Scripts, styles, event handlers, frames, forms and `javascript:` addresses
don't get into the page, so rendering text from users is safe.

For content you control, `TrustedHtml` renders everything as written. Anything
in between is an own `HtmlPolicy` — usually delegating to `SafeHtml` all but
a few elements:

```rust
use std::borrow::Cow;
use vertigo_cmark::{ElementAction, HtmlPolicy, SafeHtml, to_vertigo_with_policy};

/// Safe HTML plus YouTube players.
struct WithVideos;

impl HtmlPolicy for WithVideos {
    fn element(&self, name: &str) -> ElementAction {
        match name {
            "iframe" => ElementAction::Keep,
            name => SafeHtml.element(name),
        }
    }

    fn attribute<'v>(
        &self,
        element: &str,
        name: &str,
        value: &'v str,
    ) -> Option<Cow<'v, str>> {
        match (element, name) {
            ("iframe", "src") => value
                .starts_with("https://www.youtube.com/embed/")
                .then_some(Cow::Borrowed(value)),
            _ => SafeHtml.attribute(element, name, value),
        }
    }

    fn destination<'u>(
        &self,
        url: &'u str,
        image: bool,
    ) -> Option<Cow<'u, str>> {
        SafeHtml.destination(url, image)
    }
}

let content = to_vertigo_with_policy(CONTENT, &WithVideos);
```

`to_vertigo_with_policy` renders as `to_vertigo` does, tables included. For
other options or styling, or events adjusted first, pass the policy to
`events_to_vertigo`.

## Tables with merged cells

GFM tables have one header row and no merged cells. `table_spans` adds
MultiMarkdown's syntax: an empty cell without a space (`||`) joins the cell on
its left, a cell of `^^` joins the one above, and every row above the delimiter
row belongs to the header — or none, when the delimiter row comes first.

```text
| Row | Valid votes             || Amount per vote |
| ^^  | percent | number of votes | ^^              |
| --- | ------- | --------------- | --------------- |
| 1   | to 5%   |                 | 5.77            |
```

pulldown-cmark's events can't carry `colspan` or `rowspan`, so
`table_spans::events` gives the document's events with such tables as raw HTML
around the events of their cells. Both `events_to_vertigo` (with the `html`
feature) and `pulldown_cmark::html::push_html` render them:

```rust
use vertigo_cmark::{
    CMarkStyle, SafeHtml, events_to_vertigo, pulldown_cmark::Options, table_spans,
};

let content = events_to_vertigo(
    table_spans::events(CONTENT, Options::ENABLE_TABLES),
    CMarkStyle::default(),
    &SafeHtml,
);
```

`table_spans::Table` reads such a table (`parse`) and writes it back with the
columns lined up (`write`) — e.g. for an editor.
