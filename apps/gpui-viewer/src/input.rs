// Copyright 2022 - 2025 Zed Industries, Inc. Apache-2.0; see LICENSE-GPUI.
// Adapted from gpui 0.2.2 examples/input.rs: single-line editor, Windows shortcuts,
// IME range correction, scrolling and dark theme for the REA inspector.
mod multiline;
use std::ops::Range;

use gpui::{
    actions, div, fill, hsla, point, prelude::*, px, relative, rgb, rgba, size, App, Bounds,
    ClipboardItem, Context, CursorStyle, ElementId, ElementInputHandler, Entity,
    EntityInputHandler, FocusHandle, Focusable, GlobalElementId, KeyBinding, LayoutId, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, Pixels, Point, ShapedLine,
    SharedString, Style, TextRun, UTF16Selection, UnderlineStyle, Window,
};
use unicode_segmentation::*;

actions!(
    text_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        SelectLeft,
        SelectRight,
        SelectAll,
        Home,
        End,
        ShowCharacterPalette,
        Paste,
        Cut,
        Copy,
    ]
);

/// Flash-style character sets: ranges, a leading exclusion, and escaped literals.
#[derive(Default)]
struct Restrict {
    default: bool,
    ranges: Vec<(char, char, bool)>,
}
impl Restrict {
    fn parse(pattern: &str) -> Self {
        let mut rules = Self {
            default: pattern.starts_with('^'),
            ranges: Vec::new(),
        };
        let mut input = pattern.chars().peekable();
        let mut allow = true;
        while let Some(ch) = input.next() {
            if ch == '^' {
                allow = !allow;
                continue;
            }
            let first = if ch == '\\' {
                input.next().unwrap_or(ch)
            } else {
                ch
            };
            let mut last = first;
            if input.peek() == Some(&'-') {
                let mut rest = input.clone();
                rest.next();
                if let Some(end) = rest.next().filter(|c| *c != '^') {
                    last = if end == '\\' {
                        rest.next().unwrap_or(end)
                    } else {
                        end
                    };
                    input = rest;
                }
            }
            rules.ranges.push((first, last, allow));
        }
        rules
    }
    fn accepts(&self, ch: char) -> bool {
        self.ranges
            .iter()
            .rev()
            .find(|(lo, hi, _)| *lo <= ch && ch <= *hi)
            .map_or(self.default, |r| r.2)
    }
}
#[cfg(test)]
#[test]
fn preview_restrict_ranges_and_escapes() {
    let filter = |rules: &str| {
        let set = Restrict::parse(rules);
        "A0Z-^猫_"
            .chars()
            .filter(|c| set.accepts(*c))
            .collect::<String>()
    };
    assert_eq!(filter(r"A-Z\-\^"), "AZ-^");
    assert_eq!(filter("^0-9"), "AZ-^猫_");
    assert_eq!(filter("A-Z^Z"), "A");
}
pub struct TextInput {
    multi: Option<multiline::Layout>,
    restriction: Option<Restrict>,
    focus_handle: FocusHandle,
    pub content: SharedString,
    pub(crate) compact: bool,
    placeholder: SharedString,
    preview: bool,
    password: bool,
    limit: usize,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    last_layout: Option<ShapedLine>,
    last_bounds: Option<Bounds<Pixels>>,
    is_selecting: bool,
}

