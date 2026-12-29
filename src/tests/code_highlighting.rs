use vertigo::{
    dev::inspect::{DomDebugFragment, log_start},
    dom,
};

use crate::to_vertigo;

#[test]
fn codeblock() {
    log_start();
    let _el1 = to_vertigo(
        r#"
Example of rust code:

```rust
let x = 2 + 2;
if x == 4 {
    println!("{}", x);
}
```
"#,
    );
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <p>"Example of rust code:"</p>
            <pre>
                <span style="color: rgba(204, 153, 204, 255); background_color: rgba(45, 45, 45, 255)">"let"</span>
                <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">" x = "</span>
                <span style="color: rgba(249, 145, 87, 255); background_color: rgba(45, 45, 45, 255)">"2"</span>
                <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">" + "</span>
                <span style="color: rgba(249, 145, 87, 255); background_color: rgba(45, 45, 45, 255)">"2"</span>
                <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">";\n"</span>
                <span style="color: rgba(204, 153, 204, 255); background_color: rgba(45, 45, 45, 255)">"if"</span>
                <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">" x == "</span>
                <span style="color: rgba(249, 145, 87, 255); background_color: rgba(45, 45, 45, 255)">"4"</span>
                <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">" {\n    println!(\""</span>
                <span style="color: rgba(249, 145, 87, 255); background_color: rgba(45, 45, 45, 255)">"{}"</span>
                <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">"\", x);\n}\n"</span>
            </pre>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn codeblock_indented() {
    log_start();
    let _el1 = to_vertigo(
        r#"
Before

    let a = 1;

After
"#,
    );
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <p>"Before"</p>
            <pre>
                <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">"let a = 1;\n"</span>
            </pre>
            <p>"After"</p>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn codeblock_no_info() {
    log_start();
    let _el1 = to_vertigo(
        r#"
Example of unknown code:
```
example
```
"#,
    );
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <p>"Example of unknown code:"</p>
            <pre>
                <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">"example\n"</span>
            </pre>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn codeblock_info_with_more_than_language() {
    let rendered = |info: &str, code: &str| {
        log_start();
        let _el = to_vertigo(&format!("```{info}\n{code}\n```"));
        DomDebugFragment::from_log().to_pseudo_html()
    };

    let rust = rendered("rust", "let x = 2;");
    assert_ne!(rust, rendered("unknown", "let x = 2;"));
    for info in [
        "rust,ignore",
        "rust, ignore",
        "rust title=\"main.rs\"",
        "Rust\tignore",
    ] {
        assert_eq!(rendered(info, "let x = 2;"), rust, "{info}");
    }

    // a name with a space
    assert_ne!(
        rendered("Batch File", "rem comment"),
        rendered("Batch", "rem comment")
    );
}

#[test]
fn codeblock_multiline_plain_merges_across_lines() {
    log_start();
    let _el1 = to_vertigo(
        r#"
```
line one
line two
line three
```
"#,
    );
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <pre>
                <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">"line one\nline two\nline three\n"</span>
            </pre>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn codeblock_in_blockquote_merges_across_text_events() {
    log_start();
    let _el1 = to_vertigo(
        r#"
> ```rust
> /* multi-line
> comment */
> let a = 1;
> ```
"#,
    );
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <blockquote>
                <pre>
                    <span style="color: rgba(116, 115, 105, 255); background_color: rgba(45, 45, 45, 255)">"/* multi-line\ncomment */"</span>
                    <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">"\n"</span>
                    <span style="color: rgba(204, 153, 204, 255); background_color: rgba(45, 45, 45, 255)">"let"</span>
                    <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">" a = "</span>
                    <span style="color: rgba(249, 145, 87, 255); background_color: rgba(45, 45, 45, 255)">"1"</span>
                    <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">";\n"</span>
                </pre>
            </blockquote>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn codeblock_empty() {
    log_start();
    let _el1 = to_vertigo(
        r#"
```rust
```
"#,
    );
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <pre></pre>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn codeblock_stream_ending_inside_codeblock() {
    use pulldown_cmark::Parser;

    use crate::{CMarkStyle, SafeHtml, events_to_vertigo};

    log_start();
    // Start(BlockQuote), Start(CodeBlock), Text("let x = 2;\n"), Text("let y = 3;\n")
    // — multiple Text chunks, stream ends before End(CodeBlock)
    let events = Parser::new("> ```rust\n> let x = 2;\n> let y = 3;\n> ```").take(4);
    let _el1 = events_to_vertigo(events, CMarkStyle::default(), &SafeHtml);
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <blockquote>
                <pre>
                    <span style="color: rgba(204, 153, 204, 255); background_color: rgba(45, 45, 45, 255)">"let"</span>
                    <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">" x = "</span>
                    <span style="color: rgba(249, 145, 87, 255); background_color: rgba(45, 45, 45, 255)">"2"</span>
                    <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">";\n"</span>
                    <span style="color: rgba(204, 153, 204, 255); background_color: rgba(45, 45, 45, 255)">"let"</span>
                    <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">" y = "</span>
                    <span style="color: rgba(249, 145, 87, 255); background_color: rgba(45, 45, 45, 255)">"3"</span>
                    <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">";\n"</span>
                </pre>
            </blockquote>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn codeblock_crlf_merges_across_lines() {
    log_start();
    let _el1 = to_vertigo("```rust\r\n/* multi-line\r\ncomment */\r\nlet a = 1;\r\n```\r\n");
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <pre>
                <span style="color: rgba(116, 115, 105, 255); background_color: rgba(45, 45, 45, 255)">"/* multi-line\ncomment */"</span>
                <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">"\n"</span>
                <span style="color: rgba(204, 153, 204, 255); background_color: rgba(45, 45, 45, 255)">"let"</span>
                <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">" a = "</span>
                <span style="color: rgba(249, 145, 87, 255); background_color: rgba(45, 45, 45, 255)">"1"</span>
                <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">";\n"</span>
            </pre>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[cfg(any(feature = "html", feature = "simple_html"))]
#[test]
fn codeblock_with_event_inserted_after_code() {
    use pulldown_cmark::{Event, Parser, TagEnd};

    use crate::{CMarkStyle, TrustedHtml, events_to_vertigo};

    log_start();
    let events = Parser::new("```rust\nlet x = 2;\n```").flat_map(|event| match event {
        Event::End(TagEnd::CodeBlock) => vec![
            Event::Html("<button>Copy</button>".into()),
            Event::End(TagEnd::CodeBlock),
        ],
        other => vec![other],
    });
    let _el1 = events_to_vertigo(events, CMarkStyle::default(), &TrustedHtml);
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <pre>
                <span style="color: rgba(204, 153, 204, 255); background_color: rgba(45, 45, 45, 255)">"let"</span>
                <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">" x = "</span>
                <span style="color: rgba(249, 145, 87, 255); background_color: rgba(45, 45, 45, 255)">"2"</span>
                <span style="color: rgba(211, 208, 200, 255); background_color: rgba(45, 45, 45, 255)">";\n"</span>
                <button>"Copy"</button>
            </pre>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}

#[test]
fn stream_cut_with_map_while_stops_at_cut() {
    use pulldown_cmark::{Event, Parser};

    use crate::{CMarkStyle, SafeHtml, events_to_vertigo};

    log_start();
    let events = Parser::new("Before\n\n---\n\nAfter").map_while(|event| match event {
        Event::Rule => None,
        other => Some(other),
    });
    let _el1 = events_to_vertigo(events, CMarkStyle::default(), &SafeHtml);
    let el1_str = DomDebugFragment::from_log().to_pseudo_html();

    log_start();
    let _el2 = dom! {
        <div>
            <p>"Before"</p>
        </div>
    };
    let el2_str = DomDebugFragment::from_log().to_pseudo_html();

    assert_eq!(el1_str, el2_str);
}
