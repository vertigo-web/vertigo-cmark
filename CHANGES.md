<!-- markdownlint-configure-file { "no-duplicate-heading": { "siblings_only": true } } -->

<!-- markdownlint-disable-next-line first-line-h1 -->
## Unreleased

### Added

* `events_to_string`, `events_from_str`: a document parsed ahead, in a build
  script or on a server, is rendered by an app without the markdown parser:
  150-180 KB less wasm
* `HtmlPolicy::link`: an app may change the element a markdown link becomes,
  f. ex. give it `target="_blank"`, or an `on_click` that opens a page or a panel
  without an address

## 0.1.8 - 2026-12-29

### Added

* `to_vertigo_inline`: a line of text, f. ex. a title, in a `<span>` without
  a paragraph; `1. ` or `# ` at its beginning is just text
* `events_to_vertigo_with_root`: `events_to_vertigo` into any element, not just
  a `<div>`; `inline_events` gives it the events of inline text

### Changed

* `syntect` feature: adjacent pieces of code of the same style share a `<span>`
* `syntect` feature: code blocks after the first one of a language render about
  30 times faster
* `CMarkStyle`: tables no longer get `border: 1`, which wasn't valid CSS
* An app using `events_to_vertigo` next to `to_vertigo` gets one copy of the
  renderer, not two: about 20 KB less wasm
* `html` feature requires html5tokenizer 0.5.2

### Fixed

* `syntect` feature: an indented code block made the whole document render as
  an empty `div`
* `syntect` feature: code with more than the language after the fence
  (`rust,ignore`) wasn't highlighted
* `syntect` feature: comments and strings over several lines lost their
  highlighting in blockquotes, in lists and with CRLF line endings
* `syntect` feature: bold, italic and the background of errors in the code
  didn't show up
* Raw HTML: a tag or a comment going over several lines came out as text
* `simple_html` feature: `--!>` didn't end a comment
* `table_spans::events`: references to links and images (`[text][label]`)
  didn't work in the cells
* `table_spans`: a table in the front matter made the tables after it disappear
* The number in front of a footnote had the `sub` style, not `sup`
* `SafeHtml` dropped `<tfoot>`
* `events_to_vertigo`: an `End` event without its `Start` made the whole
  document render as an empty `div`

## 0.1.7 - 2026-11-29

### Added

* `simple_html` feature: raw HTML read by a small built-in tokenizer instead of
  `html5tokenizer`, about 155 KB less wasm; needs `default-features = false`

### Changed

* Upgrade to vertigo 0.15

## 0.1.6 - 2026-11-16

### Added

* `metadata`, `Metadata`: the front matter (`---` YAML or `+++` TOML) a document
  starts with, as written
* `to_vertigo_with_metadata`: `to_vertigo` that returns the front matter apart
  instead of rendering it
* `METADATA_OPTIONS`: the parser options that recognize both kinds of blocks

## 0.1.5 - 2026-11-06

### Added

* `table_spans`: tables with merged cells (MultiMarkdown's `||` and `^^`) and
  several header rows or none; `events` renders them, `Table` parses and writes
* `to_vertigo_with_policy`: `to_vertigo` with a given `HtmlPolicy`

### Changed

* Raw HTML tables get the table styles of `CMarkStyle`, like markdown tables
* White space between the rows and cells of a raw HTML table is no longer
  a text node

## 0.1.4 - 2026-10-21

### Security

* Raw HTML and destinations of links and images no longer get into the tree
  as written. `<script>`, event handler attributes (`onerror`), `javascript:`
  links, `<iframe srcdoc>` and the like ran scripts in the page rendering
  markdown — XSS for any text coming from users. They now go through
  `SafeHtml`: `ammonia`'s default whitelist of elements and attributes and safe
  URL schemes

### Changed

* Upgrade to vertigo 0.14
* `syntect` feature requires syntect 5.3
* **Breaking:** `to_vertigo` and its variants render raw HTML and links through
  `SafeHtml`, so elements and attributes outside its whitelist (`class`,
  `style`, `target`, `<iframe>`…) are dropped. `TrustedHtml` renders everything
  as before — for content you control

### Added

* `events_to_vertigo` renders a stream of pulldown-cmark events, so the caller
  can adjust them first (e.g. turn a link into an embed), with a given policy;
  `pulldown_cmark` is re-exported
* `HtmlPolicy` decides what of raw HTML and link destinations gets into
  the tree; `SafeHtml`, `TrustedHtml` and `is_safe_url` for own policies

### Fixed

* Raw HTML: void elements without `/>` (`<br>`, `<img src="…">`) no longer
  swallow the rest of the document, which rendered as an empty `div`
* Raw HTML: an end tag without its start tag no longer closes the markdown
  element around it, and tags left open close with their markdown element
  or the document
* Raw HTML: text after the last tag in an HTML event (a line of an HTML block)
  is kept

## 0.1.3 - 2026-09-08

### Changed

* Upgrade to vertigo 0.13, minimal compatible version is 0.10.1

## 0.1.2 - 2026-07-01

### Added

* `browser_defaults` to [CMarkStyle](CMarkStyle)

## 0.1.1 - 2026-05-01

### Fixed

* Disabling `html` now correctly removes `html` code from pulldown-cmark (>200KB wasm reduction)

### Changed

* Box iterator in `generate_tree` (0.1KB wasm reduction or more depending on cmark usage)

### Internals

* Re-enabled nightly tests

## 0.1.0 - 2025-10-03

### Added

* Regular, bod, italic, strike-through text
* Headings
* Paragraphs
* Tables
* Blockquotes
* Codeblocks
* Code highlighting (with `syntect` feature)
* Lists (numbers, bullets)
* Rules
* Task list markers
* Footnotes
* Soft/hard breaks
* Links
* Images
* Html
