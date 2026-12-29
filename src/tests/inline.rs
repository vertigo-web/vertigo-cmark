use vertigo::{
    Css, DomElement,
    dev::inspect::{DomDebugFragment, log_start},
    dom,
};

use crate::{
    CMarkStyle, Options, SafeHtml, events_to_vertigo_with_root, inline_events, to_vertigo_inline,
};

fn inline(text: &str) -> String {
    log_start();
    let _el = to_vertigo_inline(text);
    DomDebugFragment::from_log().to_pseudo_html()
}

#[test]
fn span_without_paragraph() {
    let el1_str = inline("Global *state* with `#[store]`, see [this](/state)");

    log_start();
    let _el2 = dom! {
        <span>
            "Global "<em>"state"</em>" with "<code>"#[store]"</code>", see "<a href="/state">"this"</a>
        </span>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn blocks_are_text() {
    for text in [
        "1. Introduction",
        "# Heading",
        "C #",
        "- item",
        "> quote",
        "```rust",
        "---",
        "===",
        "| a | b |",
        "[a]: /url",
        "back\\",
        "\u{a0}",
    ] {
        log_start();
        let _el2 = dom! { <span>{text}</span> };
        let el2_str = DomDebugFragment::from_log().to_pseudo_html();

        assert_eq!(inline(text), el2_str);
        // also with a line before it
        assert_eq!(
            inline(&format!("a\n{text}")),
            el2_str.replace(text, &format!("a {text}"))
        );
    }
}

#[test]
fn lines() {
    let el1_str = inline("\none\r\n\r\n    two  \nthree\\\nfour\n\n");

    log_start();
    let _el2 = dom! { <span>"one two"<br/>"three"<br/>"four"</span> };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
    assert_eq!(inline(" \n"), inline(""));
}

#[cfg(any(feature = "html", feature = "simple_html"))]
#[test]
fn raw_html() {
    let el1_str = inline("<div>\n<b>one</b> <script>two</script>[three](javascript:x)");

    log_start();
    let _el2 = dom! { <span><div>" "<b>"one"</b>" "<span>"three"</span></div></span> };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn any_element() {
    log_start();
    let _el1 = events_to_vertigo_with_root(
        DomElement::new("h2").attr("id", "news"),
        inline_events("1. ~~Old~~ news", Options::ENABLE_STRIKETHROUGH),
        CMarkStyle {
            container: Css::str("color: green"),
            ..Default::default()
        },
        &SafeHtml,
    );
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! { <h2 id="news" style="color: green">"1. "<del>"Old"</del>" news"</h2> };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn document_in_any_element() {
    use pulldown_cmark::Parser;

    log_start();
    let _el1 = events_to_vertigo_with_root(
        DomElement::new("article"),
        Parser::new("# One\n\ntwo"),
        CMarkStyle::default(),
        &SafeHtml,
    );
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! { <article><h1>"One"</h1><p>"two"</p></article> };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}
