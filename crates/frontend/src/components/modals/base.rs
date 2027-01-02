use crate::components::{self as ui, ScrollTrackExt};
use crate::hot_bridge::{UiCallback, UiSlots};
use crate::state::AppState;
use crate::theme;
use gpui::{
    div, prelude::*, px, rgba, svg, AnyElement, App, Entity, FontWeight, Hsla, MouseButton,
    SharedString, Window,
};
use hot_ui::{HotAction, HotValue};

#[derive(Clone, Debug, HotValue)]
pub struct ModalBaseProps {
    pub icon_path: Option<String>,
    pub title: String,
    pub subtitle: Option<String>,
    pub width: f32,
    pub has_close_button: bool,
    pub close_on_backdrop_click: bool,
    pub window_corners: theme::WindowCornerRadii,
}

#[derive(Clone, Debug, HotValue)]
pub struct LargeModalBaseProps {
    pub icon_path: Option<String>,
    pub title: String,
    pub has_close_button: bool,
    pub close_on_backdrop_click: bool,
    pub window_corners: theme::WindowCornerRadii,
}

#[derive(Clone, Debug, HotAction)]
pub enum ModalBaseAction {
    Close,
}

#[derive(Clone, Debug, HotAction)]
pub enum NoModalAction {
    #[allow(dead_code)]
    Noop,
}

pub fn is_hovered(hovered: &Option<String>, id: &str) -> bool {
    match hovered {
        Some(h) => h == id,
        None => false,
    }
}

pub fn set_hovered_btn(
    state_entity: &Entity<AppState>,
    id: &str,
    hovered: bool,
    cx: &mut App,
) {
    state_entity.update(cx, |s, cx| {
        if hovered {
            if s.hovered_mod_btn_id.as_deref() != Some(id) {
                s.hovered_mod_btn_id = Some(id.to_string());
                cx.notify();
            }
        } else if s.hovered_mod_btn_id.as_deref() == Some(id) {
            s.hovered_mod_btn_id = None;
            cx.notify();
        }
    });
}

#[allow(clippy::too_many_arguments)]
pub fn modal_base(
    icon_path: Option<&str>,
    title: impl Into<String>,
    subtitle: Option<&str>,
    width: f32,
    body: AnyElement,
    footer: Option<AnyElement>,
    close_on_backdrop_click: bool,
    on_close: Option<Box<dyn Fn(&mut Window, &mut App) + 'static>>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let has_close_button = on_close.is_some();
    let props = ModalBaseProps {
        icon_path: icon_path.map(str::to_string),
        title: title.into(),
        subtitle: subtitle.map(str::to_string),
        width,
        has_close_button,
        close_on_backdrop_click,
        window_corners: theme::main_window_corner_radii(window),
    };

    let mut slots = UiSlots::new().with("body", body);
    if let Some(footer_el) = footer {
        slots = slots.with("footer", footer_el);
    }

    let on_action = UiCallback::new(move |action: ModalBaseAction, window, cx| match action {
        ModalBaseAction::Close => {
            if let Some(cb) = &on_close {
                cb(window, cx);
            }
        }
    });

    render_modal_base_view(&props, &mut slots, on_action, window, cx)
}

#[allow(clippy::too_many_arguments)]
pub fn large_modal_base(
    icon_path: Option<&str>,
    title: impl Into<String>,
    header_extra: Option<AnyElement>,
    body: AnyElement,
    footer: Option<AnyElement>,
    close_on_backdrop_click: bool,
    on_close: Option<Box<dyn Fn(&mut Window, &mut App) + 'static>>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let has_close_button = on_close.is_some();
    let props = LargeModalBaseProps {
        icon_path: icon_path.map(str::to_string),
        title: title.into(),
        has_close_button,
        close_on_backdrop_click,
        window_corners: theme::main_window_corner_radii(window),
    };

    let mut slots = UiSlots::new().with("body", body);
    if let Some(extra_el) = header_extra {
        slots = slots.with("header_extra", extra_el);
    }
    if let Some(footer_el) = footer {
        slots = slots.with("footer", footer_el);
    }

    let on_action = UiCallback::new(move |action: ModalBaseAction, window, cx| match action {
        ModalBaseAction::Close => {
            if let Some(cb) = &on_close {
                cb(window, cx);
            }
        }
    });

    render_large_modal_base_view(&props, &mut slots, on_action, window, cx)
}

