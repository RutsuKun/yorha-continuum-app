//! Single GPUI 0.2.2 + `hot-ui` bridge for YoRHa: Continuum.
//!
//! - In default/release builds (`not(feature = "hot-ui")`), exports zero-overhead
//!   `UiCallback` / `UiSlots` and compiles zero interpreter or watcher code.
//! - In dev builds (`feature = "hot-ui"`), provides a native `gpui 0.2.2`
//!   [`hot_ui::UiBackend`] (including `div()`, `svg()`, `grid()`, `rgba()`,
//!   `FontWeight`, hover/click handlers, and keyed state), registers `theme::*`
//!   host helpers, watches `crates/frontend/src/` for live reloads, and paints
//!   a floating `hot-ui` HUD status badge in the main window.

use gpui::{AnyElement, App, Window};

/// Typed action callback passed into `#[hot_ui::hot_ui]` views.
pub type UiCallback<A> = hot_ui::HotCallback<A, Window, App>;

/// Named live child element container (images, animated skeletons, stateful inputs,
/// child views) passed into `#[hot_ui::hot_ui]` views so they survive layout reloads.
pub type UiSlots = hot_ui::HotSlots<AnyElement>;

#[cfg(feature = "hot-ui")]
mod inner {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::Arc;

    use gpui::{
        deferred, div, hsla, img, prelude::*, px, relative, rems, rgb, rgba, svg, AnyElement, App,
        CursorStyle, Deferred, DefiniteLength, Div, ElementId, Entity, FontWeight, Hsla,
        ImageSource, Img, InteractiveElement, Length, MouseButton, ObjectFit, ParentElement,
        Pixels, Resource, SharedString, SharedUri, Stateful, StatefulInteractiveElement,
        StyleRefinement, Styled, Svg, Window, WindowControlArea,
    };
    use hot_ui::{
        invoke_event_closure, BinOp, Ctx, HostTable, HotClosure, HotDiagnostic, HotVal,
        LocalStateHandle, RtVal, UiBackend,
    };

    use crate::components::{
        animated_card_entrance, animated_color_transition, animated_color_transition_lr,
        animated_dropdown, animated_fade_in, animated_hover_surface, animated_hover_surface_lr,
        animated_modal_backdrop, animated_modal_card, animated_page, animated_toast_entrance,
        cover_image_skeleton, nested_scroll_box, nier_button, nier_chip, render_markdown,
        role_badges, section_card, section_card_with_action, swipeable_toast, vertical_scrollbar,
        vertical_scrollbar_light, ButtonVariant, ScrollTrackExt,
    };
    use crate::theme;

    /// Element under construction inside the `hot-ui` interpreter.
    pub enum BuiltNode {
        Div(Div),
        StatefulDiv(Stateful<Div>),
        Svg(Svg),
        Img(Img),
        Deferred(Deferred),
        StyleRefinement(StyleRefinement),
    }

    impl BuiltNode {
        fn into_any_element(self) -> AnyElement {
            match self {
                Self::Div(d) => d.into_any_element(),
                Self::StatefulDiv(d) => d.into_any_element(),
                Self::Svg(s) => s.into_any_element(),
                Self::Img(i) => i.into_any_element(),
                Self::Deferred(d) => d.into_any_element(),
                Self::StyleRefinement(_) => div().into_any_element(),
            }
        }

