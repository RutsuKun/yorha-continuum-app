use crate::theme;
use gpui::{div, prelude::*, px, svg, AnyElement, InteractiveElement, SharedString, Styled};

#[allow(clippy::too_many_arguments, dead_code)]
pub fn modal_shell(
    icon_path: Option<&'static str>,
    title: impl Into<SharedString>,
    subtitle: Option<SharedString>,
    width: f32,
    body: AnyElement,
    footer: Option<AnyElement>,
    on_close: Option<Box<dyn Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static>>,
) -> gpui::Div {
    let title_str: SharedString = title.into();
    let title_upper = title_str.to_uppercase();

    let mut title_row = div().flex().items_center().gap_2();
    if let Some(path) = icon_path {
        title_row = title_row.child(
            svg()
                .path(path)
                .size(px(18.0))
                .flex_shrink_0()
                .text_color(theme::nier_dark()),
        );
    }
    title_row = title_row.child(
        div()
            .text_base()
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(theme::nier_dark())
            .child(title_upper),
    );

    let mut header = div()
        .px_5()
        .pt_5()
        .pb_3()
        .border_b_1()
        .border_color(gpui::rgba(0x4e4b4226))
        .flex()
        .items_start()
        .justify_between()
        .gap_3()
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap_1()
                .child(title_row)
                .when_some(subtitle, |el, sub| {
                    el.child(
                        div()
                            .text_xs()
                            .text_color(gpui::rgba(0x4e4b42b3))
                            .child(sub),
                    )
                }),
        );

    if let Some(close_cb) = on_close {
        header = header.child(
            div()
                .id("modal-close-btn")
                .group("modal-close-btn")
                .w(px(32.0))
                .h(px(32.0))
                .flex_shrink_0()
                .rounded(px(8.0))
                .border_1()
                .border_color(theme::nier_modal_close_border())
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|s| s.bg(theme::nier_dark()))
                .on_click(move |ev, win, cx| close_cb(ev, win, cx))
                .child(
                    svg()
                        .path("icons/x.svg")
                        .size(px(16.0))
                        .text_color(theme::nier_dark())
                        .group_hover("modal-close-btn", |s| s.text_color(theme::nier_light())),
                ),
        );
    }

    div()
        .absolute()
        .inset_0()
        .bg(gpui::rgba(0x00000099))
        .occlude()
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| cx.stop_propagation())
        .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .w(px(width))
                .max_w(px(900.0))
                .max_h(px(500.0))
                .rounded(px(16.0))
                .overflow_hidden()
                .bg(theme::nier_light())
                .text_color(theme::nier_dark())
                .flex()
                .flex_col()
                .shadow_lg()
                .child(header)
                .child(div().flex_1().p_5().overflow_hidden().child(body))
                .when_some(footer, |el, f| {
                    el.child(
                        div()
                            .px_4()
                            .py_3()
                            .border_t_1()
                            .border_color(gpui::rgba(0x4e4b4226))
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .child(f),
                    )
                }),
        )
}