#[hot_ui::hot_ui]
pub fn render_modal_base_view(
    props: &ModalBaseProps,
    slots: &mut UiSlots,
    on_action: UiCallback<ModalBaseAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (window, cx);

    let body = match slots.try_take("body") {
        Some(el) => el,
        None => div().into_any_element(),
    };
    let footer = slots.try_take("footer");

    let title_upper = props.title.to_uppercase();

    let mut title_left = div().flex_1().min_w_0().flex().items_center().gap_2();
    if let Some(path) = &props.icon_path {
        title_left = title_left.child(
            svg()
                .path(SharedString::from(path.clone()))
                .size(px(18.0))
                .flex_shrink_0()
                .text_color(theme::nier_dark()),
        );
    }
    title_left = title_left.child(
        div()
            .flex_1()
            .min_w_0()
            .truncate()
            .text_base()
            .font_weight(FontWeight::BOLD)
            .text_color(theme::nier_dark())
            .child(title_upper),
    );

    let mut title_row = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(title_left);

    if props.has_close_button {
        let cb_close = on_action.clone();
        title_row = title_row.child(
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
                .on_click(move |_, window, cx| {
                    cb_close.emit(ModalBaseAction::Close, window, cx);
                })
                .child(
                    svg()
                        .path("icons/x.svg")
                        .size(px(16.0))
                        .text_color(theme::nier_dark())
                        .group_hover("modal-close-btn", |s| s.text_color(theme::nier_light())),
                ),
        );
    }

    let mut header = div()
        .w_full()
        .flex_shrink_0()
        .px_5()
        .py_4()
        .border_b_1()
        .border_color(rgba(0x4e4b4226))
        .flex()
        .flex_col()
        .gap_1()
        .child(title_row);

    if let Some(sub) = &props.subtitle {
        header = header.child(
            div()
                .w_full()
                .text_xs()
                .text_color(rgba(0x4e4b42b3))
                .child(sub.clone()),
        );
    }

    let allow_backdrop_close = props.close_on_backdrop_click && props.has_close_button;
    let backdrop_id = SharedString::from(format!("modal-backdrop-{}", props.title));
    let card_id = SharedString::from(format!("modal-card-{}", props.title));
    let card = div()
        .w(px(props.width))
        .max_w(px(900.0))
        .max_h(px(500.0))
        .rounded(px(16.0))
        .overflow_hidden()
        .bg(theme::nier_light())
        .text_color(theme::nier_dark())
        .flex()
        .flex_col()
        .shadow_lg()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(header)
        .child(
            div()
                .relative()
                .w_full()
                .min_h_0()
                .child(
                    div()
                        .id("modal-body-scroll")
                        .w_full()
                        .max_h(px(340.0))
                        .p_5()
                        .overflow_y_scroll()
                        .track_scroll_id("modal-body-scroll")
                        .child(body),
                )
                .child(ui::vertical_scrollbar_light("modal-body-scroll")),
        )
        .when_some(footer, |el, f| {
            el.child(
                div()
                    .px_4()
                    .py_3()
                    .border_t_1()
                    .border_color(rgba(0x4e4b4226))
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .child(f),
            )
        });

    let cb_backdrop = on_action.clone();
    let overlay = div()
        .absolute()
        .inset_0()
        .rounded_tl(px(props.window_corners.top_left))
        .rounded_tr(px(props.window_corners.top_right))
        .rounded_bl(px(props.window_corners.bottom_left))
        .rounded_br(px(props.window_corners.bottom_right))
        .bg(rgba(0x00000099))
        .occlude()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            if allow_backdrop_close {
                cb_backdrop.emit(ModalBaseAction::Close, window, cx);
            }
            cx.stop_propagation();
        })
        .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .flex()
        .items_center()
        .justify_center()
        .child(ui::animated_modal_card(
            card_id,
            false,
            card.into_any_element(),
        ));

    ui::animated_modal_backdrop(backdrop_id, overlay.into_any_element())
}

