use gpui::{div, prelude::*, px, Hsla, SharedString, Styled};

pub fn nier_chip(text: impl Into<SharedString>, bg: Hsla, fg: Hsla) -> gpui::Div {
    div()
        .px_2()
        .py(px(2.0))
        .rounded(px(999.0))
        .bg(bg)
        .text_color(fg)
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .child(text.into())
}
