// Based on https://github.com/pulldown-cmark/pulldown-cmark/blob/master/pulldown-cmark/src/html.rs

use pulldown_cmark::Event;
use vertigo::{DomElement, DomNode};

use crate::{policy::HtmlPolicy, styling::CMarkStyle};

#[cfg(any(feature = "html", feature = "simple_html"))]
mod html;

// Compiled for the tests of `html` too, which compare it with html5tokenizer there
#[cfg(any(feature = "simple_html", test))]
#[cfg_attr(feature = "html", allow(dead_code))]
mod simple_html;

mod end_tag;
mod raw_text;
mod run;
mod start_tag;

mod writer;
use writer::VertigoWriter;

/// Iterate over an iterator of pulldown's events, generate DomNode for each `Event`,
/// structure it into DOM tree inside the `root` and return it. Raw HTML and link destinations
/// go through the `policy`.
pub fn generate_tree<'a, I>(
    root: DomElement,
    iter: I,
    styling: CMarkStyle,
    policy: &'a dyn HtmlPolicy,
) -> DomNode
where
    I: Iterator<Item = Event<'a>> + 'a,
{
    // One type for all kinds of iterators, or each would bring its own copy of the writer into
    // the wasm
    let iter: Box<dyn Iterator<Item = Event<'a>> + 'a> = Box::new(iter);
    #[cfg(feature = "syntect")]
    let iter = pulldown_cmark::TextMergeStream::new(iter.fuse());
    #[cfg(any(feature = "html", feature = "simple_html"))]
    let iter = html::join_lines(iter);
    VertigoWriter::new(iter, styling, policy).run(root)
}