        fn type_name(&self) -> &'static str {
            match self {
                Self::Div(_) => "Div",
                Self::StatefulDiv(_) => "Stateful<Div>",
                Self::Svg(_) => "Svg",
                Self::Img(_) => "Img",
                Self::Deferred(_) => "Deferred",
                Self::StyleRefinement(_) => "StyleRefinement",
            }
        }
    }

    #[derive(Clone)]
    pub struct GpuiBackend {
        host: Rc<HostTable<Self>>,
    }

    thread_local! {
        static BACKEND: RefCell<Option<GpuiBackend>> = const { RefCell::new(None) };
    }

    impl GpuiBackend {
        pub fn current() -> Self {
            BACKEND.with(|cell| {
                let mut slot = cell.borrow_mut();
                if let Some(b) = slot.as_ref() {
                    return b.clone();
                }
                let mut table = HostTable::new();
                register_theme_host(&mut table);
                let backend = GpuiBackend {
                    host: Rc::new(table),
                };
                *slot = Some(backend.clone());
                backend
            })
        }
    }

    // -------------------------------------------------------------------------
    // Value extractors
    // -------------------------------------------------------------------------

    fn expect_f32(args: &[RtVal<GpuiBackend>], idx: usize, ctx_name: &str) -> Result<f32, String> {
        let Some(v) = args.get(idx) else {
            return Err(format!("{ctx_name} expects argument #{idx}"));
        };
        match v {
            RtVal::Data(hv) => {
                if let Some(f) = hv.as_float() {
                    Ok(f as f32)
                } else if let Some(p) = hv.downcast_opaque::<Pixels>() {
                    Ok(f32::from(*p))
                } else {
                    Err(format!("{ctx_name}: expected number at arg #{idx}"))
                }
            }
            _ => Err(format!("{ctx_name}: expected number at arg #{idx}")),
        }
    }

    fn expect_u32(args: &[RtVal<GpuiBackend>], idx: usize, ctx_name: &str) -> Result<u32, String> {
        let Some(v) = args.get(idx) else {
            return Err(format!("{ctx_name} expects argument #{idx}"));
        };
        match v {
            RtVal::Data(hv) => {
                if let Some(u) = hv.as_u64() {
                    u32::try_from(u).map_err(|_| format!("{ctx_name}: integer out of u32 range"))
                } else if let Some(i) = hv.as_int() {
                    u32::try_from(i).map_err(|_| format!("{ctx_name}: negative integer for u32"))
                } else {
                    Err(format!("{ctx_name}: expected integer at arg #{idx}"))
                }
            }
            _ => Err(format!("{ctx_name}: expected integer at arg #{idx}")),
        }
    }

    fn expect_usize(
        args: &[RtVal<GpuiBackend>],
        idx: usize,
        ctx_name: &str,
    ) -> Result<usize, String> {
        let Some(v) = args.get(idx) else {
            return Err(format!("{ctx_name} expects argument #{idx}"));
        };
        match v {
            RtVal::Data(hv) => {
                if let Some(u) = hv.as_u64() {
                    Ok(u as usize)
                } else if let Some(i) = hv.as_int() {
                    usize::try_from(i).map_err(|_| format!("{ctx_name}: negative integer"))
                } else {
                    Err(format!("{ctx_name}: expected usize at arg #{idx}"))
                }
            }
            _ => Err(format!("{ctx_name}: expected usize at arg #{idx}")),
        }
    }

    fn expect_string(
        args: &[RtVal<GpuiBackend>],
        idx: usize,
        ctx_name: &str,
    ) -> Result<String, String> {
        let Some(v) = args.get(idx) else {
            return Err(format!("{ctx_name} expects argument #{idx}"));
        };
        match v {
            RtVal::Data(hv) => {
                if let Some(s) = hv.as_str() {
                    Ok(s.to_string())
                } else if let Some(ss) = hv.downcast_opaque::<SharedString>() {
                    Ok(ss.to_string())
                } else {
                    Err(format!("{ctx_name}: expected string at arg #{idx}"))
                }
            }
            _ => Err(format!("{ctx_name}: expected string at arg #{idx}")),
        }
    }

    fn expect_color(
        args: &[RtVal<GpuiBackend>],
        idx: usize,
        ctx_name: &str,
    ) -> Result<Hsla, String> {
        let Some(v) = args.get(idx) else {
            return Err(format!("{ctx_name} expects color at arg #{idx}"));
        };
        match v {
            RtVal::Data(hv) => {
                if let Some(c) = hv.downcast_opaque::<Hsla>() {
                    Ok(*c)
                } else if let Some(c) = hv.downcast_opaque::<gpui::Rgba>() {
                    Ok((*c).into())
                } else {
                    Err(format!("{ctx_name}: expected Hsla/Rgba color at arg #{idx}"))
                }
            }
            _ => Err(format!("{ctx_name}: expected color at arg #{idx}")),
        }
    }

    fn expect_definite_length(
        args: &[RtVal<GpuiBackend>],
        idx: usize,
        ctx_name: &str,
    ) -> Result<DefiniteLength, String> {
        let Some(v) = args.get(idx) else {
            return Err(format!("{ctx_name} expects length at arg #{idx}"));
        };
        match v {
            RtVal::Data(hv) => {
                if let Some(l) = hv.downcast_opaque::<DefiniteLength>() {
                    Ok(*l)
                } else if let Some(p) = hv.downcast_opaque::<Pixels>() {
                    Ok(DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(*p)))
                } else if let Some(a) = hv.downcast_opaque::<gpui::AbsoluteLength>() {
                    Ok(DefiniteLength::Absolute(*a))
                } else if let Some(f) = hv.as_float() {
                    Ok(DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(px(
                        f as f32,
                    ))))
                } else {
                    Err(format!("{ctx_name}: expected DefiniteLength at arg #{idx}"))
                }
            }
            _ => Err(format!("{ctx_name}: expected DefiniteLength at arg #{idx}")),
        }
    }

    fn expect_length(
        args: &[RtVal<GpuiBackend>],
        idx: usize,
        ctx_name: &str,
    ) -> Result<Length, String> {
        let Some(v) = args.get(idx) else {
            return Err(format!("{ctx_name} expects Length at arg #{idx}"));
        };
        match v {
            RtVal::Data(hv) => {
                if let Some(l) = hv.downcast_opaque::<Length>() {
                    Ok(*l)
                } else if let Some(dl) = hv.downcast_opaque::<DefiniteLength>() {
                    Ok(Length::Definite(*dl))
                } else if let Some(p) = hv.downcast_opaque::<Pixels>() {
                    Ok(Length::Definite(DefiniteLength::Absolute(
                        gpui::AbsoluteLength::Pixels(*p),
                    )))
                } else if let Some(a) = hv.downcast_opaque::<gpui::AbsoluteLength>() {
                    Ok(Length::Definite(DefiniteLength::Absolute(*a)))
                } else if let Some(f) = hv.as_float() {
                    Ok(Length::Definite(DefiniteLength::Absolute(
                        gpui::AbsoluteLength::Pixels(px(f as f32)),
                    )))
                } else {
                    Err(format!("{ctx_name}: expected Length at arg #{idx}"))
                }
            }
            _ => Err(format!("{ctx_name}: expected Length at arg #{idx}")),
        }
    }

    fn expect_absolute_length(
        args: &[RtVal<GpuiBackend>],
        idx: usize,
        ctx_name: &str,
    ) -> Result<gpui::AbsoluteLength, String> {
        let Some(v) = args.get(idx) else {
            return Err(format!("{ctx_name} expects AbsoluteLength at arg #{idx}"));
        };
        match v {
            RtVal::Data(hv) => {
                if let Some(a) = hv.downcast_opaque::<gpui::AbsoluteLength>() {
                    Ok(*a)
                } else if let Some(p) = hv.downcast_opaque::<Pixels>() {
                    Ok(gpui::AbsoluteLength::Pixels(*p))
                } else if let Some(f) = hv.as_float() {
                    Ok(gpui::AbsoluteLength::Pixels(px(f as f32)))
                } else {
                    Err(format!("{ctx_name}: expected AbsoluteLength at arg #{idx}"))
                }
            }
            _ => Err(format!("{ctx_name}: expected AbsoluteLength at arg #{idx}")),
        }
    }

    fn expect_element_id(
        args: &[RtVal<GpuiBackend>],
        idx: usize,
        ctx_name: &str,
    ) -> Result<ElementId, String> {
        let Some(v) = args.get(idx) else {
            return Err(format!("{ctx_name} expects ElementId at arg #{idx}"));
        };
        match v {
            RtVal::Data(hv) => {
                if let Some(id) = hv.downcast_opaque::<ElementId>() {
                    Ok(id.clone())
                } else if let Some(s) = hv.as_str() {
                    Ok(ElementId::Name(SharedString::from(s.to_string())))
                } else if let Some(ss) = hv.downcast_opaque::<SharedString>() {
                    Ok(ElementId::Name(ss.clone()))
                } else if let Some(u) = hv.as_u64() {
                    Ok(ElementId::Integer(u))
                } else if let Some(i) = hv.as_int() {
                    u64::try_from(i)
                        .map(ElementId::Integer)
                        .map_err(|_| format!("{ctx_name}: negative ElementId"))
                } else if let HotVal::Tuple(items) = hv {
                    if items.len() == 2 {
                        let name = items[0]
                            .as_str()
                            .ok_or_else(|| format!("{ctx_name}: tuple id first item must be str"))?;
                        let n = items[1]
                            .as_u64()
                            .ok_or_else(|| format!("{ctx_name}: tuple id index must be >= 0"))?;
                        Ok(ElementId::NamedInteger(
                            SharedString::from(name.to_string()),
                            n,
                        ))
                    } else {
                        Err(format!("{ctx_name}: invalid tuple ElementId"))
                    }
                } else {
                    Err(format!("{ctx_name}: expected ElementId at arg #{idx}"))
                }
            }
            _ => Err(format!("{ctx_name}: expected ElementId at arg #{idx}")),
        }
    }

    fn expect_font_weight(
        args: &[RtVal<GpuiBackend>],
        idx: usize,
        ctx_name: &str,
    ) -> Result<FontWeight, String> {
        let Some(v) = args.get(idx) else {
            return Err(format!("{ctx_name} expects FontWeight at arg #{idx}"));
        };
        match v {
            RtVal::Data(hv) => {
                if let Some(w) = hv.downcast_opaque::<FontWeight>() {
                    Ok(*w)
                } else if let HotVal::Enum { variant, .. } = hv {
                    match variant.as_ref() {
                        "THIN" => Ok(FontWeight::THIN),
                        "EXTRA_LIGHT" => Ok(FontWeight::EXTRA_LIGHT),
                        "LIGHT" => Ok(FontWeight::LIGHT),
                        "NORMAL" => Ok(FontWeight::NORMAL),
                        "MEDIUM" => Ok(FontWeight::MEDIUM),
                        "SEMIBOLD" => Ok(FontWeight::SEMIBOLD),
                        "BOLD" => Ok(FontWeight::BOLD),
                        "EXTRA_BOLD" => Ok(FontWeight::EXTRA_BOLD),
                        "BLACK" => Ok(FontWeight::BLACK),
                        other => Err(format!("{ctx_name}: unknown FontWeight::{other}")),
                    }
                } else {
                    Err(format!("{ctx_name}: expected FontWeight at arg #{idx}"))
                }
            }
            _ => Err(format!("{ctx_name}: expected FontWeight at arg #{idx}")),
        }
    }

    fn expect_mouse_button(
        args: &[RtVal<GpuiBackend>],
        idx: usize,
        ctx_name: &str,
    ) -> Result<MouseButton, String> {
        let Some(v) = args.get(idx) else {
            return Err(format!("{ctx_name} expects MouseButton at arg #{idx}"));
        };
        match v {
            RtVal::Data(hv) => {
                if let Some(b) = hv.downcast_opaque::<MouseButton>() {
                    Ok(*b)
                } else if let HotVal::Enum { variant, .. } = hv {
                    match variant.as_ref() {
                        "Left" => Ok(MouseButton::Left),
                        "Right" => Ok(MouseButton::Right),
                        "Middle" => Ok(MouseButton::Middle),
                        other => Err(format!("{ctx_name}: unknown MouseButton::{other}")),
                    }
                } else {
                    Err(format!("{ctx_name}: expected MouseButton at arg #{idx}"))
                }
            }
            _ => Err(format!("{ctx_name}: expected MouseButton at arg #{idx}")),
        }
    }

    fn expect_closure(
        args: Vec<RtVal<GpuiBackend>>,
        idx: usize,
        ctx_name: &str,
    ) -> Result<Rc<HotClosure<GpuiBackend>>, String> {
        match args.into_iter().nth(idx) {
            Some(RtVal::Closure(c)) => Ok(c),
            _ => Err(format!("{ctx_name}: expected closure at arg #{idx}")),
        }
    }

    fn eval_style_closure(
        closure: &HotClosure<GpuiBackend>,
        ctx: &mut Ctx<'_, GpuiBackend>,
    ) -> Result<StyleRefinement, String> {
        let seed = RtVal::Node(BuiltNode::StyleRefinement(StyleRefinement::default()));
        let res = ctx.call_closure(closure, vec![seed])?;
        match res {
            RtVal::Node(BuiltNode::StyleRefinement(sr)) => Ok(sr),
            _ => Err("style closure must return StyleRefinement".to_string()),
        }
    }

    // -------------------------------------------------------------------------
    // Shared Styled dispatch (works on Div, Stateful<Div>, Svg, StyleRefinement)
    // -------------------------------------------------------------------------

    fn apply_styled<T: Styled>(
        el: T,
        method: &str,
        args: Vec<RtVal<GpuiBackend>>,
        _ctx: &mut Ctx<'_, GpuiBackend>,
    ) -> Result<Result<T, (T, Vec<RtVal<GpuiBackend>>)>, String> {
        let out = match method {
            // Display & flex / grid
            "flex" => el.flex(),
            "block" => el.block(),
            "grid" => el.grid(),
            "grid_cols" => el.grid_cols(expect_u32(&args, 0, "grid_cols")? as u16),
            "col_span" => el.col_span(expect_u32(&args, 0, "col_span")? as u16),
            "flex_row" => el.flex_row(),
            "flex_col" => el.flex_col(),
            "flex_row_reverse" => el.flex_row_reverse(),
            "flex_col_reverse" => el.flex_col_reverse(),
            "flex_wrap" => el.flex_wrap(),
            "flex_nowrap" => el.flex_nowrap(),
            "flex_1" => el.flex_1(),
            "flex_auto" => el.flex_auto(),
            "flex_initial" => el.flex_initial(),
            "flex_none" => el.flex_none(),
            "flex_grow" => el.flex_grow(),
            "flex_shrink" => el.flex_shrink(),
            "flex_shrink_0" => el.flex_shrink_0(),

            // Alignment
            "items_start" => el.items_start(),
            "items_end" => el.items_end(),
            "items_center" => el.items_center(),
            "items_baseline" => el.items_baseline(),
            "justify_start" => el.justify_start(),
            "justify_end" => el.justify_end(),
            "justify_center" => el.justify_center(),
            "justify_between" => el.justify_between(),
            "justify_around" => el.justify_around(),

            // Positioning
            "relative" => el.relative(),
            "absolute" => el.absolute(),
            "inset_0" => el.inset_0(),
            "top" => el.top(expect_length(&args, 0, "top")?),
            "bottom" => el.bottom(expect_length(&args, 0, "bottom")?),
            "left" => el.left(expect_length(&args, 0, "left")?),
            "right" => el.right(expect_length(&args, 0, "right")?),
            "top_0" => el.top_0(),
            "top_4" => el.top_4(),
            "bottom_0" => el.bottom_0(),
            "bottom_4" => el.bottom_4(),
            "left_0" => el.left_0(),
            "left_4" => el.left_4(),
            "right_0" => el.right_0(),
            "right_4" => el.right_4(),
            "top_full" => el.top_full(),
            "bottom_full" => el.bottom_full(),
            "left_full" => el.left_full(),
            "right_full" => el.right_full(),

            // Overflow & visibility
            "overflow_hidden" => el.overflow_hidden(),
            "overflow_x_hidden" => el.overflow_x_hidden(),
            "overflow_y_hidden" => el.overflow_y_hidden(),
            "invisible" => el.invisible(),
            "visible" => el.visible(),

            // Sizing
            "w" => el.w(expect_length(&args, 0, "w")?),
            "h" => el.h(expect_length(&args, 0, "h")?),
            "size" => el.size(expect_length(&args, 0, "size")?),
            "min_w" => el.min_w(expect_length(&args, 0, "min_w")?),
            "max_w" => el.max_w(expect_length(&args, 0, "max_w")?),
            "min_h" => el.min_h(expect_length(&args, 0, "min_h")?),
            "max_h" => el.max_h(expect_length(&args, 0, "max_h")?),
            "w_full" => el.w_full(),
            "w_auto" => el.w_auto(),
            "w_1_2" => el.w_1_2(),
            "w_1_3" => el.w_1_3(),
            "w_2_3" => el.w_2_3(),
            "w_1_4" => el.w_1_4(),
            "w_3_4" => el.w_3_4(),
            "h_full" => el.h_full(),
            "h_auto" => el.h_auto(),
            "size_full" => el.size_full(),
            "min_w_0" => el.min_w_0(),
            "min_h_0" => el.min_h_0(),

            // Gap
            "gap" => el.gap(expect_definite_length(&args, 0, "gap")?),
            "gap_x" => el.gap_x(expect_definite_length(&args, 0, "gap_x")?),
            "gap_y" => el.gap_y(expect_definite_length(&args, 0, "gap_y")?),
            "gap_0" => el.gap_0(),
            "gap_0p5" => el.gap_0p5(),
            "gap_1" => el.gap_1(),
            "gap_1p5" => el.gap_1p5(),
            "gap_2" => el.gap_2(),
            "gap_2p5" => el.gap_2p5(),
            "gap_3" => el.gap_3(),
            "gap_4" => el.gap_4(),
            "gap_5" => el.gap_5(),
            "gap_6" => el.gap_6(),
            "gap_8" => el.gap_8(),
            "gap_12" => el.gap_12(),

            // Padding
            "p" => el.p(expect_definite_length(&args, 0, "p")?),
            "px" => el.px(expect_definite_length(&args, 0, "px")?),
            "py" => el.py(expect_definite_length(&args, 0, "py")?),
            "pt" => el.pt(expect_definite_length(&args, 0, "pt")?),
            "pb" => el.pb(expect_definite_length(&args, 0, "pb")?),
            "pl" => el.pl(expect_definite_length(&args, 0, "pl")?),
            "pr" => el.pr(expect_definite_length(&args, 0, "pr")?),
            "p_0" => el.p_0(),
            "p_1" => el.p_1(),
            "p_1p5" => el.p_1p5(),
            "p_2" => el.p_2(),
            "p_2p5" => el.p_2p5(),
            "p_3" => el.p_3(),
            "p_4" => el.p_4(),
            "p_5" => el.p_5(),
            "p_6" => el.p_6(),
            "p_8" => el.p_8(),
            "px_0" => el.px_0(),
            "px_1" => el.px_1(),
            "px_1p5" => el.px_1p5(),
            "px_2" => el.px_2(),
            "px_2p5" => el.px_2p5(),
            "px_3" => el.px_3(),
            "px_4" => el.px_4(),
            "px_5" => el.px_5(),
            "px_6" => el.px_6(),
            "py_0" => el.py_0(),
            "py_0p5" => el.py_0p5(),
            "py_1" => el.py_1(),
            "py_1p5" => el.py_1p5(),
            "py_2" => el.py_2(),
            "py_2p5" => el.py_2p5(),
            "py_3" => el.py_3(),
            "py_4" => el.py_4(),
            "py_5" => el.py_5(),
            "py_10" => el.py_10(),
            "pt_0" => el.pt_0(),
            "pt_1" => el.pt_1(),
            "pt_2" => el.pt_2(),
            "pt_3" => el.pt_3(),
            "pt_4" => el.pt_4(),
            "pt_5" => el.pt_5(),
            "pt_6" => el.pt_6(),
            "pt_8" => el.pt_8(),
            "pb_0" => el.pb_0(),
            "pb_1" => el.pb_1(),
            "pb_2" => el.pb_2(),
            "pb_3" => el.pb_3(),
            "pb_4" => el.pb_4(),
            "pb_5" => el.pb_5(),
            "pb_6" => el.pb_6(),
            "pb_8" => el.pb_8(),
            "pl_0" => el.pl_0(),
            "pl_1" => el.pl_1(),
            "pl_2" => el.pl_2(),
            "pl_3" => el.pl_3(),
            "pl_4" => el.pl_4(),
            "pl_5" => el.pl_5(),
            "pr_0" => el.pr_0(),
            "pr_1" => el.pr_1(),
            "pr_2" => el.pr_2(),
            "pr_3" => el.pr_3(),
            "pr_4" => el.pr_4(),
            "pr_5" => el.pr_5(),

            // Margin
            "m" => el.m(expect_length(&args, 0, "m")?),
            "mx" => el.mx(expect_length(&args, 0, "mx")?),
            "my" => el.my(expect_length(&args, 0, "my")?),
            "mt" => el.mt(expect_length(&args, 0, "mt")?),
            "mb" => el.mb(expect_length(&args, 0, "mb")?),
            "ml" => el.ml(expect_length(&args, 0, "ml")?),
            "mr" => el.mr(expect_length(&args, 0, "mr")?),
            "mt_0" => el.mt_0(),
            "mt_1" => el.mt_1(),
            "mt_2" => el.mt_2(),
            "mt_3" => el.mt_3(),
            "mt_4" => el.mt_4(),
            "mt_5" => el.mt_5(),
            "mt_6" => el.mt_6(),
            "mb_0" => el.mb_0(),
            "mb_1" => el.mb_1(),
            "mb_2" => el.mb_2(),
            "mb_3" => el.mb_3(),
            "mb_4" => el.mb_4(),
            "mb_5" => el.mb_5(),
            "mb_6" => el.mb_6(),
            "ml_1" => el.ml_1(),
            "ml_2" => el.ml_2(),
            "ml_3" => el.ml_3(),
            "ml_4" => el.ml_4(),
            "mr_1" => el.mr_1(),
            "mr_2" => el.mr_2(),
            "mr_3" => el.mr_3(),
            "mr_4" => el.mr_4(),
            "mx_1" => el.mx_1(),
            "mx_2" => el.mx_2(),
            "mx_3" => el.mx_3(),
            "mx_4" => el.mx_4(),
            "my_1" => el.my_1(),
            "my_2" => el.my_2(),
            "my_3" => el.my_3(),
            "my_4" => el.my_4(),
            "ml_auto" => el.ml_auto(),
            "mr_auto" => el.mr_auto(),
            "mx_auto" => el.mx_auto(),

            // Colors & opacity
            "bg" => el.bg(expect_color(&args, 0, "bg")?),
            "text_color" => el.text_color(expect_color(&args, 0, "text_color")?),
            "border_color" => el.border_color(expect_color(&args, 0, "border_color")?),
            "opacity" => el.opacity(expect_f32(&args, 0, "opacity")?),

            // Typography
            "font_family" => el.font_family(expect_string(&args, 0, "font_family")?),
            "font_weight" => el.font_weight(expect_font_weight(&args, 0, "font_weight")?),
            "text_size" => el.text_size(expect_absolute_length(&args, 0, "text_size")?),
            "line_height" => el.line_height(expect_definite_length(&args, 0, "line_height")?),
            "line_clamp" => el.line_clamp(expect_usize(&args, 0, "line_clamp")?),
            "text_xs" => el.text_xs(),
            "text_sm" => el.text_sm(),
            "text_base" => el.text_base(),
            "text_lg" => el.text_lg(),
            "text_xl" => el.text_xl(),
            "text_2xl" => el.text_2xl(),
            "text_3xl" => el.text_3xl(),
            "text_center" => el.text_center(),
            "text_left" => el.text_left(),
            "text_right" => el.text_right(),
            "italic" => el.italic(),
            "underline" => el.underline(),
            "truncate" => el.truncate(),
            "whitespace_nowrap" => el.whitespace_nowrap(),
            "text_ellipsis" => el.text_ellipsis(),

            // Borders & radii
            "border" => el.border(expect_absolute_length(&args, 0, "border")?),
            "border_0" => el.border_0(),
            "border_1" => el.border_1(),
            "border_2" => el.border_2(),
            "border_t" => el.border_t(expect_absolute_length(&args, 0, "border_t")?),
            "border_t_1" => el.border_t_1(),
            "border_b" => el.border_b(expect_absolute_length(&args, 0, "border_b")?),
            "border_b_1" => el.border_b_1(),
            "border_l" => el.border_l(expect_absolute_length(&args, 0, "border_l")?),
            "border_l_1" => el.border_l_1(),
            "border_r" => el.border_r(expect_absolute_length(&args, 0, "border_r")?),
            "border_r_1" => el.border_r_1(),
            "rounded" => el.rounded(expect_absolute_length(&args, 0, "rounded")?),
            "rounded_none" => el.rounded_none(),
            "rounded_sm" => el.rounded_sm(),
            "rounded_md" => el.rounded_md(),
            "rounded_lg" => el.rounded_lg(),
            "rounded_xl" => el.rounded_xl(),
            "rounded_full" => el.rounded_full(),
            "rounded_l" => el.rounded_l(expect_absolute_length(&args, 0, "rounded_l")?),
            "rounded_r" => el.rounded_r(expect_absolute_length(&args, 0, "rounded_r")?),
            "rounded_t" => el.rounded_t(expect_absolute_length(&args, 0, "rounded_t")?),
            "rounded_b" => el.rounded_b(expect_absolute_length(&args, 0, "rounded_b")?),
            "rounded_tl" => el.rounded_tl(expect_absolute_length(&args, 0, "rounded_tl")?),
            "rounded_tr" => el.rounded_tr(expect_absolute_length(&args, 0, "rounded_tr")?),
            "rounded_bl" => el.rounded_bl(expect_absolute_length(&args, 0, "rounded_bl")?),
            "rounded_br" => el.rounded_br(expect_absolute_length(&args, 0, "rounded_br")?),

            // Shadows & cursor
            "shadow_sm" => el.shadow_sm(),
            "shadow_md" => el.shadow_md(),
            "shadow_lg" => el.shadow_lg(),
            "shadow_xl" => el.shadow_xl(),
            "cursor_pointer" => el.cursor_pointer(),
            "cursor_default" => el.cursor_default(),
            "cursor_text" => el.cursor_text(),
            "cursor" => {
                let c = match args.first() {
                    Some(RtVal::Data(hv)) => hv
                        .downcast_opaque::<CursorStyle>()
                        .copied()
                        .unwrap_or(CursorStyle::Arrow),
                    _ => CursorStyle::Arrow,
                };
                el.cursor(c)
            }

            _ => return Ok(Err((el, args))),
        };
        Ok(Ok(out))
    }

    fn apply_parent<T: ParentElement>(
        mut el: T,
        method: &str,
        args: Vec<RtVal<GpuiBackend>>,
        ctx: &mut Ctx<'_, GpuiBackend>,
    ) -> Result<Result<T, (T, Vec<RtVal<GpuiBackend>>)>, String> {
        match method {
            "child" => {
                let child_val = args
                    .into_iter()
                    .next()
                    .ok_or_else(|| "child() expects 1 argument".to_string())?;
                let child_el = ctx.backend.into_element(child_val, ctx)?;
                el = el.child(child_el);
                Ok(Ok(el))
            }
            "children" => {
                let list_val = args
                    .into_iter()
                    .next()
                    .ok_or_else(|| "children() expects 1 argument".to_string())?;
                match list_val {
                    RtVal::List(items) => {
                        let mut elems = Vec::with_capacity(items.len());
                        for item in items {
                            elems.push(ctx.backend.into_element(item, ctx)?);
                        }
                        el = el.children(elems);
                        Ok(Ok(el))
                    }
                    RtVal::Data(HotVal::List(items)) => {
                        let mut elems = Vec::with_capacity(items.len());
                        for item in items.iter() {
                            elems.push(ctx.backend.into_element(RtVal::Data(item.clone()), ctx)?);
                        }
                        el = el.children(elems);
                        Ok(Ok(el))
                    }
                    _ => Err("children() expects a list of elements".to_string()),
                }
            }
            _ => Ok(Err((el, args))),
        }
    }

    fn apply_interactive<T: InteractiveElement>(
        el: T,
        method: &str,
        args: Vec<RtVal<GpuiBackend>>,
        ctx: &mut Ctx<'_, GpuiBackend>,
    ) -> Result<Result<T, (T, Vec<RtVal<GpuiBackend>>)>, String> {
        let out = match method {
            "occlude" => el.occlude(),
            "window_control_area" => {
                let area = match args.first() {
                    Some(RtVal::Data(hv)) => {
                        if let Some(a) = hv.downcast_opaque::<WindowControlArea>() {
                            *a
                        } else if let HotVal::Enum { variant, .. } = hv {
                            match variant.as_ref() {
                                "Drag" => WindowControlArea::Drag,
                                "Close" => WindowControlArea::Close,
                                "Min" => WindowControlArea::Min,
                                "Max" => WindowControlArea::Max,
                                other => {
                                    return Err(format!("unknown WindowControlArea::{other}"));
                                }
                            }
                        } else {
                            return Err("window_control_area expects WindowControlArea".to_string());
                        }
                    }
                    _ => return Err("window_control_area expects WindowControlArea".to_string()),
                };
                el.window_control_area(area)
            }
            "group" => {
                let name = expect_string(&args, 0, "group")?;
                el.group(SharedString::from(name))
            }
            "hover" => {
                let closure = expect_closure(args, 0, "hover")?;
                let sr = eval_style_closure(&closure, ctx)?;
                el.hover(move |mut s| {
                    s.refine(&sr);
                    s
                })
            }
            "group_hover" => {
                let group_name = expect_string(&args, 0, "group_hover")?;
                let closure = expect_closure(args, 1, "group_hover")?;
                let sr = eval_style_closure(&closure, ctx)?;
                el.group_hover(SharedString::from(group_name), move |mut s| {
                    s.refine(&sr);
                    s
                })
            }
            "on_mouse_down" => {
                let btn = expect_mouse_button(&args, 0, "on_mouse_down")?;
                let closure = expect_closure(args, 1, "on_mouse_down")?;
                let backend = ctx.backend.clone();
                el.on_mouse_down(btn, move |ev, window, cx| {
                    let ev_val = RtVal::Data(HotVal::opaque(ev.clone()));
                    if let Err(err) = invoke_event_closure(
                        &backend,
                        &closure,
                        vec![ev_val, RtVal::Window, RtVal::Cx],
                        Some(window),
                        cx,
                    ) {
                        eprintln!("[hot-ui] on_mouse_down error: {err}");
                    }
                })
            }
            "on_mouse_up" => {
                let btn = expect_mouse_button(&args, 0, "on_mouse_up")?;
                let closure = expect_closure(args, 1, "on_mouse_up")?;
                let backend = ctx.backend.clone();
                el.on_mouse_up(btn, move |ev, window, cx| {
                    let ev_val = RtVal::Data(HotVal::opaque(ev.clone()));
                    if let Err(err) = invoke_event_closure(
                        &backend,
                        &closure,
                        vec![ev_val, RtVal::Window, RtVal::Cx],
                        Some(window),
                        cx,
                    ) {
                        eprintln!("[hot-ui] on_mouse_up error: {err}");
                    }
                })
            }
            "on_scroll_wheel" => {
                let closure = expect_closure(args, 0, "on_scroll_wheel")?;
                let backend = ctx.backend.clone();
                el.on_scroll_wheel(move |ev, window, cx| {
                    let ev_val = RtVal::Data(HotVal::opaque(ev.clone()));
                    if let Err(err) = invoke_event_closure(
                        &backend,
                        &closure,
                        vec![ev_val, RtVal::Window, RtVal::Cx],
                        Some(window),
                        cx,
                    ) {
                        eprintln!("[hot-ui] on_scroll_wheel error: {err}");
                    }
                })
            }
            _ => return Ok(Err((el, args))),
        };
        Ok(Ok(out))
    }

    // -------------------------------------------------------------------------
    // UiBackend implementation for GPUI 0.2.2
    // -------------------------------------------------------------------------

    impl UiBackend for GpuiBackend {
        type Window = Window;
        type Cx = App;
        type Node = BuiltNode;
        type Element = AnyElement;
        type State = Entity<HotVal>;

        fn host(&self) -> &HostTable<Self> {
            &self.host
        }

        fn call_fn(
            &self,
            path: &[String],
            args: Vec<RtVal<Self>>,
            _ctx: &mut Ctx<'_, Self>,
        ) -> Result<Option<RtVal<Self>>, String> {
            let joined = path.join("::");
            let short = path.last().map(|s| s.as_str()).unwrap_or("");
            match (joined.as_str(), short) {
                ("div" | "gpui::div", _) => Ok(Some(RtVal::Node(BuiltNode::Div(div())))),
                ("svg" | "gpui::svg", _) => Ok(Some(RtVal::Node(BuiltNode::Svg(svg())))),
                ("img" | "gpui::img", _) => {
                    let src = match args.into_iter().next() {
                        Some(RtVal::Data(hv)) => {
                            if let Some(src) = hv.downcast_opaque::<ImageSource>() {
                                src.clone()
                            } else if let Some(uri) = hv.downcast_opaque::<SharedUri>() {
                                ImageSource::from(uri.clone())
                            } else if let Some(res) = hv.downcast_opaque::<Resource>() {
                                ImageSource::Resource(res.clone())
                            } else if let Some(s) = hv.as_str() {
                                ImageSource::from(SharedUri::from(s.to_string()))
                            } else {
                                return Err("img() expects SharedUri, ImageSource, Resource, or str".to_string());
                            }
                        }
                        _ => return Err("img() expects 1 argument".to_string()),
                    };
                    Ok(Some(RtVal::Node(BuiltNode::Img(img(src)))))
                }
                ("deferred" | "gpui::deferred", _) => {
                    let child_val = args
                        .into_iter()
                        .next()
                        .ok_or_else(|| "deferred() expects 1 argument".to_string())?;
                    let child_el = self.into_element(child_val, _ctx)?;
                    Ok(Some(RtVal::Node(BuiltNode::Deferred(deferred(child_el)))))
                }
                ("SharedUri::from" | "gpui::SharedUri::from", _) => {
                    let s = expect_string(&args, 0, "SharedUri::from")?;
                    Ok(Some(RtVal::Data(HotVal::opaque(SharedUri::from(s)))))
                }
                ("Resource::Embedded" | "gpui::Resource::Embedded", _) => {
                    let s = expect_string(&args, 0, "Resource::Embedded")?;
                    Ok(Some(RtVal::Data(HotVal::opaque(Resource::Embedded(
                        SharedString::from(s),
                    )))))
                }
                ("ImageSource::Resource" | "gpui::ImageSource::Resource", _) => {
                    let res = match args.first() {
                        Some(RtVal::Data(hv)) => hv
                            .downcast_opaque::<Resource>()
                            .cloned()
                            .ok_or_else(|| "ImageSource::Resource expects Resource".to_string())?,
                        _ => return Err("ImageSource::Resource expects Resource".to_string()),
                    };
                    Ok(Some(RtVal::Data(HotVal::opaque(ImageSource::Resource(res)))))
                }
                ("px" | "gpui::px", _) => {
                    let f = expect_f32(&args, 0, "px")?;
                    Ok(Some(RtVal::Data(HotVal::opaque(px(f)))))
                }
                ("rems" | "gpui::rems", _) => {
                    let f = expect_f32(&args, 0, "rems")?;
                    Ok(Some(RtVal::Data(HotVal::opaque(rems(f)))))
                }
                ("relative" | "gpui::relative", _) => {
                    let f = expect_f32(&args, 0, "relative")?;
                    Ok(Some(RtVal::Data(HotVal::opaque(relative(f)))))
                }
                ("rgb" | "gpui::rgb", _) => {
                    let hex = expect_u32(&args, 0, "rgb")?;
                    let color: Hsla = rgb(hex).into();
                    Ok(Some(RtVal::Data(HotVal::opaque(color))))
                }
                ("rgba" | "gpui::rgba", _) => {
                    let hex = expect_u32(&args, 0, "rgba")?;
                    let color: Hsla = rgba(hex).into();
                    Ok(Some(RtVal::Data(HotVal::opaque(color))))
                }
                ("hsla" | "gpui::hsla", _) => {
                    let h = expect_f32(&args, 0, "hsla")?;
                    let s = expect_f32(&args, 1, "hsla")?;
                    let l = expect_f32(&args, 2, "hsla")?;
                    let a = expect_f32(&args, 3, "hsla")?;
                    Ok(Some(RtVal::Data(HotVal::opaque(hsla(h, s, l, a)))))
                }
                ("SharedString::from" | "gpui::SharedString::from", _) => {
                    let s = expect_string(&args, 0, "SharedString::from")?;
                    Ok(Some(RtVal::Data(HotVal::str(s))))
                }
                ("ElementId::Name" | "gpui::ElementId::Name", _) => {
                    let s = expect_string(&args, 0, "ElementId::Name")?;
                    Ok(Some(RtVal::Data(HotVal::opaque(ElementId::Name(
                        SharedString::from(s),
                    )))))
                }
                _ => Ok(None),
            }
        }

        fn node_method(
            &self,
            node: Self::Node,
            method: &str,
            args: Vec<RtVal<Self>>,
            ctx: &mut Ctx<'_, Self>,
        ) -> Result<RtVal<Self>, String> {
            if method == "into_any_element" || method == "into_any" {
                return Ok(RtVal::Element(node.into_any_element()));
            }

            match node {
                BuiltNode::Div(d) => {
                    if method == "id" {
                        let id = expect_element_id(&args, 0, "id")?;
                        return Ok(RtVal::Node(BuiltNode::StatefulDiv(d.id(id))));
                    }
                    let (d, args) = match apply_styled(d, method, args, ctx)? {
                        Ok(d) => return Ok(RtVal::Node(BuiltNode::Div(d))),
                        Err(pair) => pair,
                    };
                    let (d, args) = match apply_parent(d, method, args, ctx)? {
                        Ok(d) => return Ok(RtVal::Node(BuiltNode::Div(d))),
                        Err(pair) => pair,
                    };
                    let (d, _args) = match apply_interactive(d, method, args, ctx)? {
                        Ok(d) => return Ok(RtVal::Node(BuiltNode::Div(d))),
                        Err(pair) => pair,
                    };
                    let _ = d;
                    Err(format!("unknown method `.{method}()` on Div"))
                }

                BuiltNode::StatefulDiv(d) => {
                    match method {
                        "on_click" => {
                            let closure = expect_closure(args, 0, "on_click")?;
                            let backend = ctx.backend.clone();
                            let d = d.on_click(move |ev, window, cx| {
                                let ev_val = RtVal::Data(HotVal::opaque(ev.clone()));
                                if let Err(err) = invoke_event_closure(
                                    &backend,
                                    &closure,
                                    vec![ev_val, RtVal::Window, RtVal::Cx],
                                    Some(window),
                                    cx,
                                ) {
                                    eprintln!("[hot-ui] on_click error: {err}");
                                }
                            });
                            return Ok(RtVal::Node(BuiltNode::StatefulDiv(d)));
                        }
                        "on_hover" => {
                            let closure = expect_closure(args, 0, "on_hover")?;
                            let backend = ctx.backend.clone();
                            let d = d.on_hover(move |hovered, window, cx| {
                                if let Err(err) = invoke_event_closure(
                                    &backend,
                                    &closure,
                                    vec![
                                        RtVal::Data(HotVal::Bool(*hovered)),
                                        RtVal::Window,
                                        RtVal::Cx,
                                    ],
                                    Some(window),
                                    cx,
                                ) {
                                    eprintln!("[hot-ui] on_hover error: {err}");
                                }
                            });
                            return Ok(RtVal::Node(BuiltNode::StatefulDiv(d)));
                        }
                        "active" => {
                            let closure = expect_closure(args, 0, "active")?;
                            let sr = eval_style_closure(&closure, ctx)?;
                            let d = d.active(move |mut s| {
                                s.refine(&sr);
                                s
                            });
                            return Ok(RtVal::Node(BuiltNode::StatefulDiv(d)));
                        }
                        "overflow_y_scroll" => {
                            return Ok(RtVal::Node(BuiltNode::StatefulDiv(d.overflow_y_scroll())));
                        }
                        "overflow_x_scroll" => {
                            return Ok(RtVal::Node(BuiltNode::StatefulDiv(d.overflow_x_scroll())));
                        }
                        "overflow_scroll" => {
                            return Ok(RtVal::Node(BuiltNode::StatefulDiv(d.overflow_scroll())));
                        }
                        "track_scroll_id" => {
                            let id = expect_string(&args, 0, "track_scroll_id")?;
                            return Ok(RtVal::Node(BuiltNode::StatefulDiv(d.track_scroll_id(id))));
                        }
                        _ => {}
                    }
                    let (d, args) = match apply_styled(d, method, args, ctx)? {
                        Ok(d) => return Ok(RtVal::Node(BuiltNode::StatefulDiv(d))),
                        Err(pair) => pair,
                    };
                    let (d, args) = match apply_parent(d, method, args, ctx)? {
                        Ok(d) => return Ok(RtVal::Node(BuiltNode::StatefulDiv(d))),
                        Err(pair) => pair,
                    };
                    let (d, _args) = match apply_interactive(d, method, args, ctx)? {
                        Ok(d) => return Ok(RtVal::Node(BuiltNode::StatefulDiv(d))),
                        Err(pair) => pair,
                    };
                    let _ = d;
                    Err(format!("unknown method `.{method}()` on Stateful<Div>"))
                }

                BuiltNode::Svg(s) => {
                    if method == "path" {
                        let p = expect_string(&args, 0, "svg.path")?;
                        return Ok(RtVal::Node(BuiltNode::Svg(s.path(SharedString::from(p)))));
                    }
                    if method == "group_hover" {
                        let group_name = expect_string(&args, 0, "group_hover")?;
                        let closure = expect_closure(args, 1, "group_hover")?;
                        let sr = eval_style_closure(&closure, ctx)?;
                        return Ok(RtVal::Node(BuiltNode::Svg(s.group_hover(
                            SharedString::from(group_name),
                            move |mut st| {
                                st.refine(&sr);
                                st
                            },
                        ))));
                    }
                    let (s, _args) = match apply_styled(s, method, args, ctx)? {
                        Ok(s) => return Ok(RtVal::Node(BuiltNode::Svg(s))),
                        Err(pair) => pair,
                    };
                    let _ = s;
                    Err(format!("unknown method `.{method}()` on Svg"))
                }

                BuiltNode::Img(i) => {
                    if method == "object_fit" {
                        let fit = match args.first() {
                            Some(RtVal::Data(HotVal::Enum { variant, .. })) => {
                                match variant.as_ref() {
                                    "Cover" => ObjectFit::Cover,
                                    "Contain" => ObjectFit::Contain,
                                    "Fill" => ObjectFit::Fill,
                                    "ScaleDown" => ObjectFit::ScaleDown,
                                    "None" => ObjectFit::None,
                                    other => return Err(format!("unknown ObjectFit::{other}")),
                                }
                            }
                            _ => return Err("object_fit expects ObjectFit".to_string()),
                        };
                        return Ok(RtVal::Node(BuiltNode::Img(i.object_fit(fit))));
                    }
                    let (i, _args) = match apply_styled(i, method, args, ctx)? {
                        Ok(i) => return Ok(RtVal::Node(BuiltNode::Img(i))),
                        Err(pair) => pair,
                    };
                    let _ = i;
                    Err(format!("unknown method `.{method}()` on Img"))
                }

                BuiltNode::Deferred(d) => {
                    if method == "with_priority" {
                        let prio = expect_usize(&args, 0, "with_priority")?;
                        return Ok(RtVal::Node(BuiltNode::Deferred(d.with_priority(prio))));
                    }
                    Err(format!("unknown method `.{method}()` on Deferred"))
                }

                BuiltNode::StyleRefinement(sr) => {
                    let (sr, _args) = match apply_styled(sr, method, args, ctx)? {
                        Ok(sr) => return Ok(RtVal::Node(BuiltNode::StyleRefinement(sr))),
                        Err(pair) => pair,
                    };
                    let _ = sr;
                    Err(format!("unknown method `.{method}()` on StyleRefinement"))
                }
            }
        }

        fn value_method(
            &self,
            recv: &HotVal,
            method: &str,
            args: Vec<RtVal<Self>>,
            _ctx: &mut Ctx<'_, Self>,
        ) -> Result<Option<RtVal<Self>>, String> {
            if let Some(color) = recv.downcast_opaque::<Hsla>() {
                match method {
                    "opacity" => {
                        let alpha = expect_f32(&args, 0, "Hsla::opacity")?;
                        return Ok(Some(RtVal::Data(HotVal::opaque(color.opacity(alpha)))));
                    }
                    "blend" => {
                        let other = expect_color(&args, 0, "Hsla::blend")?;
                        return Ok(Some(RtVal::Data(HotVal::opaque(color.blend(other)))));
                    }
                    "into" => {
                        return Ok(Some(RtVal::Data(HotVal::opaque(*color))));
                    }
                    _ => {}
                }
            }
            if let Some(c) = recv.downcast_opaque::<gpui::Rgba>() {
                if method == "into" {
                    let h: Hsla = (*c).into();
                    return Ok(Some(RtVal::Data(HotVal::opaque(h))));
                }
            }
            Ok(None)
        }

        fn cx_method(
            &self,
            method: &str,
            _args: Vec<RtVal<Self>>,
            ctx: &mut Ctx<'_, Self>,
        ) -> Result<Option<RtVal<Self>>, String> {
            match method {
                "stop_propagation" => {
                    ctx.cx.stop_propagation();
                    Ok(Some(RtVal::Data(HotVal::Unit)))
                }
                _ => Ok(None),
            }
        }

        fn binop(
            &self,
            op: BinOp,
            lhs: &HotVal,
            rhs: &HotVal,
        ) -> Result<Option<HotVal>, String> {
            if let (Some(a), Some(b)) = (
                lhs.downcast_opaque::<Pixels>(),
                rhs.downcast_opaque::<Pixels>(),
            ) {
                let fa = f32::from(*a);
                let fb = f32::from(*b);
                let out = match op {
                    BinOp::Add => HotVal::opaque(px(fa + fb)),
                    BinOp::Sub => HotVal::opaque(px(fa - fb)),
                    BinOp::Eq => HotVal::Bool(fa == fb),
                    BinOp::Ne => HotVal::Bool(fa != fb),
                    BinOp::Lt => HotVal::Bool(fa < fb),
                    BinOp::Le => HotVal::Bool(fa <= fb),
                    BinOp::Gt => HotVal::Bool(fa > fb),
                    BinOp::Ge => HotVal::Bool(fa >= fb),
                    _ => return Ok(None),
                };
                return Ok(Some(out));
            }
            Ok(None)
        }

        fn path_value(&self, path: &[String]) -> Option<RtVal<Self>> {
            let joined = path.join("::");
            let val = match joined.as_str() {
                "FontWeight::THIN" | "gpui::FontWeight::THIN" => HotVal::opaque(FontWeight::THIN),
                "FontWeight::EXTRA_LIGHT" | "gpui::FontWeight::EXTRA_LIGHT" => {
                    HotVal::opaque(FontWeight::EXTRA_LIGHT)
                }
                "FontWeight::LIGHT" | "gpui::FontWeight::LIGHT" => {
                    HotVal::opaque(FontWeight::LIGHT)
                }
                "FontWeight::NORMAL" | "gpui::FontWeight::NORMAL" => {
                    HotVal::opaque(FontWeight::NORMAL)
                }
                "FontWeight::MEDIUM" | "gpui::FontWeight::MEDIUM" => {
                    HotVal::opaque(FontWeight::MEDIUM)
                }
                "FontWeight::SEMIBOLD" | "gpui::FontWeight::SEMIBOLD" => {
                    HotVal::opaque(FontWeight::SEMIBOLD)
                }
                "FontWeight::BOLD" | "gpui::FontWeight::BOLD" => HotVal::opaque(FontWeight::BOLD),
                "FontWeight::EXTRA_BOLD" | "gpui::FontWeight::EXTRA_BOLD" => {
                    HotVal::opaque(FontWeight::EXTRA_BOLD)
                }
                "FontWeight::BLACK" | "gpui::FontWeight::BLACK" => {
                    HotVal::opaque(FontWeight::BLACK)
                }
                "MouseButton::Left" | "gpui::MouseButton::Left" => {
                    HotVal::opaque(MouseButton::Left)
                }
                "MouseButton::Right" | "gpui::MouseButton::Right" => {
                    HotVal::opaque(MouseButton::Right)
                }
                "MouseButton::Middle" | "gpui::MouseButton::Middle" => {
                    HotVal::opaque(MouseButton::Middle)
                }
                "WindowControlArea::Drag" | "gpui::WindowControlArea::Drag" => {
                    HotVal::opaque(WindowControlArea::Drag)
                }
                "WindowControlArea::Close" | "gpui::WindowControlArea::Close" => {
                    HotVal::opaque(WindowControlArea::Close)
                }
                "WindowControlArea::Min" | "gpui::WindowControlArea::Min" => {
                    HotVal::opaque(WindowControlArea::Min)
                }
                "WindowControlArea::Max" | "gpui::WindowControlArea::Max" => {
                    HotVal::opaque(WindowControlArea::Max)
                }
                "ButtonVariant::Light" | "ui::ButtonVariant::Light" => {
                    HotVal::opaque(ButtonVariant::Light)
                }
                "ButtonVariant::Dark" | "ui::ButtonVariant::Dark" => {
                    HotVal::opaque(ButtonVariant::Dark)
                }
                "ButtonVariant::DarkOutlined" | "ui::ButtonVariant::DarkOutlined" => {
                    HotVal::opaque(ButtonVariant::DarkOutlined)
                }
                "ButtonVariant::Danger" | "ui::ButtonVariant::Danger" => {
                    HotVal::opaque(ButtonVariant::Danger)
                }
                "ButtonVariant::Subtle" | "ui::ButtonVariant::Subtle" => {
                    HotVal::opaque(ButtonVariant::Subtle)
                }
                _ => return None,
            };
            Some(RtVal::Data(val))
        }

        fn into_element(
            &self,
            value: RtVal<Self>,
            ctx: &mut Ctx<'_, Self>,
        ) -> Result<Self::Element, String> {
            match value {
                RtVal::Element(el) => Ok(el),
                RtVal::Node(n) => Ok(n.into_any_element()),
                RtVal::Data(HotVal::Str(s)) => Ok(SharedString::from(s.to_string()).into_any_element()),
                RtVal::Data(HotVal::Enum {
                    variant,
                    fields: hot_ui::EnumFields::Tuple(items),
                    ..
                }) if variant.as_ref() == "Some" && items.len() == 1 => {
                    self.into_element(RtVal::Data(items[0].clone()), ctx)
                }
                RtVal::Data(HotVal::Enum { variant, .. }) if variant.as_ref() == "None" => {
                    Ok(self.empty_element(ctx))
                }
                RtVal::Data(HotVal::Unit) => Ok(self.empty_element(ctx)),
                RtVal::Data(hv) => {
                    if let Some(ss) = hv.downcast_opaque::<SharedString>() {
                        Ok(ss.clone().into_any_element())
                    } else {
                        Ok(hv.display().into_any_element())
                    }
                }
                RtVal::List(items) => {
                    let mut container = div();
                    for item in items {
                        container = container.child(self.into_element(item, ctx)?);
                    }
                    Ok(container.into_any_element())
                }
                _ => Err("value cannot be converted to a GPUI AnyElement".to_string()),
            }
        }

        fn empty_element(&self, _ctx: &mut Ctx<'_, Self>) -> Self::Element {
            div().into_any_element()
        }

        fn use_keyed_state(
            &self,
            key: &LocalStateHandle,
            init: HotVal,
            ctx: &mut Ctx<'_, Self>,
        ) -> Self::State {
            let elem_id = ElementId::Name(SharedString::from(key.key.to_string()));
            if let Some(window) = ctx.window.as_deref_mut() {
                window.use_keyed_state(elem_id, ctx.cx, |_, _| init)
            } else {
                ctx.cx.new(|_| init)
            }
        }

        fn read_state(&self, state: &Self::State, ctx: &mut Ctx<'_, Self>) -> HotVal {
            state.read(ctx.cx).clone()
        }

        fn write_state(
            &self,
            state: &Self::State,
            value: HotVal,
            notify: bool,
            ctx: &mut Ctx<'_, Self>,
        ) {
            state.update(ctx.cx, |slot, cx| {
                *slot = value;
                if notify {
                    cx.notify();
                }
            });
        }

        fn error_element(&self, diag: &HotDiagnostic, _ctx: &mut Ctx<'_, Self>) -> Self::Element {
            div()
                .p_3()
                .rounded(px(8.0))
                .bg(theme::danger_soft_bg())
                .border_1()
                .border_color(theme::danger_bg())
                .text_xs()
                .text_color(theme::white())
                .child(format!("hot-ui error ({}): {}", diag.short_location(), diag.message))
                .into_any_element()
        }

        fn known_methods(&self) -> Vec<&'static str> {
            vec![
                "id",
                "child",
                "children",
                "into_any_element",
                "into_any",
                "path",
                "flex",
                "block",
                "grid",
                "grid_cols",
                "flex_row",
                "flex_col",
                "flex_wrap",
                "flex_nowrap",
                "flex_1",
                "flex_auto",
                "flex_initial",
                "flex_none",
                "flex_grow",
                "flex_shrink",
                "flex_shrink_0",
                "items_start",
                "items_end",
                "items_center",
                "items_baseline",
                "justify_start",
                "justify_end",
                "justify_center",
                "justify_between",
                "justify_around",
                "relative",
                "absolute",
                "inset_0",
                "top",
                "bottom",
                "left",
                "right",
                "overflow_hidden",
                "overflow_y_scroll",
                "overflow_x_scroll",
                "overflow_scroll",
                "track_scroll_id",
                "w",
                "h",
                "size",
                "min_w",
                "max_w",
                "min_h",
                "max_h",
                "w_full",
                "h_full",
                "size_full",
                "min_w_0",
                "min_h_0",
                "gap",
                "gap_x",
                "gap_y",
                "gap_1",
                "gap_2",
                "gap_3",
                "gap_4",
                "gap_5",
                "gap_6",
                "p",
                "px",
                "py",
                "pt",
                "pb",
                "pl",
                "pr",
                "p_2",
                "p_3",
                "p_4",
                "p_5",
                "p_8",
                "px_2",
                "px_3",
                "px_4",
                "px_5",
                "py_1",
                "py_2",
                "py_3",
                "py_5",
                "py_10",
                "mt",
                "mb",
                "ml",
                "mr",
                "bg",
                "text_color",
                "border_color",
                "opacity",
                "font_family",
                "font_weight",
                "text_size",
                "line_height",
                "line_clamp",
                "text_xs",
                "text_sm",
                "text_base",
                "text_lg",
                "text_xl",
                "truncate",
                "whitespace_nowrap",
                "text_ellipsis",
                "border",
                "border_1",
                "border_2",
                "border_t_1",
                "border_b_1",
                "border_l",
                "rounded",
                "rounded_md",
                "rounded_lg",
                "rounded_full",
                "rounded_l",
                "rounded_r",
                "shadow_sm",
                "shadow_md",
                "shadow_lg",
                "cursor_pointer",
                "occlude",
                "group",
                "hover",
                "active",
                "group_hover",
                "on_click",
                "on_hover",
                "on_mouse_down",
                "on_mouse_up",
                "on_scroll_wheel",
            ]
        }

        fn known_fns(&self) -> Vec<&'static str> {
            vec![
                "div",
                "svg",
                "px",
                "rems",
                "relative",
                "rgb",
                "rgba",
                "hsla",
                "SharedString::from",
                "ElementId::Name",
            ]
        }

        fn node_type_name(&self, node: &Self::Node) -> Option<String> {
            Some(node.type_name().to_string())
        }
    }

    // -------------------------------------------------------------------------
    // App theme & UI host helper registrations
    // -------------------------------------------------------------------------

    fn register_theme_host(table: &mut HostTable<GpuiBackend>) {
        table.register_fn("theme::nier_dark", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::nier_dark())))
        });
        table.register_fn("theme::nier_dark_hover", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::nier_dark_hover())))
        });
        table.register_fn("theme::nier_light", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::nier_light())))
        });
        table.register_fn("theme::nier_light_95", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::nier_light_95())))
        });
        table.register_fn("theme::nier_light_muted", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::nier_light_muted())))
        });
        table.register_fn("theme::nier_card_desc", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::nier_card_desc())))
        });
        table.register_fn("theme::nier_empty_image_bg", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::nier_empty_image_bg())))
        });
        table.register_fn("theme::nier_modal_close_border", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::nier_modal_close_border())))
        });
        table.register_fn("theme::pvp_panel_bg", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::pvp_panel_bg())))
        });
        table.register_fn("theme::pvp_subcard_bg", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::pvp_subcard_bg())))
        });
        table.register_fn("theme::pvp_header_bg", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::pvp_header_bg())))
        });
        table.register_fn("theme::overlay_darken", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::overlay_darken())))
        });
        table.register_fn("theme::active_nav_tint", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::active_nav_tint())))
        });
        table.register_fn("theme::danger_bg", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::danger_bg())))
        });
        table.register_fn("theme::danger_soft_bg", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::danger_soft_bg())))
        });
        table.register_fn("theme::success_bg", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::success_bg())))
        });
        table.register_fn("theme::warning_bg", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::warning_bg())))
        });
        table.register_fn("theme::supporter_badge_bg", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::supporter_badge_bg())))
        });
        table.register_fn("theme::moderator_badge_bg", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::moderator_badge_bg())))
        });
        table.register_fn("theme::white", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::white())))
        });
        table.register_fn("theme::emerald_text", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::emerald_text())))
        });
        table.register_fn("theme::rose_text", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::rose_text())))
        });
        table.register_fn("theme::amber_text", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::amber_text())))
        });
        table.register_fn("theme::top_nav_bg", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::top_nav_bg())))
        });
        table.register_fn("theme::top_nav_fg", |_, _| {
            Ok(RtVal::Data(HotVal::opaque(theme::top_nav_fg())))
        });
        table.register_fn("theme::font_ui", |_, _| {
            Ok(RtVal::Data(HotVal::str(theme::font_ui())))
        });
        table.register_fn("theme::font_nier", |_, _| {
            Ok(RtVal::Data(HotVal::str(theme::font_nier())))
        });
        table.register_fn("theme::use_native_windows_controls", |_, _| {
            Ok(RtVal::Data(HotVal::Bool(
                theme::use_native_windows_controls(),
            )))
        });

        table.register_const(
            "theme::TOP_NAV_HEIGHT",
            HotVal::Float(theme::TOP_NAV_HEIGHT as f64),
        );
        table.register_const(
            "theme::MACOS_TRAFFIC_LIGHT_SAFE_AREA",
            HotVal::Float(theme::MACOS_TRAFFIC_LIGHT_SAFE_AREA as f64),
        );
        table.register_const("theme::FONT_UI", HotVal::str(theme::font_ui()));

        // Shared UI helpers from components::ui
        table.register_fn("ui::nier_chip", |args, _| {
            let text = expect_string(&args, 0, "nier_chip")?;
            let bg = expect_color(&args, 1, "nier_chip")?;
            let fg = expect_color(&args, 2, "nier_chip")?;
            Ok(RtVal::Node(BuiltNode::Div(nier_chip(text, bg, fg))))
        });
        table.register_fn("ui::role_badges", |args, _| {
            let b = |i: usize| -> Result<bool, String> {
                match args.get(i) {
                    Some(RtVal::Data(HotVal::Bool(v))) => Ok(*v),
                    _ => Err(format!("role_badges: expected bool at arg #{i}")),
                }
            };
            Ok(RtVal::Node(BuiltNode::Div(role_badges(
                b(0)?,
                b(1)?,
                b(2)?,
                b(3)?,
            ))))
        });
        table.register_fn("ui::nier_button", |args, _| {
            let id = expect_string(&args, 0, "nier_button")?;
            let label = expect_string(&args, 1, "nier_button")?;
            let variant = match args.get(2) {
                Some(RtVal::Data(hv)) => {
                    if let Some(v) = hv.downcast_opaque::<ButtonVariant>() {
                        *v
                    } else if let HotVal::Enum { variant, .. } = hv {
                        match variant.as_ref() {
                            "Light" => ButtonVariant::Light,
                            "Dark" => ButtonVariant::Dark,
                            "DarkOutlined" => ButtonVariant::DarkOutlined,
                            "Danger" => ButtonVariant::Danger,
                            "Subtle" => ButtonVariant::Subtle,
                            other => return Err(format!("unknown ButtonVariant::{other}")),
                        }
                    } else {
                        return Err("nier_button: expected ButtonVariant at arg #2".to_string());
                    }
                }
                _ => return Err("nier_button: expected ButtonVariant at arg #2".to_string()),
            };
            let active = match args.get(3) {
                Some(RtVal::Data(HotVal::Bool(v))) => *v,
                _ => return Err("nier_button: expected bool at arg #3".to_string()),
            };
            Ok(RtVal::Node(BuiltNode::StatefulDiv(nier_button(
                id, label, variant, active,
            ))))
        });
        table.register_fn("ui::cover_image_skeleton", |args, _| {
            let id = expect_string(&args, 0, "cover_image_skeleton")?;
            Ok(RtVal::Element(cover_image_skeleton(id)))
        });
        table.register_fn("ui::section_card", |args, ctx| {
            let title = expect_string(&args, 0, "section_card")?;
            let icon_path = expect_string(&args, 1, "section_card")?;
            let subtitle = expect_string(&args, 2, "section_card")?;
            let body_val = args
                .into_iter()
                .nth(3)
                .ok_or_else(|| "section_card expects body element at arg #3".to_string())?;
            let body = ctx.backend.into_element(body_val, ctx)?;
            Ok(RtVal::Node(BuiltNode::Div(section_card(
                title, icon_path, subtitle, body,
            ))))
        });
        table.register_fn("ui::section_card_with_action", |args, ctx| {
            let title = expect_string(&args, 0, "section_card_with_action")?;
            let icon_path = expect_string(&args, 1, "section_card_with_action")?;
            let subtitle = expect_string(&args, 2, "section_card_with_action")?;
            let mut it = args.into_iter().skip(3);
            let action_val = it.next().ok_or_else(|| {
                "section_card_with_action expects header_action at arg #3".to_string()
            })?;
            let body_val = it.next().ok_or_else(|| {
                "section_card_with_action expects body element at arg #4".to_string()
            })?;
            let header_action = ctx.backend.into_element(action_val, ctx)?;
            let body = ctx.backend.into_element(body_val, ctx)?;
            Ok(RtVal::Node(BuiltNode::Div(section_card_with_action(
                title,
                icon_path,
                subtitle,
                header_action,
                body,
            ))))
        });
        table.register_fn("ui::vertical_scrollbar", |args, _| {
            let id = expect_string(&args, 0, "vertical_scrollbar")?;
            Ok(RtVal::Element(vertical_scrollbar(id)))
        });
        table.register_fn("ui::vertical_scrollbar_light", |args, _| {
            let id = expect_string(&args, 0, "vertical_scrollbar_light")?;
            Ok(RtVal::Element(vertical_scrollbar_light(id)))
        });
        table.register_fn("ui::nested_scroll_box", |args, ctx| {
            let id = expect_string(&args, 0, "nested_scroll_box")?;
            let max_h = expect_f32(&args, 1, "nested_scroll_box")?;
            let content_val = args
                .into_iter()
                .nth(2)
                .ok_or_else(|| "nested_scroll_box expects content element at arg #2".to_string())?;
            let content = ctx.backend.into_element(content_val, ctx)?;
            Ok(RtVal::Element(nested_scroll_box(id, max_h, content)))
        });
        table.register_fn("ui::render_markdown", |args, _| {
            let text = expect_string(&args, 0, "render_markdown")?;
            Ok(RtVal::Element(render_markdown(text)))
        });
        table.register_fn("ui::swipeable_toast", |args, ctx| {
            let id = expect_string(&args, 0, "swipeable_toast")?;
            let mut it = args.into_iter().skip(1);
            let content_val = it.next().ok_or_else(|| {
                "swipeable_toast expects content element at arg #1".to_string()
            })?;
            let dismiss_val = it.next().ok_or_else(|| {
                "swipeable_toast expects on_dismiss closure at arg #2".to_string()
            })?;
            let drag_val = it.next().ok_or_else(|| {
                "swipeable_toast expects on_drag_change closure at arg #3".to_string()
            })?;
            let content = ctx.backend.into_element(content_val, ctx)?;
            let dismiss_closure = match dismiss_val {
                RtVal::Closure(c) => c,
                _ => return Err("swipeable_toast: expected closure at arg #2".to_string()),
            };
            let drag_closure = match drag_val {
                RtVal::Closure(c) => c,
                _ => return Err("swipeable_toast: expected closure at arg #3".to_string()),
            };
            let backend_dismiss = ctx.backend.clone();
            let backend_drag = ctx.backend.clone();
            Ok(RtVal::Element(swipeable_toast(
                id,
                content,
                move |window, cx| {
                    if let Err(err) = invoke_event_closure(
                        &backend_dismiss,
                        &dismiss_closure,
                        vec![RtVal::Window, RtVal::Cx],
                        Some(window),
                        cx,
                    ) {
                        eprintln!("[hot-ui] swipeable_toast on_dismiss error: {err}");
                    }
                },
                move |dragging, window, cx| {
                    if let Err(err) = invoke_event_closure(
                        &backend_drag,
                        &drag_closure,
                        vec![
                            RtVal::Data(HotVal::Bool(dragging)),
                            RtVal::Window,
                            RtVal::Cx,
                        ],
                        Some(window),
                        cx,
                    ) {
                        eprintln!("[hot-ui] swipeable_toast on_drag_change error: {err}");
                    }
                },
            )))
        });
        table.register_fn("ui::animated_page", |args, ctx| {
            let id = expect_string(&args, 0, "animated_page")?;
            let fill_height = match args.get(1) {
                Some(RtVal::Data(HotVal::Bool(b))) => *b,
                _ => return Err("animated_page expects bool at arg #1".to_string()),
            };
            let content_val = args
                .into_iter()
                .nth(2)
                .ok_or_else(|| "animated_page expects content element at arg #2".to_string())?;
            let content = ctx.backend.into_element(content_val, ctx)?;
            Ok(RtVal::Element(animated_page(id, fill_height, content)))
        });
        table.register_fn("ui::animated_fade_in", |args, ctx| {
            let id = expect_string(&args, 0, "animated_fade_in")?;
            let duration_ms = expect_u32(&args, 1, "animated_fade_in")? as u64;
            let content_val = args
                .into_iter()
                .nth(2)
                .ok_or_else(|| "animated_fade_in expects content element at arg #2".to_string())?;
            let content = ctx.backend.into_element(content_val, ctx)?;
            Ok(RtVal::Element(animated_fade_in(id, duration_ms, content)))
        });
        table.register_fn("ui::animated_modal_backdrop", |args, ctx| {
            let id = expect_string(&args, 0, "animated_modal_backdrop")?;
            let content_val = args
                .into_iter()
                .nth(1)
                .ok_or_else(|| "animated_modal_backdrop expects content element at arg #1".to_string())?;
            let content = ctx.backend.into_element(content_val, ctx)?;
            Ok(RtVal::Element(animated_modal_backdrop(id, content)))
        });
        table.register_fn("ui::animated_modal_card", |args, ctx| {
            let id = expect_string(&args, 0, "animated_modal_card")?;
            let fill_size = match args.get(1) {
                Some(RtVal::Data(HotVal::Bool(b))) => *b,
                _ => return Err("animated_modal_card expects bool at arg #1".to_string()),
            };
            let content_val = args
                .into_iter()
                .nth(2)
                .ok_or_else(|| "animated_modal_card expects content element at arg #2".to_string())?;
            let content = ctx.backend.into_element(content_val, ctx)?;
            Ok(RtVal::Element(animated_modal_card(id, fill_size, content)))
        });
        table.register_fn("ui::animated_dropdown", |args, ctx| {
            let id = expect_string(&args, 0, "animated_dropdown")?;
            let content_val = args
                .into_iter()
                .nth(1)
                .ok_or_else(|| "animated_dropdown expects content element at arg #1".to_string())?;
            let content = ctx.backend.into_element(content_val, ctx)?;
            Ok(RtVal::Element(animated_dropdown(id, content)))
        });
        table.register_fn("ui::animated_toast_entrance", |args, ctx| {
            let id = expect_string(&args, 0, "animated_toast_entrance")?;
            let content_val = args
                .into_iter()
                .nth(1)
                .ok_or_else(|| "animated_toast_entrance expects content element at arg #1".to_string())?;
            let content = ctx.backend.into_element(content_val, ctx)?;
            Ok(RtVal::Element(animated_toast_entrance(id, content)))
        });
        table.register_fn("ui::animated_card_entrance", |args, ctx| {
            let id = expect_string(&args, 0, "animated_card_entrance")?;
            let index = expect_usize(&args, 1, "animated_card_entrance")?;
            let content_val = args
                .into_iter()
                .nth(2)
                .ok_or_else(|| "animated_card_entrance expects content element at arg #2".to_string())?;
            let content = ctx.backend.into_element(content_val, ctx)?;
            Ok(RtVal::Element(animated_card_entrance(id, index, content)))
        });
        table.register_fn("ui::animated_hover_surface", |args, ctx| {
            let id = expect_string(&args, 0, "animated_hover_surface")?;
            let normal_bg = expect_color(&args, 1, "animated_hover_surface")?;
            let hover_bg = expect_color(&args, 2, "animated_hover_surface")?;
            let radius_px = expect_f32(&args, 3, "animated_hover_surface")?;
            let content_val = args
                .into_iter()
                .nth(4)
                .ok_or_else(|| "animated_hover_surface expects content element at arg #4".to_string())?;
            let content = ctx.backend.into_element(content_val, ctx)?;
            Ok(RtVal::Element(animated_hover_surface(
                id, normal_bg, hover_bg, radius_px, content,
            )))
        });
        table.register_fn("ui::animated_hover_surface_lr", |args, ctx| {
            let id = expect_string(&args, 0, "animated_hover_surface_lr")?;
            let normal_bg = expect_color(&args, 1, "animated_hover_surface_lr")?;
            let hover_bg = expect_color(&args, 2, "animated_hover_surface_lr")?;
            let radius_l_px = expect_f32(&args, 3, "animated_hover_surface_lr")?;
            let radius_r_px = expect_f32(&args, 4, "animated_hover_surface_lr")?;
            let content_val = args
                .into_iter()
                .nth(5)
                .ok_or_else(|| "animated_hover_surface_lr expects content element at arg #5".to_string())?;
            let content = ctx.backend.into_element(content_val, ctx)?;
            Ok(RtVal::Element(animated_hover_surface_lr(
                id,
                normal_bg,
                hover_bg,
                radius_l_px,
                radius_r_px,
                content,
            )))
        });
        table.register_fn("ui::animated_color_transition", |args, ctx| {
            let id = expect_string(&args, 0, "animated_color_transition")?;
            let target_bg = expect_color(&args, 1, "animated_color_transition")?;
            let radius_px = expect_f32(&args, 2, "animated_color_transition")?;
            let content_val = args
                .into_iter()
                .nth(3)
                .ok_or_else(|| "animated_color_transition expects content element at arg #3".to_string())?;
            let content = ctx.backend.into_element(content_val, ctx)?;
            Ok(RtVal::Element(animated_color_transition(
                id, target_bg, radius_px, content,
            )))
        });
        table.register_fn("ui::animated_color_transition_lr", |args, ctx| {
            let id = expect_string(&args, 0, "animated_color_transition_lr")?;
            let target_bg = expect_color(&args, 1, "animated_color_transition_lr")?;
            let radius_l_px = expect_f32(&args, 2, "animated_color_transition_lr")?;
            let radius_r_px = expect_f32(&args, 3, "animated_color_transition_lr")?;
            let content_val = args
                .into_iter()
                .nth(4)
                .ok_or_else(|| "animated_color_transition_lr expects content element at arg #4".to_string())?;
            let content = ctx.backend.into_element(content_val, ctx)?;
            Ok(RtVal::Element(animated_color_transition_lr(
                id,
                target_bg,
                radius_l_px,
                radius_r_px,
                content,
            )))
        });
    }

    pub fn init(cx: &mut App) {
        static BACKEND_ONCE: std::sync::Once = std::sync::Once::new();
        BACKEND_ONCE.call_once(|| {
            hot_ui::register_backend_runner(GpuiBackend::current);
        });

        static WATCHER_ONCE: std::sync::Once = std::sync::Once::new();
        WATCHER_ONCE.call_once(|| {
            let (tx, rx) = hot_ui::wake_channel();
            hot_ui::HotRegistry::global().add_wake_handler(Arc::new(move |evt| {
                tx.send(evt);
            }));

            let cfg = hot_ui::WatchConfig::for_crate(env!("CARGO_MANIFEST_DIR"));
            if let Err(err) = hot_ui::start_watching(cfg) {
                eprintln!("[hot-ui] watcher disabled: {err}");
            }

            cx.spawn(async move |cx| {
                while let Some(_evt) = rx.next().await {
                    let _ = cx.update(|cx| {
                        cx.refresh_windows();
                    });
                }
            })
            .detach();
        });
    }

    pub fn status_badge() -> Option<AnyElement> {
        let status = hot_ui::status();

        let (label, icon_path, fg, bg, border) = match &status.diagnostic {
            Some(diag) => (
                format!("hot-ui error — {} (LKG)", diag.short_location()),
                "icons/alert-triangle.svg",
                theme::white(),
                theme::danger_bg(),
                theme::rose_text(),
            ),
            None => (
                format!(
                    "hot-ui | gen #{} | {:.1}ms",
                    status.generation, status.last_reload_ms
                ),
                "icons/check.svg",
                theme::nier_light(),
                rgba(0x1f1e1ae6).into(),
                rgba(0xcdc8b055).into(),
            ),
        };

        Some(
            div()
                .id(SharedString::from("hot-ui-status-badge"))
                .absolute()
                .left(px(12.0))
                .bottom(px(8.0))
                .px_2()
                .py(px(3.0))
                .rounded(px(6.0))
                .bg(bg)
                .border_1()
                .border_color(border)
                .shadow_md()
                .flex()
                .items_center()
                .gap(px(5.0))
                .text_size(px(11.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(fg)
                .child(svg().path(icon_path).size(px(12.0)).text_color(fg))
                .child(label)
                .into_any_element(),
        )
    }
}

/// Initializes the `hot-ui` GPUI 0.2.2 backend and starts the background source watcher.
/// No-op when compiled without `feature = "hot-ui"`.
pub fn init(cx: &mut App) {
    #[cfg(feature = "hot-ui")]
    inner::init(cx);
    #[cfg(not(feature = "hot-ui"))]
    let _ = cx;
}

/// Renders the floating `hot-ui` HUD status pill in dev mode (`None` in release/default builds).
pub fn status_badge() -> Option<AnyElement> {
    #[cfg(feature = "hot-ui")]
    {
        inner::status_badge()
    }
    #[cfg(not(feature = "hot-ui"))]
    {
        None
    }
}

#[cfg(all(test, feature = "hot-ui"))]
mod tests {
    use hot_ui::{EvalLimits, HotEngine};

    #[test]
    fn hot_ui_views_compile_to_bytecode() {
        let mut engine = HotEngine::new(EvalLimits::DEFAULT);
        for (module, src) in [
            ("components::browse", include_str!("components/browse.rs")),
            ("components::library", include_str!("components/library.rs")),
            ("components::settings", include_str!("components/settings.rs")),
            (
                "components::troubleshooting",
                include_str!("components/troubleshooting.rs"),
            ),
            (
                "components::top_navigation",
                include_str!("components/top_navigation.rs"),
            ),
            (
                "components::modals::base",
                include_str!("components/modals/base.rs"),
            ),
            (
                "components::modals::initialization",
                include_str!("components/modals/initialization.rs"),
            ),
            (
                "components::modals::wine_select",
                include_str!("components/modals/wine_select.rs"),
            ),
            (
                "components::modals::legacy_electron",
                include_str!("components/modals/legacy_electron.rs"),
            ),
            (
                "components::modals::profile",
                include_str!("components/modals/profile.rs"),
            ),
            (
                "components::modals::info",
                include_str!("components/modals/info.rs"),
            ),
            (
                "components::modals::changelog",
                include_str!("components/modals/changelog.rs"),
            ),
            (
                "components::modals::update",
                include_str!("components/modals/update.rs"),
            ),
            ("components::mod_view", include_str!("components/mod_view.rs")),
            ("components::pvp", include_str!("components/pvp.rs")),
            (
                "screens::main_screen",
                include_str!("screens/main_screen.rs"),
            ),
        ] {
            if let Err(diags) = engine.upsert_module(module, src) {
                panic!("upsert_module({module}) failed: {diags:#?}");
            }
        }
        // Ensure every #[hot_ui] entry function and its helpers compile without errors.
        for (module, func) in [
            ("components::browse", "render_browse_view"),
            ("components::library", "render_library_view"),
            ("components::settings", "render_settings_view"),
            ("components::troubleshooting", "render_troubleshooting_view"),
            ("components::top_navigation", "render_top_navigation_view"),
            ("components::modals::base", "render_modal_base_view"),
            ("components::modals::base", "render_large_modal_base_view"),
            (
                "components::modals::initialization",
                "render_initialization_body_view",
            ),
            (
                "components::modals::wine_select",
                "render_wine_select_body_view",
            ),
            (
                "components::modals::legacy_electron",
                "render_legacy_electron_body_view",
            ),
            ("components::modals::profile", "render_profile_body_view"),
            ("components::modals::info", "render_info_body_view"),
            (
                "components::modals::changelog",
                "render_changelog_body_view",
            ),
            ("components::modals::update", "render_update_body_view"),
            ("components::mod_view", "render_mod_view_inner"),
            ("components::mod_view", "render_videos_tab_view"),
            ("components::pvp", "render_pvp_leaderboard_view"),
            ("components::pvp", "render_pvp_matches_view"),
            ("components::pvp", "render_pvp_stats_view"),
            ("screens::main_screen", "render_main_screen_view"),
        ] {
            let dis = engine.disassemble(module, func);
            assert!(
                dis.is_ok(),
                "failed to compile {module}::{func} to hot-ui bytecode: {:?}",
                dis.err()
            );
        }
    }
}
