//! Visual rows share UTF-8 offsets with the input model. A soft wrap consumes no character.
use super::*;
struct Row {
    range: Range<usize>,
    line: ShapedLine,
}
#[derive(Default)]
pub(super) struct Layout {
    rows: Vec<Row>,
    top: usize,
    height: Pixels,
    visible: usize,
    last_cursor: Option<usize>,
    pub(super) preferred: Option<Pixels>,
    text: SharedString,
}
impl Layout {
    pub(super) fn matches(&self, text: &SharedString) -> bool {
        self.text == *text
    }
    fn row(&self, offset: usize) -> usize {
        self.rows
            .partition_point(|r| r.range.start <= offset)
            .saturating_sub(1)
    }
    fn x(&self, i: usize, offset: usize) -> Pixels {
        let row = &self.rows[i];
        row.line
            .x_for_index(offset.clamp(row.range.start, row.range.end) - row.range.start)
    }
    fn offset(&self, i: usize, x: Pixels) -> usize {
        let row = &self.rows[i];
        let offset = row.range.start + row.line.closest_index_for_x(x);
        let end = if self
            .rows
            .get(i + 1)
            .is_some_and(|next| next.range.start == row.range.end)
        {
            self.text[row.range.clone()]
                .grapheme_indices(true)
                .next_back()
                .map_or(row.range.start, |(n, _)| row.range.start + n)
        } else {
            row.range.end
        };
        offset.min(end)
    }
    pub(super) fn at(&self, pt: Point<Pixels>, bounds: Bounds<Pixels>) -> usize {
        if self.rows.is_empty() {
            return 0;
        }
        let dy = (f32::from(pt.y - bounds.top()) / f32::from(self.height)).floor() as isize;
        self.offset(
            self.top.saturating_add_signed(dy).min(self.rows.len() - 1),
            pt.x - bounds.left(),
        )
    }
    pub(super) fn caret_bounds(
        &self,
        bounds: Bounds<Pixels>,
        range: Range<usize>,
    ) -> Option<Bounds<Pixels>> {
        if self.rows.is_empty() {
            return None;
        }
        let i = self.row(range.start);
        let x = self.x(i, range.start);
        let y = self.height * (i as f32 - self.top as f32);
        Some(Bounds::new(
            point(bounds.left() + x, bounds.top() + y),
            size((self.x(i, range.end) - x).max(px(1.)), self.height),
        ))
    }
    pub(super) fn build(input: &TextInput, bounds: Bounds<Pixels>, window: &mut Window) -> Self {
        let old = input.multi.as_ref().unwrap();
        let height = window.line_height().max(px(1.));
        let width = (bounds.size.width - px(2.)).max(px(1.));
        let visible = (f32::from(bounds.size.height) / f32::from(height))
            .floor()
            .max(1.) as usize;
        let mut rows = Vec::new();
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let shape = |s: &str| {
            let run = TextRun {
                len: s.len(),
                font: style.font(),
                color: if input.content.is_empty() {
                    hsla(0., 0., 0.7, 1.)
                } else {
                    style.color
                },
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            window.text_system().shape_line(
                SharedString::from(s.to_owned()),
                font_size,
                &[run],
                None,
            )
        };
        let mut start = 0;
        for paragraph in input.content.split('\n') {
            let line = shape(paragraph);
            let mut first = 0;
            let mut left = px(0.);
            for (i, g) in paragraph.grapheme_indices(true) {
                if i > first && line.x_for_index(i + g.len()) - left > width {
                    rows.push(Row {
                        range: start + first..start + i,
                        line: shape(&paragraph[first..i]),
                    });
                    first = i;
                    left = line.x_for_index(i);
                }
            }
            let last = if input.content.is_empty() {
                shape(input.placeholder.lines().next().unwrap_or_default())
            } else if first == 0 {
                line
            } else {
                shape(&paragraph[first..])
            };
            rows.push(Row {
                range: start + first..start + paragraph.len(),
                line: last,
            });
            start += paragraph.len() + 1;
        }
        let cursor = input.cursor_offset();
        let mut layout = Self {
            rows,
            top: old.top,
            height,
            visible,
            last_cursor: Some(cursor),
            preferred: old.preferred,
            text: input.content.clone(),
        };
        if old.last_cursor != Some(cursor)
            || old.text != input.content
            || old.visible != visible
            || old.rows.len() != layout.rows.len()
        {
            let row = layout.row(cursor);
            layout.top = layout.top.min(row).max((row + 1).saturating_sub(visible));
        }
        layout.top = layout.top.min(layout.rows.len().saturating_sub(visible));
        layout
    }
    pub(super) fn draw(
        &self,
        input: &TextInput,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let cursor = input.cursor_offset();
        let active = input.focus_handle.is_focused(window);
        let current = self.row(cursor);
        for (i, row) in self
            .rows
            .iter()
            .enumerate()
            .skip(self.top)
            .take(self.visible + 1)
        {
            let top = bounds.top() + self.height * ((i - self.top) as f32);
            if top >= bounds.bottom() {
                break;
            }
            let span = |s: &Range<usize>| {
                let left = self.x(i, s.start);
                let right = if s.end > row.range.end {
                    bounds.size.width
                } else {
                    self.x(i, s.end)
                };
                (bounds.left() + left, (right - left).max(px(0.)))
            };
            let sel = &input.selected_range;
            if active && !sel.is_empty() && sel.start <= row.range.end && sel.end > row.range.start
            {
                let (x, w) = span(sel);
                window.paint_quad(fill(
                    Bounds::new(point(x, top), size(w, self.height)),
                    rgba(0x408be080),
                ));
            }
            let _ = row
                .line
                .paint(point(bounds.left(), top), self.height, window, cx);
            if let Some(mark) = &input.marked_range {
                let (x, w) = span(mark);
                if mark.start <= row.range.end && mark.end > row.range.start && w > px(0.) {
                    window.paint_quad(fill(
                        Bounds::new(point(x, top + self.height - px(2.)), size(w, px(1.))),
                        rgb(0x75dbfc),
                    ));
                }
            }
            if active && i == current {
                window.paint_quad(fill(
                    Bounds::new(
                        point(bounds.left() + self.x(i, cursor), top),
                        size(px(2.), self.height),
                    ),
                    rgb(0x75dbfc),
                ));
            }
        }
    }
}
impl TextInput {
    pub(super) fn vertical_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(layout) = &self.multi else {
            return;
        };
        if self.marked_range.is_some() {
            return;
        }
        let key = event.keystroke.key.as_str();
        if key == "enter" {
            self.replace_text_in_range(None, "\n", window, cx);
            cx.stop_propagation();
            return;
        }
        if !matches!(key, "up" | "down") || layout.rows.is_empty() || layout.text != self.content {
            return;
        }
        let cursor = self.cursor_offset();
        let row = layout.row(cursor);
        let x = layout.preferred.unwrap_or_else(|| layout.x(row, cursor));
        let next = if key == "up" {
            row.saturating_sub(1)
        } else {
            (row + 1).min(layout.rows.len() - 1)
        };
        let offset = layout.offset(next, x);
        if event.keystroke.modifiers.shift {
            self.select_to(offset, cx);
        } else {
            self.move_to(offset, cx);
        }
        self.multi.as_mut().unwrap().preferred = Some(x);
        cx.stop_propagation();
    }
    pub(super) fn scroll_text(
        &mut self,
        event: &gpui::ScrollWheelEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(layout) = &mut self.multi else {
            return;
        };
        let dy = f32::from(event.delta.pixel_delta(px(22.)).y);
        if dy == 0. {
            return;
        }
        let amount = (-dy / f32::from(layout.height).max(1.)).round() as isize;
        layout.top = layout
            .top
            .saturating_add_signed(if amount == 0 {
                -dy.signum() as isize
            } else {
                amount
            })
            .min(layout.rows.len().saturating_sub(layout.visible));
        cx.stop_propagation();
        cx.notify();
    }
    pub(super) fn row_edge(&self, end: bool) -> Option<usize> {
        let layout = self.multi.as_ref()?;
        if layout.rows.is_empty() || layout.text != self.content {
            return None;
        }
        let i = layout.row(self.cursor_offset());
        Some(if end {
            layout.offset(i, px(1000000.))
        } else {
            layout.rows[i].range.start
        })
    }
    #[cfg(test)]
    pub(crate) fn first_visible_row(&self) -> usize {
        self.multi.as_ref().map_or(0, |l| l.top)
    }
}
