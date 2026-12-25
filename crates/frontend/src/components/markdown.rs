use gpui::{
    div, prelude::*, px, AnyElement, FontStyle, FontWeight, HighlightStyle, SharedString, Styled,
    StyledText,
};

/// Parses inline Markdown (`**bold**`, `*italic*`, `` `code` ``) into plain text + GPUI highlights.
fn parse_inline_markdown(input: &str) -> (String, Vec<(std::ops::Range<usize>, HighlightStyle)>) {
    let mut out = String::with_capacity(input.len());
    let mut highlights: Vec<(std::ops::Range<usize>, HighlightStyle)> = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        // **bold**
        if input[i..].starts_with("**") {
            if let Some(end_rel) = input[i + 2..].find("**") {
                let start = out.len();
                out.push_str(&input[i + 2..i + 2 + end_rel]);
                let end = out.len();
                if end > start {
                    highlights.push((
                        start..end,
                        HighlightStyle {
                            font_weight: Some(FontWeight::BOLD),
                            ..Default::default()
                        },
                    ));
                }
                i += 2 + end_rel + 2;
                continue;
            }
        }

        // `inline code`
        if bytes[i] == b'`' {
            if let Some(end_rel) = input[i + 1..].find('`') {
                let start = out.len();
                out.push_str(&input[i + 1..i + 1 + end_rel]);
                let end = out.len();
                if end > start {
                    highlights.push((
                        start..end,
                        HighlightStyle {
                            background_color: Some(gpui::rgba(0x4e4b4226).into()),
                            ..Default::default()
                        },
                    ));
                }
                i += 1 + end_rel + 1;
                continue;
            }
        }

        // *italic* (single asterisk, not followed by space)
        if bytes[i] == b'*' && !input[i + 1..].starts_with(' ') {
            if let Some(end_rel) = input[i + 1..].find('*') {
                if end_rel > 0 {
                    let start = out.len();
                    out.push_str(&input[i + 1..i + 1 + end_rel]);
                    let end = out.len();
                    highlights.push((
                        start..end,
                        HighlightStyle {
                            font_style: Some(FontStyle::Italic),
                            ..Default::default()
                        },
                    ));
                    i += 1 + end_rel + 1;
                    continue;
                }
            }
        }

        // Regular UTF-8 char
        if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }

    (out, highlights)
}

fn styled_markdown_line(input: &str) -> StyledText {
    let (plain, highlights) = parse_inline_markdown(input);
    StyledText::new(plain).with_highlights(highlights)
}

/// Renders Markdown release notes (headings, bullet/numbered lists, bold, italic, inline code)
/// as a styled GPUI element for light cards such as the update splash screen.
pub fn render_markdown(text: impl Into<SharedString>) -> AnyElement {
    let raw: SharedString = text.into();
    let mut container = div().w_full().flex().flex_col().gap(px(4.0));

    for line in raw.replace("\r\n", "\n").lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("### ") {
            container = container.child(
                div()
                    .mt_1()
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .child(styled_markdown_line(rest.trim())),
            );
        } else if let Some(rest) = trimmed.strip_prefix("## ") {
            container = container.child(
                div()
                    .mt_1()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .child(styled_markdown_line(rest.trim())),
            );
        } else if let Some(rest) = trimmed.strip_prefix("# ") {
            container = container.child(
                div()
                    .mt_1()
                    .text_base()
                    .font_weight(FontWeight::BOLD)
                    .child(styled_markdown_line(rest.trim())),
            );
        } else if let Some(rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .or_else(|| trimmed.strip_prefix("+ "))
        {
            let indent = line.len().saturating_sub(line.trim_start().len());
            let pad_left = if indent >= 2 { px(12.0) } else { px(0.0) };
            container = container.child(
                div()
                    .w_full()
                    .pl(pad_left)
                    .flex()
                    .items_start()
                    .gap(px(6.0))
                    .child(div().flex_shrink_0().child("•"))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(styled_markdown_line(rest.trim())),
                    ),
            );
        } else if let Some((num, rest)) = trimmed.split_once(". ").filter(|(n, _)| {
            !n.is_empty() && n.len() <= 3 && n.chars().all(|c| c.is_ascii_digit())
        }) {
            container = container.child(
                div()
                    .w_full()
                    .flex()
                    .items_start()
                    .gap(px(6.0))
                    .child(div().flex_shrink_0().child(format!("{num}.")))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(styled_markdown_line(rest.trim())),
                    ),
            );
        } else {
            container = container.child(div().w_full().child(styled_markdown_line(trimmed)));
        }
    }

    container.into_any_element()
}