#[hot_ui::hot_ui]
pub fn render_large_modal_base_view(
    props: &LargeModalBaseProps,
    slots: &mut UiSlots,
    on_action: UiCallback<ModalBaseAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (window, cx);

    let header_extra = slots.try_take("header_extra");
    let body = match slots.try_take("body") {
        Some(el) => el,
        None => div().into_any_element(),
    };
    let footer = slots.try_take("footer");

    let title_upper = props.title.to_uppercase();

    let mut title_left = div().flex_1().min_w_0().flex().items_center().gap_2p5();
    if let Some(path) = &props.icon_path {
        title_left = title_left.child(
            svg()
                .path(SharedString::from(path.clone()))
                .size(px(18.0))
                .flex_shrink_0()
                .text_color(theme::nier_dark()),
        );
    }
    title_left = title_left.child(
        div()
            .min_w_0()
            .truncate()
            .text_base()
            .font_weight(FontWeight::BOLD)
            .text_color(theme::nier_dark())
            .child(title_upper),
    );
    if let Some(extra) = header_extra {
        title_left = title_left.child(extra);
    }

    let mut title_row = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(title_left);

    if props.has_close_button {
        let cb_close = on_action.clone();
        title_row = title_row.child(
            div()
                .id("large-modal-close-btn")
                .group("large-modal-close-btn")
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
                .on_click(move |_, window, cx| {
                    cb_close.emit(ModalBaseAction::Close, window, cx);
                })
                .child(
                    svg()
                        .path("icons/x.svg")
                        .size(px(16.0))
                        .text_color(theme::nier_dark())
                        .group_hover("large-modal-close-btn", |s| {
                            s.text_color(theme::nier_light())
                        }),
                ),
        );
    }

    let header = div()
        .w_full()
        .flex_shrink_0()
        .px_5()
        .py_4()
        .border_b_1()
        .border_color(rgba(0x4e4b4226))
        .flex()
        .flex_col()
        .gap_1()
        .child(title_row);

    let allow_backdrop_close = props.close_on_backdrop_click && props.has_close_button;
    let backdrop_id = SharedString::from(format!("large-modal-backdrop-{}", props.title));
    let card_id = SharedString::from(format!("large-modal-card-{}", props.title));
    let card = div()
        .w_full()
        .h_full()
        .max_w(px(1080.0))
        .max_h(px(760.0))
        .rounded(px(16.0))
        .overflow_hidden()
        .bg(theme::nier_light())
        .text_color(theme::nier_dark())
        .flex()
        .flex_col()
        .shadow_lg()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(header)
        .child(
            div()
                .relative()
                .flex_1()
                .w_full()
                .min_h_0()
                .child(
                    div()
                        .id("changelog-modal-body-scroll")
                        .size_full()
                        .p_5()
                        .pr(px(22.0))
                        .overflow_y_scroll()
                        .track_scroll_id("changelog-modal-body-scroll")
                        .child(body),
                )
                .child(ui::vertical_scrollbar_light("changelog-modal-body-scroll")),
        )
        .when_some(footer, |el, f| {
            el.child(
                div()
                    .flex_shrink_0()
                    .px_4()
                    .py_3()
                    .border_t_1()
                    .border_color(rgba(0x4e4b4226))
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .child(f),
            )
        });

    let cb_backdrop = on_action.clone();
    let overlay = div()
        .absolute()
        .inset_0()
        .rounded_tl(px(props.window_corners.top_left))
        .rounded_tr(px(props.window_corners.top_right))
        .rounded_bl(px(props.window_corners.bottom_left))
        .rounded_br(px(props.window_corners.bottom_right))
        .pt(px(44.0))
        .px_6()
        .pb_6()
        .bg(rgba(0x00000099))
        .occlude()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            if allow_backdrop_close {
                cb_backdrop.emit(ModalBaseAction::Close, window, cx);
            }
            cx.stop_propagation();
        })
        .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .flex()
        .items_center()
        .justify_center()
        .child(ui::animated_modal_card(
            card_id,
            true,
            card.into_any_element(),
        ));

    ui::animated_modal_backdrop(backdrop_id, overlay.into_any_element())
}

#[allow(clippy::too_many_arguments)]
pub fn modal_button(
    id: &str,
    icon_path: Option<&str>,
    label: &str,
    dark: bool,
    disabled: bool,
    hovered: bool,
    state_entity: Entity<AppState>,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    modal_button_sized(
        id,
        icon_path,
        label,
        dark,
        disabled,
        hovered,
        34.0,
        16.0,
        false,
        state_entity,
        on_click,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn modal_button_sized(
    id: &str,
    icon_path: Option<&str>,
    label: &str,
    dark: bool,
    disabled: bool,
    hovered: bool,
    height_px: f32,
    pad_x_px: f32,
    compact_text: bool,
    state_entity: Entity<AppState>,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let active_hover = hovered && !disabled;
    let (bg, fg, border): (Hsla, Hsla, Hsla) = match (dark, active_hover) {
        (true, false) => (theme::nier_dark(), theme::nier_light(), theme::nier_dark()),
        (true, true) => (
            theme::nier_dark_hover(),
            theme::nier_light(),
            theme::nier_dark(),
        ),
        (false, false) => (
            rgba(0x00000000).into(),
            theme::nier_dark(),
            rgba(0x4e4b424d).into(),
        ),
        (false, true) => (theme::nier_dark(), theme::nier_light(), theme::nier_dark()),
    };

    let id_hover = id.to_string();
    let mut btn = div()
        .id(SharedString::from(id.to_string()))
        .h(px(height_px))
        .px(px(pad_x_px))
        .rounded(px(8.0))
        .text_color(fg)
        .border_1()
        .border_color(border)
        .when(compact_text, |el| el.text_xs())
        .when(!compact_text, |el| el.text_sm())
        .font_weight(FontWeight::SEMIBOLD)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .when(disabled, |el| el.opacity(0.5))
        .when(!disabled, |el| {
            el.cursor_pointer()
                .on_hover(move |hovered, _, cx| {
                    set_hovered_btn(&state_entity, &id_hover, *hovered, cx);
                })
                .on_click(move |_, window, cx| {
                    on_click(window, cx);
                })
        });

    if let Some(path) = icon_path {
        btn = btn.child(
            svg()
                .path(SharedString::from(path.to_string()))
                .size(px(15.0))
                .flex_shrink_0()
                .text_color(fg),
        );
    }

    btn = btn.child(label.to_string());

    ui::animated_color_transition(
        SharedString::from(format!("modal-btn-bg-{id}")),
        bg,
        8.0,
        btn.into_any_element(),
    )
}
