use gpui::{
    div, img, prelude::*, px, rgba, AnyElement, FontStyle, FontWeight, HighlightStyle,
    InteractiveText, ObjectFit, SharedString, SharedUri, Styled, StyledText, UnderlineStyle,
};
use std::ops::Range;

struct ParsedInline {
    plain: String,
    highlights: Vec<(Range<usize>, HighlightStyle)>,
    links: Vec<(Range<usize>, String)>,
}

/// Parses inline Markdown (`**bold**`, `*italic*`, `` `code` ``, `[label](https://...)`)
/// into plain text + GPUI highlights + clickable link ranges.
fn parse_inline_markdown(input: &str) -> ParsedInline {
    let mut out = String::with_capacity(input.len());
    let mut highlights: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
    let mut links: Vec<(Range<usize>, String)> = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        // [label](url)
        if bytes[i] == b'[' {
            if let Some(close_bracket_rel) = input[i + 1..].find("](") {
                let url_start = i + 1 + close_bracket_rel + 2;
                if let Some(close_paren_rel) = input[url_start..].find(')') {
                    let label = &input[i + 1..i + 1 + close_bracket_rel];
                    let url = input[url_start..url_start + close_paren_rel].trim();
                    if !label.is_empty()
                        && (url.starts_with("https://") || url.starts_with("http://"))
                    {
                        let start = out.len();
                        out.push_str(label);
                        let end = out.len();
                        highlights.push((
                            start..end,
                            HighlightStyle {
                                font_weight: Some(FontWeight::SEMIBOLD),
                                underline: Some(UnderlineStyle {
                                    thickness: px(1.0),
                                    color: Some(rgba(0x4e4b42cc).into()),
                                    wavy: false,
                                }),
                                ..Default::default()
                            },
                        ));
                        links.push((start..end, url.to_string()));
                        i = url_start + close_paren_rel + 1;
                        continue;
                    }
                }
            }
        }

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
                            background_color: Some(rgba(0x4e4b4226).into()),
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

    ParsedInline {
        plain: out,
        highlights,
        links,
    }
}

fn render_inline_line(input: &str, line_idx: usize) -> AnyElement {
    let parsed = parse_inline_markdown(input);
    let styled = StyledText::new(parsed.plain).with_highlights(parsed.highlights);

    if parsed.links.is_empty() {
        styled.into_any_element()
    } else {
        let ranges: Vec<Range<usize>> = parsed.links.iter().map(|(r, _)| r.clone()).collect();
        let urls: Vec<String> = parsed.links.into_iter().map(|(_, u)| u).collect();
        let id = SharedString::from(format!("md-link-{line_idx}-{}", urls[0]));
        InteractiveText::new(id, styled)
            .on_click(ranges, move |ix, _window, cx| {
                if let Some(url) = urls.get(ix) {
                    cx.open_url(url);
                }
            })
            .into_any_element()
    }
}

fn is_horizontal_rule(trimmed: &str) -> bool {
    let mut chars = trimmed.chars().filter(|c| !c.is_whitespace());
    let Some(first) = chars.next() else {
        return false;
    };
    if !matches!(first, '-' | '*' | '_') {
        return false;
    }
    let mut count = 1usize;
    for ch in chars {
        if ch != first {
            return false;
        }
        count += 1;
    }
    count >= 3
}

fn parse_standalone_image(trimmed: &str) -> Option<&str> {
    let rest = trimmed.strip_prefix("![")?;
    let (_, after_alt) = rest.split_once("](")?;
    let url = after_alt.strip_suffix(')')?.trim();
    if url.starts_with("https://") || url.starts_with("http://") {
        Some(url)
    } else {
        None
    }
}

/// Renders Markdown (headings, horizontal rules, images, clickable links, bullet/numbered lists,
/// bold, italic, inline code) as a styled GPUI element for light cards and modals.
pub fn render_markdown(text: impl Into<SharedString>) -> AnyElement {
    let raw: SharedString = text.into();
    let mut container = div().w_full().flex().flex_col().gap(px(4.0));
    let mut had_content = false;
    let mut pending_gap = false;

    for (line_idx, line) in raw.replace("\r\n", "\n").lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if had_content {
                pending_gap = true;
            }
            continue;
        }

        if pending_gap {
            container = container.child(div().h(px(4.0)));
            pending_gap = false;
        }
        had_content = true;

        if is_horizontal_rule(trimmed) {
            container = container.child(div().w_full().h(px(1.0)).my_1().bg(rgba(0x4e4b4226)));
        } else if let Some(url) = parse_standalone_image(trimmed) {
            container = container.child(
                div()
                    .w_full()
                    .my_1()
                    .flex()
                    .justify_center()
                    .child(
                        img(SharedUri::from(url.to_string()))
                            .max_w_full()
                            .max_h(px(300.0))
                            .rounded(px(8.0))
                            .object_fit(ObjectFit::Contain),
                    ),
            );
        } else if let Some(rest) = trimmed.strip_prefix("### ") {
            container = container.child(
                div()
                    .mt_1()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .child(render_inline_line(rest.trim(), line_idx)),
            );
        } else if let Some(rest) = trimmed.strip_prefix("## ") {
            container = container.child(
                div()
                    .mt_1()
                    .text_base()
                    .font_weight(FontWeight::BOLD)
                    .child(render_inline_line(rest.trim(), line_idx)),
            );
        } else if let Some(rest) = trimmed.strip_prefix("# ") {
            container = container.child(
                div()
                    .mt_1()
                    .text_lg()
                    .font_weight(FontWeight::BOLD)
                    .child(render_inline_line(rest.trim(), line_idx)),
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
                            .child(render_inline_line(rest.trim(), line_idx)),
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
                            .child(render_inline_line(rest.trim(), line_idx)),
                    ),
            );
        } else {
            container = container.child(div().w_full().child(render_inline_line(trimmed, line_idx)));
        }
    }

    container.into_any_element()
}