impl TextInput {
    fn left(&mut self, _: &Left, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), cx);
        } else {
            self.move_to(self.selected_range.start, cx)
        }
    }

    fn right(&mut self, _: &Right, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.selected_range.end), cx);
        } else {
            self.move_to(self.selected_range.end, cx)
        }
    }

    fn select_left(&mut self, _: &SelectLeft, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), cx);
    }

    fn select_right(&mut self, _: &SelectRight, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.cursor_offset()), cx);
    }

    fn select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, cx);
        self.select_to(self.content.len(), cx)
    }

    fn home(&mut self, _: &Home, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.row_edge(false).unwrap_or(0), cx);
    }

    fn end(&mut self, _: &End, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.row_edge(true).unwrap_or(self.content.len()), cx);
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.select_to(self.previous_boundary(self.cursor_offset()), cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.select_to(self.next_boundary(self.cursor_offset()), cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        _window.focus(&self.focus_handle);
        if self.preview {
            cx.stop_propagation();
        }
        self.is_selecting = true;

        if event.modifiers.shift {
            self.select_to(self.index_for_mouse_position(event.position), cx);
        } else {
            self.move_to(self.index_for_mouse_position(event.position), cx)
        }
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _window: &mut Window, _: &mut Context<Self>) {
        self.is_selecting = false;
    }

    fn on_mouse_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.is_selecting {
            self.select_to(self.index_for_mouse_position(event.position), cx);
        }
    }

    fn show_character_palette(
        &mut self,
        _: &ShowCharacterPalette,
        window: &mut Window,
        _: &mut Context<Self>,
    ) {
        window.show_character_palette();
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            if self.multi.is_some() {
                self.replace_text_in_range(None, &text, window, cx);
            } else {
                self.replace_text_in_range(None, &text.replace("\n", " "), window, cx);
            }
        }
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if self.password {
            return;
        }
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }
    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if self.password {
            return;
        }
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.replace_text_in_range(None, "", window, cx)
        }
    }

    fn move_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        if let Some(l) = &mut self.multi {
            l.preferred = None;
        }
        self.selection_reversed = false;
        self.selected_range = offset..offset;
        cx.notify()
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.content.is_empty() {
            return 0;
        }

        if let (Some(layout), Some(bounds)) = (&self.multi, self.last_bounds) {
            return if layout.matches(&self.content) {
                layout.at(position, bounds)
            } else {
                self.cursor_offset()
            };
        }
        let (Some(bounds), Some(line)) = (self.last_bounds.as_ref(), self.last_layout.as_ref())
        else {
            return 0;
        };
        if position.y < bounds.top() {
            return 0;
        }
        if position.y > bounds.bottom() {
            return self.content.len();
        }
        self.source_index(line.closest_index_for_x(position.x - bounds.left()))
    }

    fn select_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        if let Some(l) = &mut self.multi {
            l.preferred = None;
        }
        if self.selection_reversed {
            self.selected_range.start = offset
        } else {
            self.selected_range.end = offset
        };
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        cx.notify()
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;

        for ch in self.content.chars() {
            if utf16_count >= offset {
                break;
            }
            utf16_count += ch.len_utf16();
            utf8_offset += ch.len_utf8();
        }

        utf8_offset
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16_offset = 0;
        let mut utf8_count = 0;

        for ch in self.content.chars() {
            if utf8_count >= offset {
                break;
            }
            utf8_count += ch.len_utf8();
            utf16_offset += ch.len_utf16();
        }

        utf16_offset
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }

    pub fn new(placeholder: &'static str, cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            content: "".into(),
            placeholder: placeholder.into(),
            preview: false,
            compact: false,
            password: false,
            limit: 0,
            restriction: None,
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            last_layout: None,
            last_bounds: None,
            is_selecting: false,
            multi: None,
        }
    }
    pub fn preview_field(
        prompt: String,
        text: String,
        password: bool,
        limit: usize,
        restrict: &str,
        multiline: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut field = Self::new("", cx);
        field.placeholder = prompt.into();
        field.password = password;
        if multiline && !password {
            field.multi = Some(Default::default());
        }
        field.limit = limit;
        field.preview = true;
        field.restriction = (!restrict.is_empty()).then(|| Restrict::parse(restrict));
        let initial = field.fit(0..0, &text);
        field.set(initial, cx);
        field.selected_range = 0..0;
        field
    }
    fn fit(&self, range: Range<usize>, value: &str) -> String {
        let mut value = value.to_owned();
        if self.multi.is_some() {
            value = value.replace("\r\n", "\n").replace('\r', "\n");
            value.retain(|ch| ch != '\t');
        } else if self.preview {
            value.retain(|ch| !matches!(ch, '\n' | '\r' | '\t'));
        }
        if let Some(set) = &self.restriction {
            value.retain(|ch| set.accepts(ch));
        }
        if self.limit > 0 {
            let used = self.content[..range.start].graphemes(true).count()
                + self.content[range.end..].graphemes(true).count();
            if let Some((end, _)) = value
                .grapheme_indices(true)
                .nth(self.limit.saturating_sub(used))
            {
                value.truncate(end);
            }
        }
        value
    }
    pub fn display_text(&self) -> String {
        if self.password {
            "•".repeat(self.content.graphemes(true).count())
        } else {
            self.content.to_string()
        }
    }
    // Layout offsets address the masked string; editor selections address the original UTF-8 bytes.
    fn display_index(&self, offset: usize) -> usize {
        if self.password {
            self.content[..offset].graphemes(true).count() * '•'.len_utf8()
        } else {
            offset
        }
    }
    fn source_index(&self, offset: usize) -> usize {
        if self.password {
            self.content
                .grapheme_indices(true)
                .nth(offset / '•'.len_utf8())
                .map_or(self.content.len(), |(i, _)| i)
        } else {
            offset.min(self.content.len())
        }
    }
    fn display_range(&self, range: &Range<usize>) -> Range<usize> {
        self.display_index(range.start)..self.display_index(range.end)
    }
    #[cfg(test)]
    pub(crate) fn test_selection(&self) -> Range<usize> {
        self.selected_range.clone()
    }
    pub(crate) fn composing(&self) -> bool {
        self.marked_range.is_some()
    }
    pub fn set(&mut self, text: String, cx: &mut Context<Self>) {
        self.content = text.into();
        self.selected_range = 0..self.content.len();
        cx.notify();
        self.selection_reversed = false;
        self.marked_range = None;
        self.last_layout = None;
        self.last_bounds = None;
        self.is_selecting = false;
    }
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        if self.password {
            Some("•".repeat(self.content[range].encode_utf16().count()))
        } else {
            Some(self.content[range].to_string())
        }
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(range) = self.marked_range.clone() {
            let text = self.content[range].to_string();
            self.replace_text_in_range(None, &text, window, cx);
        }
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        if let Some(l) = &mut self.multi {
            l.preferred = None;
        }
        let fitted = self.fit(range.clone(), new_text);
        if self.preview && self.marked_range.is_none() && !new_text.is_empty() && fitted.is_empty()
        {
            return;
        }
        let new_text = fitted.as_str();
        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..])
                .into();
        self.selected_range = range.start + new_text.len()..range.start + new_text.len();
        self.marked_range.take();
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        // Keep IME preedit unrestricted until the composition is committed.
        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..])
                .into();
        if !new_text.is_empty() {
            self.marked_range = Some(range.start..range.start + new_text.len());
        } else {
            self.marked_range = None;
        }
        self.selected_range = new_selected_range_utf16
            .as_ref()
            .map(|selection| {
                let base = self.offset_to_utf16(range.start);
                let len = new_text.encode_utf16().count();
                self.range_from_utf16(
                    &(base + selection.start.min(len)..base + selection.end.min(len)),
                )
            })
            .unwrap_or_else(|| range.start + new_text.len()..range.start + new_text.len());

        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.range_from_utf16(&range_utf16);
        if let Some(layout) = &self.multi {
            return layout.caret_bounds(bounds, range);
        }
        let last_layout = self.last_layout.as_ref()?;
        Some(Bounds::from_corners(
            point(
                bounds.left() + last_layout.x_for_index(self.display_index(range.start)),
                bounds.top(),
            ),
            point(
                bounds.left() + last_layout.x_for_index(self.display_index(range.end)),
                bounds.bottom(),
            ),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: gpui::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        if let Some(layout) = &self.multi {
            return Some(self.offset_to_utf16(layout.at(point, self.last_bounds?)));
        }
        let line_point = self.last_bounds?.localize(&point)?;
        let last_layout = self.last_layout.as_ref()?;

        if self.password || last_layout.text != self.content {
            return None;
        }
        let utf8_index = last_layout.index_for_x(line_point.x)?;
        Some(self.offset_to_utf16(utf8_index))
    }
}

