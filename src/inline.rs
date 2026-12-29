use pulldown_cmark::{Event, Options, Parser, TagEnd};

/// The events of a text read as inline CommonMark: emphasis, code, links, images, raw HTML and
/// line breaks, but no paragraph around them and no other blocks. What would start a block,
/// like `# `, `1. ` or `---`, is just text.
///
/// For [`events_to_vertigo_with_root`](crate::events_to_vertigo_with_root); with the default
/// options, styling and policy, see [`to_vertigo_inline`](crate::to_vertigo_inline).
pub fn inline_events(text: &str, options: Options) -> Vec<Event<'static>> {
    events(&rest_of_paragraph(text), options)
        .map(Event::into_static)
        .collect()
}

/// The text as the rest of a paragraph: a line indented by a tab can't start a block when
/// a paragraph is open, whatever is in it.
pub(crate) fn rest_of_paragraph(text: &str) -> String {
    let mut source = String::from("x");
    for line in text.split(['\r', '\n']) {
        // a blank line would end the paragraph; one with a no-break space isn't blank
        if !line.trim_matches([' ', '\t', '\x0b', '\x0c']).is_empty() {
            source.push_str("\n\t");
            source.push_str(line);
        }
    }
    source
}

/// The inline events of a [`rest_of_paragraph`].
pub(crate) fn events(source: &str, options: Options) -> impl Iterator<Item = Event<'_>> {
    Parser::new_ext(source, options)
        // the start of the paragraph, "x" and the end of its line
        .skip(3)
        .filter(|event| !matches!(event, Event::End(TagEnd::Paragraph)))
}
