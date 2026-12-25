use gpui::{
    point, px, size, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, SharedString, Size, TextAlign, TextRun,
    Window, WrappedLine,
};
use std::cell::RefCell;
use std::rc::Rc;

/// Text element that wraps to `wrap_width`, caps rendering at `max_lines`,
/// and appends `...` at the end of the last visible line when text overflows.
///
/// Works around GPUI 0.2.2's built-in `line_clamp` + `text_ellipsis`, which
/// computes truncation width as `line_width * max_lines` without accounting
/// for word-wrap whitespace on earlier lines (clipping the ellipsis off-screen).
pub fn clamped_text(text: impl Into<SharedString>, max_lines: usize) -> ClampedText {
    ClampedText {
        text: text.into(),
        max_lines: max_lines.max(1),
        state: Rc::new(RefCell::new(None)),
    }
}

pub struct ClampedText {
    text: SharedString,
    max_lines: usize,
    state: Rc<RefCell<Option<ClampedTextState>>>,
}

struct ClampedTextState {
    wrap_width: Option<Pixels>,
    font_size: Pixels,
    line_height: Pixels,
    lines: Vec<WrappedLine>,
    measured_size: Size<Pixels>,
}

impl IntoElement for ClampedText {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for ClampedText {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        _cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let text = self.text.clone();
        let max_lines = self.max_lines;
        let state_cell = self.state.clone();
        let text_style = window.text_style();
        let rem_size = window.rem_size();
        let font_size = text_style.font_size.to_pixels(rem_size);
        let line_height = text_style.line_height_in_pixels(rem_size);

        let layout_id = window.request_measured_layout(
            Default::default(),
            move |known_dimensions, available_space, window, _cx| {
                let wrap_width = known_dimensions.width.or(match available_space.width {
                    AvailableSpace::Definite(x) => Some(x),
                    _ => None,
                });

                if let Some(cached) = state_cell.borrow().as_ref() {
                    if cached.wrap_width == wrap_width
                        && cached.font_size == font_size
                        && cached.line_height == line_height
                    {
                        return cached.measured_size;
                    }
                }

                let run = text_style.to_run(text.len());
                let full_lines = window
                    .text_system()
                    .shape_text(text.clone(), font_size, &[run], wrap_width, None)
                    .unwrap_or_default();

                let total_visual_lines: usize = full_lines
                    .iter()
                    .map(|l| l.wrap_boundaries.len() + 1)
                    .sum();

                let final_lines = if total_visual_lines <= max_lines {
                    full_lines
                } else if let Some(max_w) = wrap_width {
                    let truncated = build_truncated_text(
                        &text,
                        &full_lines,
                        max_lines,
                        max_w,
                        font_size,
                        &text_style,
                        window,
                    );
                    let trunc_run = text_style.to_run(truncated.len());
                    window
                        .text_system()
                        .shape_text(truncated, font_size, &[trunc_run], Some(max_w), Some(max_lines))
                        .unwrap_or_default()
                } else {
                    full_lines
                };

                let mut visible_line_count = 0usize;
                let mut content_width = px(0.0);
                for line in &final_lines {
                    let count = line.wrap_boundaries.len() + 1;
                    visible_line_count += count;
                    content_width = content_width.max(line.width());
                }
                visible_line_count = visible_line_count.min(max_lines);

                let width = match known_dimensions.width {
                    Some(w) => w,
                    None => match wrap_width {
                        Some(w) => w.min(content_width),
                        None => content_width,
                    },
                };
                let height = known_dimensions
                    .height
                    .unwrap_or(line_height * visible_line_count as f32);
                let measured_size = size(width, height);

                *state_cell.borrow_mut() = Some(ClampedTextState {
                    wrap_width,
                    font_size,
                    line_height,
                    lines: final_lines.into_vec(),
                    measured_size,
                });

                measured_size
            },
        );

        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let borrow = self.state.borrow();
        let Some(state) = borrow.as_ref() else {
            return;
        };