struct TextElement {
    input: Entity<TextInput>,
}

struct PrepaintState {
    multi: Option<multiline::Layout>,
    line: Option<ShapedLine>,
    cursor: Option<PaintQuad>,
    selection: Option<PaintQuad>,
}

impl IntoElement for TextElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = if self.input.read(cx).multi.is_some() {
            relative(1.).into()
        } else {
            window.line_height().into()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let input = self.input.read(cx);
        if input.multi.is_some() {
            return PrepaintState {
                multi: Some(multiline::Layout::build(input, bounds, window)),
                line: None,
                cursor: None,
                selection: None,
            };
        }
        let content: SharedString = if input.password {
            input.display_text().into()
        } else {
            input.content.clone()
        };
        let selected_range = input.display_range(&input.selected_range);
        let cursor = input.display_index(input.cursor_offset());
        let style = window.text_style();

        let (display_text, text_color) = if content.is_empty() {
            (input.placeholder.clone(), hsla(0., 0., 0.7, 1.))
        } else {
            (content, style.color)
        };

        let run = TextRun {
            len: display_text.len(),
            font: style.font(),
            color: text_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let runs = if let Some(marked_range) = input
            .marked_range
            .as_ref()
            .map(|range| input.display_range(range))
        {
            vec![
                TextRun {
                    len: marked_range.start,
                    ..run.clone()
                },
                TextRun {
                    len: marked_range.end - marked_range.start,
                    underline: Some(UnderlineStyle {
                        color: Some(run.color),
                        thickness: px(1.0),
                        wavy: false,
                    }),
                    ..run.clone()
                },
                TextRun {
                    len: display_text.len() - marked_range.end,
                    ..run
                },
            ]
            .into_iter()
            .filter(|run| run.len > 0)
            .collect()
        } else {
            vec![run]
        };

        let font_size = style.font_size.to_pixels(window.rem_size());
        let line = window
            .text_system()
            .shape_line(display_text, font_size, &runs, None);

        let cursor_pos = line.x_for_index(cursor);
        let mut bounds = bounds;
        bounds.origin.x -= (cursor_pos - bounds.size.width + px(3.)).max(px(0.));
        let (selection, cursor) = if selected_range.is_empty() {
            (
                None,
                Some(fill(
                    Bounds::new(
                        point(bounds.left() + cursor_pos, bounds.top()),
                        size(px(2.), bounds.bottom() - bounds.top()),
                    ),
                    rgb(0x75dbfc),
                )),
            )
        } else {
            (
                Some(fill(
                    Bounds::from_corners(
                        point(
                            bounds.left() + line.x_for_index(selected_range.start),
                            bounds.top(),
                        ),
                        point(
                            bounds.left() + line.x_for_index(selected_range.end),
                            bounds.bottom(),
                        ),
                    ),
                    rgba(0x408be080),
                )),
                None,
            )
        };
        PrepaintState {
            multi: None,
            line: Some(line),
            cursor,
            selection,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let input = self.input.read(cx);
        let focus_handle = input.focus_handle.clone();
        if let Some(layout) = prepaint.multi.take() {
            window.handle_input(
                &focus_handle,
                ElementInputHandler::new(bounds, self.input.clone()),
                cx,
            );
            self.input.update(cx, |field, cx| {
                layout.draw(field, bounds, window, cx);
                field.last_bounds = Some(bounds);
                field.multi = Some(layout);
            });
            return;
        }
        let mut bounds = bounds;
        if let Some(line) = &prepaint.line {
            bounds.origin.x -= (line.x_for_index(input.display_index(input.cursor_offset()))
                - bounds.size.width
                + px(3.))
            .max(px(0.));
        }
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        if let Some(selection) = prepaint.selection.take() {
            window.paint_quad(selection)
        }
        let line = prepaint.line.take().unwrap();
        line.paint(bounds.origin, window.line_height(), window, cx)
            .unwrap();

        if focus_handle.is_focused(window) {
            if let Some(cursor) = prepaint.cursor.take() {
                window.paint_quad(cursor);
            }
        }

        self.input.update(cx, |input, _cx| {
            input.last_layout = Some(line);
            input.last_bounds = Some(bounds);
        });
    }
}

impl Render for TextInput {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .key_context("TextInput")
            .when(self.multi.is_some(), |d| {
                d.h_full()
                    .on_key_down(cx.listener(Self::vertical_key))
                    .on_scroll_wheel(cx.listener(Self::scroll_text))
            })
            .track_focus(&self.focus_handle(cx))
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::show_character_palette))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .overflow_hidden()
            .w_full()
            .text_color(rgb(0xeaeaf1))
            .rounded(px(5.))
            .border_1()
            .border_color(rgb(0x505462))
            .focus(|s| s.border_color(rgb(0xb4acff)))
            .bg(rgb(0x16171c))
            .line_height(px(22.))
            .text_size(px(14.))
            .when(self.compact, |d| {
                d.rounded(px(2.)).text_size(px(12.)).line_height(px(16.))
            })
            .child(
                div()
                    .h(px(22. + 4. * 2.))
                    .when(self.multi.is_some(), |d| d.h_full())
                    .w_full()
                    .p(px(4.))
                    .when(self.compact, |d| d.h(px(16.)).py_0().px(px(2.)))
                    .bg(rgb(0x16171c))
                    .relative()
                    .when(self.multi.is_none(), |d| {
                        d.child(crate::desktop::official::surface("input", false))
                    })
                    .child(TextElement { input: cx.entity() }),
            )
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

pub fn bind(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, Some("TextInput")),
        KeyBinding::new("delete", Delete, Some("TextInput")),
        KeyBinding::new("left", Left, Some("TextInput")),
        KeyBinding::new("right", Right, Some("TextInput")),
        KeyBinding::new("shift-left", SelectLeft, Some("TextInput")),
        KeyBinding::new("shift-right", SelectRight, Some("TextInput")),
        KeyBinding::new("ctrl-a", SelectAll, Some("TextInput")),
        KeyBinding::new("ctrl-v", Paste, Some("TextInput")),
        KeyBinding::new("ctrl-c", Copy, Some("TextInput")),
        KeyBinding::new("ctrl-x", Cut, Some("TextInput")),
        KeyBinding::new("home", Home, Some("TextInput")),
        KeyBinding::new("end", End, Some("TextInput")),
        KeyBinding::new("ctrl-cmd-space", ShowCharacterPalette, Some("TextInput")),
    ]);
}
