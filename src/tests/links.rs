use std::{borrow::Cow, cell::RefCell};

use pulldown_cmark::Parser;
use vertigo::{
    ClickEvent, Css, DomElement, DomNode,
    dev::inspect::{DomDebugFragment, log_start},
    dom,
};

use crate::{
    CMarkStyle, ElementAction, HtmlPolicy, SafeHtml, events_from_str, events_to_string,
    events_to_vertigo,
};

/// Safe HTML, where links are what `link` makes of them.
struct Links<F>(F);

impl<F: Fn(&str, DomElement) -> DomElement> HtmlPolicy for Links<F> {
    fn element(&self, name: &str) -> ElementAction {
        SafeHtml.element(name)
    }

    fn attribute<'v>(&self, element: &str, name: &str, value: &'v str) -> Option<Cow<'v, str>> {
        SafeHtml.attribute(element, name, value)
    }

    fn destination<'u>(&self, url: &'u str, image: bool) -> Option<Cow<'u, str>> {
        SafeHtml.destination(url, image)
    }

    fn link(&self, url: &str, link: DomElement) -> DomElement {
        self.0(url, link)
    }
}

fn rendered_styled(text: &str, style: CMarkStyle, policy: &dyn HtmlPolicy) -> String {
    log_start();
    let _node = events_to_vertigo(Parser::new(text), style, policy);
    DomDebugFragment::from_log().to_pseudo_html()
}

fn rendered(text: &str, policy: &dyn HtmlPolicy) -> String {
    rendered_styled(text, CMarkStyle::default(), policy)
}

fn expected(build: impl FnOnce() -> DomNode) -> String {
    log_start();
    let _node = build();
    DomDebugFragment::from_log().to_pseudo_html()
}

#[test]
fn policy_adds_attributes_to_links() {
    let new_tabs = Links(
        |url: &str, link: DomElement| match url.starts_with("https:") {
            true => link.attr("target", "_blank"),
            false => link,
        },
    );
    assert_eq!(
        rendered(
            "[cats](https://example.com/cats \"All of them\") and [dogs](/dogs)",
            &new_tabs
        ),
        expected(|| dom! {
            <div>
                <p>
                    <a href="https://example.com/cats" title="All of them" target="_blank">
                        "cats"
                    </a>
                    " and "
                    <a href="/dogs">"dogs"</a>
                </p>
            </div>
        })
    );
}

#[test]
fn policy_handles_clicks_on_links() {
    let in_app = Links(|url: &str, link: DomElement| match url.strip_prefix('#') {
        Some(_) => link.on_click(|event: ClickEvent| event.prevent_default()),
        None => link,
    });
    let html = rendered("[*cats*](#cats) and [dogs](/dogs)", &in_app);
    let (before, after) = html.split_once(" click=").expect("the click");
    assert_eq!(before, "<div><p><a href='#cats'");
    // The number of the callback
    let after = after.trim_start_matches(|sign: char| sign.is_ascii_digit());
    assert_eq!(
        after,
        "><em>cats</em></a> and <a href='/dogs'>dogs</a></p></div>"
    );
}

#[test]
fn policy_puts_another_element_for_a_link() {
    let buttons = Links(|url: &str, _: DomElement| DomElement::new("button").attr("name", url));
    let style = CMarkStyle {
        a: Css::str("color: green"),
        ..CMarkStyle::default()
    };
    assert_eq!(
        rendered_styled("See [cats](/cats).", style, &buttons),
        expected(|| dom! {
            <div>
                <p>
                    "See "
                    <button name="/cats" style="color: green">"cats"</button>
                    "."
                </p>
            </div>
        })
    );
}

#[test]
fn policy_sees_destinations_as_they_got_through() {
    let seen = RefCell::new(vec![]);
    let watching = Links(|url: &str, link: DomElement| {
        seen.borrow_mut().push(url.to_string());
        link
    });
    let html = rendered(
        "[a](/a) <me@example.com> <https://example.com/> [b](javascript:alert(1)) ![c](/c.png)",
        &watching,
    );
    // No refused destination, which has no link, and no image
    assert_eq!(
        *seen.borrow(),
        ["/a", "mailto:me@example.com", "https://example.com/"]
    );
    assert!(html.contains("<span>b</span>"), "{html}");
}

#[test]
fn policy_takes_links_of_a_document_parsed_ahead() {
    let text = "[cats](#cats)";
    let named = Links(|url: &str, link: DomElement| link.attr("data-page", url));
    let parsed = events_to_string(Parser::new(text));
    log_start();
    let _node = events_to_vertigo(events_from_str(&parsed), CMarkStyle::default(), &named);
    let ahead = DomDebugFragment::from_log().to_pseudo_html();
    assert_eq!(ahead, rendered(text, &named));
    assert!(ahead.contains("data-page='#cats'"), "{ahead}");
}
