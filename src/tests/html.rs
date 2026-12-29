use vertigo::{
    dev::inspect::{DomDebugFragment, log_start},
    dom,
};

use crate::to_vertigo;

#[test]
fn nested() {
    log_start();
    let _el1 = to_vertigo(r#"<div>Vertigo <strong>Cmark</strong> hereafter</div>"#);
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <div>"Vertigo "<strong>"Cmark"</strong>" hereafter"</div>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn nested_with_cmark_wont_work() {
    log_start();
    let _el1 = to_vertigo(r#"<p>Vertigo **Cmark** hereafter</p>"#);
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <p>"Vertigo **Cmark** hereafter"</p>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn anchor_with_cmark_works() {
    log_start();
    let _el1 = to_vertigo(
        r#"
<a href="https://github.com/vertigo-web/vertigo-cmark">Vertigo **Cmark**</a>

<a href="mailto:him@example.com">Do not email him</a>

<a href="https://github.com/vertigo-web/vertigo" title="Vertigo">Vertigo Code</a>
"#,
    );
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <p><a href="https://github.com/vertigo-web/vertigo-cmark">"Vertigo <strong>Cmark</strong>"</a></p>
            <p><a href="mailto:him@example.com">"Do not email him"</a></p>
            <p><a href="https://github.com/vertigo-web/vertigo" title="Vertigo">"Vertigo Code"</a></p>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn img() {
    log_start();
    let _el1 = to_vertigo(r#"Paragraph <img src="https://example.com/img.jpg" />"#);
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <p>"Paragraph " <img src="https://example.com/img.jpg" /></p>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn a_img() {
    log_start();
    let _el1 = to_vertigo(
        r#"Link: <a href="https://example.com/"><img src="https://example.com/img.jpg" /> <- click</a>"#,
    );
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <p>"Link: " <a href="https://example.com/"><img src="https://example.com/img.jpg" />" <- click"</a></p>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn void_elements_without_slash() {
    log_start();
    let _el1 = to_vertigo(r#"Line<br>next <img src="https://example.com/img.jpg"> after"#);
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <p>"Line"<br />"next "<img src="https://example.com/img.jpg" />" after"</p>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn end_tag_without_start_is_ignored() {
    log_start();
    let _el1 = to_vertigo("First </span>paragraph\n\nSecond </div>paragraph");
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <p>"First ""paragraph"</p>
            <p>"Second ""paragraph"</p>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn unclosed_tag_closes_with_markdown_element() {
    log_start();
    let _el1 = to_vertigo("Some <span>unclosed *text*\n\nNext paragraph");
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <p>"Some "<span>"unclosed "<em>"text"</em></span></p>
            <p>"Next paragraph"</p>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn end_tag_does_not_close_markdown_element() {
    log_start();
    let _el1 = to_vertigo("<span>crossing *emphasis</span> end*");
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <p><span>"crossing "<em>"emphasis"" end"</em></span></p>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn unclosed_block_closes_with_document() {
    log_start();
    let _el1 = to_vertigo("<div title=\"box\">\n\nInside\n");
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <div title="box">"\n"<p>"Inside"</p></div>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn table_with_a_footer() {
    log_start();
    let _el1 = to_vertigo(
        "<table>\n<tbody><tr><td>1</td></tr></tbody>\n<tfoot><tr><td>Sum</td></tr></tfoot>\n</table>",
    );
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <table>
                <tbody><tr><td>"1"</td></tr></tbody>
                <tfoot><tr><td>"Sum"</td></tr></tfoot>
            </table>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn end_event_without_start_does_not_close_html() {
    use pulldown_cmark::{Event, Parser, Tag};

    use crate::{CMarkStyle, SafeHtml, events_to_vertigo};

    log_start();
    let events = Parser::new("<div>\n\nSome [link](/x) here\n\nMore\n\n</div>")
        .filter(|event| !matches!(event, Event::Start(Tag::Link { .. })));
    let _el1 = events_to_vertigo(events, CMarkStyle::default(), &SafeHtml);
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <div>
                "\n"
                <p>"Some link"</p>
                " here"
                <p>"More"</p>
            </div>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn text_line_of_html_block() {
    log_start();
    let _el1 = to_vertigo("<div title=\"box\">\nText in block\n</div>");
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <div title="box">"\n""Text in block\n"</div>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn tag_over_lines() {
    log_start();
    let _el1 = to_vertigo("<div\n  title=\"box\"\n>\nText in block\n</div>");
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <div title="box">"\nText in block\n"</div>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn comment_over_lines() {
    log_start();
    let _el1 = to_vertigo(
        "Before\n\n<!--\n<a href=\"https://example.com/\">hidden</a>\n\nhidden too\n-->\n\nAfter",
    );
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <p>"Before"</p>
            "\n"
            <p>"After"</p>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn stream_cut_inside_html_block() {
    use pulldown_cmark::{Event, Parser};

    use crate::{CMarkStyle, SafeHtml, events_to_vertigo};

    log_start();
    // the lines before the cut are rendered, the ones after it aren't
    let events = Parser::new("<div>\nBefore\nCut\nAfter\n</div>")
        .map_while(|event| (event != Event::Html("Cut\n".into())).then_some(event));
    let _el1 = events_to_vertigo(events, CMarkStyle::default(), &SafeHtml);
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <div>"\nBefore\n"</div>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn event_inserted_inside_html_block() {
    use pulldown_cmark::{Event, Parser};

    use crate::{CMarkStyle, SafeHtml, events_to_vertigo};

    log_start();
    let events = Parser::new("<div>\nBefore\nAfter\n</div>").flat_map(|event| match event {
        Event::Html(line) if &*line == "Before\n" => vec![Event::Html(line), Event::Rule],
        event => vec![event],
    });
    let _el1 = events_to_vertigo(events, CMarkStyle::default(), &SafeHtml);
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <div>"\nBefore\n"<hr />"After\n"</div>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}
