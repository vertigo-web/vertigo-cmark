use std::sync::LazyLock;

use syntect::easy::HighlightLines;
use syntect::highlighting::{Color, FontStyle, Style, Theme, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;
use vertigo::DomElement;

/// Kept between code blocks, as it compiles the regexes of a language on first use, and that
/// takes far longer than highlighting a block.
static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_newlines);

static THEME: LazyLock<Theme> =
    LazyLock::new(|| ThemeSet::load_defaults().themes["base16-eighties.dark"].clone());

pub fn highlight(info: &str, s: &str) -> Vec<DomElement> {
    // More may follow the language: `rust,ignore`, `rust title="main.rs"`. The whole info goes
    // first, as there are names with spaces: `Batch File`
    let language = info.split([' ', '\t', ',']).next().unwrap_or_default();
    let syntax = SYNTAXES
        .find_syntax_by_token(info)
        .or_else(|| SYNTAXES.find_syntax_by_token(language))
        .unwrap_or_else(|| SYNTAXES.find_syntax_plain_text());
    let mut h = HighlightLines::new(syntax, &THEME);

    let mut merged: Vec<(Style, String)> = Vec::new();
    for line in LinesWithEndings::from(s) {
        // LinesWithEndings enables use of newlines mode
        let ranges: Vec<(Style, &str)> = h.highlight_line(line, &SYNTAXES).unwrap();
        append_merged(&mut merged, ranges);
    }

    merged
        .iter()
        .map(|(style, txt)| generate_span(style, txt))
        .collect()
}

fn append_merged<'a>(
    merged: &mut Vec<(Style, String)>,
    inputs: impl IntoIterator<Item = (Style, &'a str)>,
) {
    for (style, txt) in inputs {
        if let Some((last_style, last_txt)) = merged.last_mut()
            && *last_style == style
        {
            last_txt.push_str(txt);
        } else {
            merged.push((style, txt.to_owned()));
        }
    }
}

pub fn generate_span(style: &Style, txt: &str) -> DomElement {
    let color = color_to_css(&style.foreground);
    let background_color = color_to_css(&style.background);
    let mut style_value = format!("color: {color}; background_color: {background_color}");

    if !style.font_style.is_empty() {
        if style.font_style.contains(FontStyle::BOLD) {
            style_value.push_str(" font-weight: bold;");
        }
        if style.font_style.contains(FontStyle::ITALIC) {
            style_value.push_str(" font-style: italic;");
        }
        if style.font_style.contains(FontStyle::UNDERLINE) {
            style_value.push_str(" text-decoration: underline;");
        }
    }

    DomElement::new("span")
        .attr("style", style_value)
        .child_text(txt)
}

pub fn color_to_css(color: &Color) -> String {
    let Color { r, g, b, a } = color;
    format!("rgba({r}, {g}, {b}, {a})")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style(fg: (u8, u8, u8), bg: (u8, u8, u8), font_style: FontStyle) -> Style {
        Style {
            foreground: Color {
                r: fg.0,
                g: fg.1,
                b: fg.2,
                a: 255,
            },
            background: Color {
                r: bg.0,
                g: bg.1,
                b: bg.2,
                a: 255,
            },
            font_style,
        }
    }

    #[test]
    fn merges_consecutive_identical_styles_across_calls() {
        let a = style((211, 208, 200), (45, 45, 45), FontStyle::empty());
        let b = style((249, 145, 87), (45, 45, 45), FontStyle::empty());

        let mut merged = Vec::new();
        append_merged(&mut merged, [(a, " x "), (a, "="), (a, " "), (b, "2")]);
        append_merged(&mut merged, [(b, "0"), (a, ";\n")]);

        assert_eq!(
            merged,
            vec![
                (a, " x = ".to_owned()),
                (b, "20".to_owned()),
                (a, ";\n".to_owned()),
            ]
        );
    }

    #[test]
    fn separates_different_foreground_background_or_font_style() {
        let base = style((211, 208, 200), (45, 45, 45), FontStyle::empty());
        let diff_fg = style((204, 153, 204), (45, 45, 45), FontStyle::empty());
        let diff_bg = style((211, 208, 200), (0, 0, 0), FontStyle::empty());
        let diff_font = style((211, 208, 200), (45, 45, 45), FontStyle::BOLD);

        let mut merged = Vec::new();
        append_merged(
            &mut merged,
            [
                (base, "a"),
                (diff_fg, "b"),
                (diff_bg, "c"),
                (diff_font, "d"),
                (base, "e"),
            ],
        );

        assert_eq!(
            merged,
            vec![
                (base, "a".to_owned()),
                (diff_fg, "b".to_owned()),
                (diff_bg, "c".to_owned()),
                (diff_font, "d".to_owned()),
                (base, "e".to_owned()),
            ]
        );
    }
}