        let mut remaining_lines = self.max_lines;
        let mut y = bounds.top();
        let line_height = state.line_height;

        for line in &state.lines {
            if remaining_lines == 0 {
                break;
            }
            let _ = line.paint(
                point(bounds.left(), y),
                line_height,
                TextAlign::Left,
                Some(bounds),
                window,
                cx,
            );
            let lines_in_para = line.wrap_boundaries.len() + 1;
            let painted = lines_in_para.min(remaining_lines);
            y += line_height * painted as f32;
            remaining_lines -= painted;
        }
    }
}

fn build_truncated_text(
    text: &str,
    full_lines: &[WrappedLine],
    max_lines: usize,
    wrap_width: Pixels,
    font_size: Pixels,
    text_style: &gpui::TextStyle,
    window: &Window,
) -> SharedString {
    let paragraphs: Vec<&str> = text.split('\n').collect();
    let suffix = "...";
    let mut lines_seen = 0usize;
    let mut out = String::with_capacity(text.len());

    for (para_idx, (para, wrapped)) in paragraphs.iter().zip(full_lines.iter()).enumerate() {
        let para_line_count = wrapped.wrap_boundaries.len() + 1;
        if lines_seen + para_line_count <= max_lines {
            if para_idx > 0 {
                out.push('\n');
            }
            if lines_seen + para_line_count == max_lines {
                // Paragraph fits up to `max_lines`, but there are more lines after it.
                let last_line_start = if para_line_count == 1 {
                    0
                } else {
                    boundary_start_byte(wrapped, para_line_count - 2, para.len())
                };
                out.push_str(&para[..last_line_start]);
                let last_part = para[last_line_start..].trim_end();
                let mut wrapper = window.text_system().line_wrapper(text_style.font(), font_size);
                let with_suffix = format!("{last_part}{suffix}");
                let mut runs: Vec<TextRun> = vec![text_style.to_run(with_suffix.len())];
                let truncated = wrapper.truncate_line(
                    SharedString::from(with_suffix),
                    wrap_width,
                    suffix,
                    &mut runs,
                );
                out.push_str(&truncated);
                return SharedString::from(out);
            }
            out.push_str(para);
            lines_seen += para_line_count;
        } else {
            // This paragraph overflows `max_lines`.
            if para_idx > 0 {
                out.push('\n');
            }
            let local_last_line = max_lines - lines_seen - 1;
            let last_line_start = if local_last_line == 0 {
                0
            } else {
                boundary_start_byte(wrapped, local_last_line - 1, para.len())
            };
            out.push_str(&para[..last_line_start]);

            let remainder = para[last_line_start..].trim_start();
            let mut wrapper = window.text_system().line_wrapper(text_style.font(), font_size);
            let mut runs: Vec<TextRun> = vec![text_style.to_run(remainder.len())];
            let truncated = wrapper.truncate_line(
                SharedString::from(remainder.to_string()),
                wrap_width,
                suffix,
                &mut runs,
            );
            let cleaned = if let Some(prefix) = truncated.strip_suffix(suffix) {
                format!("{}{suffix}", prefix.trim_end())
            } else {
                format!("{}{suffix}", truncated.trim_end())
            };
            out.push_str(&cleaned);
            return SharedString::from(out);
        }
    }

    SharedString::from(text.to_string())
}

fn boundary_start_byte(wrapped: &WrappedLine, boundary_idx: usize, max_len: usize) -> usize {
    let Some(wb) = wrapped.wrap_boundaries.get(boundary_idx) else {
        return max_len;
    };
    let runs = &wrapped.unwrapped_layout.runs;
    let Some(run) = runs.get(wb.run_ix) else {
        return max_len;
    };
    if let Some(next_glyph) = run.glyphs.get(wb.glyph_ix + 1) {
        return next_glyph.index.min(max_len);
    }
    if let Some(next_run) = runs.get(wb.run_ix + 1) {
        if let Some(first_glyph) = next_run.glyphs.first() {
            return first_glyph.index.min(max_len);
        }
    }
    max_len
}
