//! A tall list of rows with folders, drawn only where it can be seen, with
//! the keyboard behaviour of Qt's tree views: the list is one stop for Tab,
//! a click gives it the focus, and while it has the focus the arrows move
//! the current row (with Shift, they extend the selection), Left and Right
//! close and open folders (or go to the parent and into the folder), Page
//! Up, Page Down, Home and End jump, Ctrl+A selects everything, and Enter
//! and Space act on the current row.
//!
//! The widget keeps no selection of its own: the caller says which rows are
//! selected and which is current, and gets back what the user asked for, as
//! [`TreeEvent`]s, to apply however it models the tree.  Rows are made on
//! demand by a closure, so a hundred thousand rows cost only the ones in view.

use super::keys;
use egui::text::{LayoutJob, TextWrapping};
use egui::{Color32, Event, FontId, Galley, Key, Rect, Response, Sense, Stroke, TextStyle, Ui, pos2, vec2};
use std::sync::Arc;

/// What to draw for one row.
#[derive(Clone, Debug, Default)]
pub struct TreeRow {
    /// How deep the row sits: 0 is the top level.
    pub depth: usize,
    pub label: String,
    /// `Some(open)` for a folder (a row with children).
    pub folder: Option<bool>,
    /// Weak text in a column before the right edge (a kind).  It is left out
    /// of a row whose label needs the room.
    pub kind: String,
    /// Weak text in a column before the size (a mesh's triangles).  It is
    /// left out after the kind when the label needs still more room.
    pub detail: String,
    /// Weak text at the right edge: bytes, or empty when not known.  The
    /// column takes no room while no row in view has one.
    pub size: String,
    /// `Some(checked)` draws a check box before the picture and label (a
    /// node shown or hidden); clicking it sends [`TreeEvent::Check`]
    /// instead of picking the row.
    pub check: Option<bool>,
    /// Drawn weaker, for things that hold nothing (markers).
    pub dim: bool,
    pub selected: bool,
    /// A small picture drawn before the label (a texture, a frame), fitted
    /// into a square of the row's height, keeping its shape.  `None` draws
    /// no square, so rows without one keep their labels where they were.
    pub thumb: Option<(egui::TextureId, egui::Vec2)>,
}

/// What the user did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeEvent {
    /// A click or a key chose `row`; `extend` means Shift was held (extend
    /// the selection from its anchor) and `toggle` that Ctrl was (add or
    /// remove the row).
    Pick { row: usize, extend: bool, toggle: bool },
    /// A folder's arrow was clicked, or Left or Right asked to close or
    /// open it.
    SetOpen { row: usize, open: bool },
    /// Left on a row that isn't an open folder: go to the folder it is in.
    GoToParent(usize),
    /// A double click, or Enter or Space.
    Activate(usize),
    /// Ctrl+A.
    SelectAll,
    /// A right click.
    Context(usize),
    /// The row's check box was clicked: it asks to become `checked`.
    Check { row: usize, checked: bool },
}

/// What [`tree`] returns.
pub struct TreeOutput {
    pub events: Vec<TreeEvent>,
    /// A drag began on this row (for starting a drag out of the window).
    pub drag_started: Option<usize>,
    /// The list's own response.
    pub response: Response,
    /// Whether the list has the keyboard focus (as egui's memory has it,
    /// whether or not the window itself is the active one).
    pub focused: bool,
    /// The rows between these indices (first inclusive, last exclusive) were
    /// drawn, so the caller can tell what is in view.
    pub visible: std::ops::Range<usize>,
    /// The row under the pointer, if any.
    pub hovered: Option<usize>,
}

/// Width of the folder arrow's column and of one level of indentation.
const ARROW: f32 = 16.0;
const INDENT: f32 = 16.0;

/// Space between a row's label and the columns after it.
const LABEL_GAP: f32 = 12.0;

/// Which of a row's columns fit beside its label, as (kind, detail), given
/// their widths and the room from the label's start to the size column.  A
/// row's name says the most about it, so the label gets what it needs, up to
/// 60% of the room, and the kind and then the detail give way.
pub(super) fn columns_that_fit(room: f32, label: f32, kind: f32, detail: f32) -> (bool, bool) {
    let need = label.min(room * 0.6) + LABEL_GAP;
    if need + kind + detail <= room { (true, true) } else { (false, need + detail <= room) }
}

/// `text` on one line, ending in an ellipsis when it is wider than `width`.
fn elided(painter: &egui::Painter, text: &str, font: &FontId, color: Color32, width: f32) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_string(), font.clone(), color);
    job.wrap = TextWrapping::truncate_at_width(width.max(0.0));
    painter.layout_job(job)
}

/// Draws `count` rows made by `row`, scrolling to `scroll_to` first when
/// given.  `cursor` is the current row, which keys move from and which gets
/// the focus ring.  `id_salt` tells this list from the others in the window.
pub fn tree(
    ui: &mut Ui,
    id_salt: impl egui::AsIdSalt,
    count: usize,
    cursor: Option<usize>,
    scroll_to: Option<usize>,
    mut row: impl FnMut(usize) -> TreeRow,
) -> TreeOutput {
    let id = ui.make_persistent_id(id_salt);
    let palette = crate::style::palette(ui.ctx());
    let row_h = (ui.text_style_height(&TextStyle::Body) + 6.0).max(20.0);
    let mut events = Vec::new();
    let mut drag_started = None;
    let mut hovered = None;
    let area = ui.available_rect_before_wrap();
    let page = ((area.height() / row_h) as isize - 1).max(1);

    // The list as one stop for Tab.  It is registered before its rows, so a
    // click on a row (which gives the list the focus, below) isn't taken for
    // a click elsewhere, which would take the focus away again.
    let response = ui.interact(area, id, Sense::focusable_noninteractive());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, "Contents"));

    // 1. The keys, taken from the frame's input while the list has the focus.
    let focused = ui.memory(|m| m.has_focus(id));
    if focused {
        keys::lock_arrows(ui, id);
        let current = cursor.filter(|&c| c < count);
        let current_row = current.map(&mut row);
        let to = |delta: isize, extend: bool| TreeEvent::Pick {
            row: current.map_or(if delta >= 0 { 0 } else { count.saturating_sub(1) }, |c| {
                (c as isize).saturating_add(delta).clamp(0, count.saturating_sub(1) as isize) as usize
            }),
            extend,
            toggle: false,
        };
        let mut moved = false;
        ui.input_mut(|i| {
            i.events.retain(|e| {
                let Event::Key { key, pressed: true, modifiers, .. } = e else { return true };
                if count == 0 || modifiers.alt || (modifiers.command && (*key != Key::A || modifiers.shift)) {
                    return true;
                }
                let extend = modifiers.shift;
                let event = match key {
                    Key::ArrowDown => to(1, extend),
                    Key::ArrowUp => to(-1, extend),
                    Key::PageDown => to(page, extend),
                    Key::PageUp => to(-page, extend),
                    Key::Home => TreeEvent::Pick { row: 0, extend, toggle: false },
                    Key::End => TreeEvent::Pick { row: count - 1, extend, toggle: false },
                    Key::ArrowRight => match (current, current_row.as_ref().and_then(|r| r.folder)) {
                        (Some(c), Some(false)) => TreeEvent::SetOpen { row: c, open: true },
                        (Some(c), Some(true)) if c + 1 < count => TreeEvent::Pick { row: c + 1, extend, toggle: false },
                        _ => return true,
                    },
                    Key::ArrowLeft => match (current, current_row.as_ref().and_then(|r| r.folder)) {
                        (Some(c), Some(true)) => TreeEvent::SetOpen { row: c, open: false },
                        (Some(c), _) => TreeEvent::GoToParent(c),
                        _ => return true,
                    },
                    Key::Enter | Key::Space => match current {
                        Some(c) => match (key, current_row.as_ref().and_then(|r| r.folder)) {
                            (Key::Space, Some(open)) => TreeEvent::SetOpen { row: c, open: !open },
                            _ => TreeEvent::Activate(c),
                        },
                        None => return true,
                    },
                    Key::A if modifiers.command => TreeEvent::SelectAll,
                    _ => return true,
                };
                moved |= matches!(event, TreeEvent::Pick { .. } | TreeEvent::GoToParent(_));
                events.push(event);
                false
            });
        });
        if moved {
            ui.ctx().request_repaint();
        }
    }

    // 2. The rows in view.
    let mut shown = 0..0;
    let outer =
        egui::ScrollArea::vertical().id_salt(id).auto_shrink([false, false]).show_viewport(ui, |ui, viewport| {
            let width = ui.available_width();
            let (content, _) = ui.allocate_exact_size(vec2(width, count as f32 * row_h), Sense::hover());
            let row_rect =
                |i: usize| Rect::from_min_size(content.min + vec2(0.0, i as f32 * row_h), vec2(width, row_h));
            if let Some(i) = scroll_to.filter(|&i| i < count) {
                ui.scroll_to_rect(row_rect(i), None);
            }
            let first = ((viewport.min.y / row_h).floor().max(0.0) as usize).min(count);
            let last = (((viewport.max.y / row_h).ceil().max(0.0) as usize) + 1).min(count);
            shown = first..last;
            let font: FontId = TextStyle::Body.resolve(ui.style());
            let painter = ui.painter_at(ui.clip_rect());
            let rows: Vec<TreeRow> = (first..last).map(&mut row).collect();
            let weak_width = |text: &str| {
                if text.is_empty() {
                    0.0
                } else {
                    painter.layout_no_wrap(text.to_string(), font.clone(), egui::Color32::WHITE).size().x
                }
            };
            // The size column is at least as wide as "000 kB", so it stays
            // put while scrolling, and wider when a size in view needs it;
            // the detail column keeps its usual width only while some row
            // in view has a detail.
            let widest = rows.iter().map(|r| weak_width(&r.size)).fold(0.0, f32::max);
            let size_w = if widest > 0.0 { widest.max(weak_width("000 kB")) } else { 0.0 };
            let detail_min = if rows.iter().any(|r| !r.detail.is_empty()) { 84.0 } else { 0.0 };
            for (i, r) in (first..last).zip(rows) {
                let rect = row_rect(i);
                let response = ui.interact(rect, id.with(i), Sense::click_and_drag());
                let mods = ui.input(|i| i.modifiers);
                if response.clicked() || response.drag_started() {
                    ui.memory_mut(|m| m.request_focus(id));
                }
                // The arrow's column opens and closes a folder; elsewhere the
                // row is picked.
                let arrow = Rect::from_min_size(
                    pos2(rect.left() + 4.0 + r.depth as f32 * INDENT, rect.top()),
                    vec2(ARROW, row_h),
                );
                let on_arrow = response.interact_pointer_pos().is_some_and(|p| arrow.contains(p));
                let check_side = (row_h - 6.0).min(ui.spacing().icon_width);
                let check = r.check.map(|on| {
                    let at = Rect::from_min_size(
                        pos2(arrow.right() + 2.0, rect.center().y - check_side / 2.0),
                        vec2(check_side, check_side),
                    );
                    (on, at)
                });
                let on_check = check
                    .is_some_and(|(_, at)| response.interact_pointer_pos().is_some_and(|p| at.expand(2.0).contains(p)));
                if response.clicked() {
                    match (r.folder, check) {
                        (Some(open), _) if on_arrow => events.push(TreeEvent::SetOpen { row: i, open: !open }),
                        (_, Some((on, _))) if on_check => events.push(TreeEvent::Check { row: i, checked: !on }),
                        _ => events.push(TreeEvent::Pick { row: i, extend: mods.shift, toggle: mods.command }),
                    }
                }
                if response.double_clicked() && !on_arrow && !on_check {
                    events.push(TreeEvent::Activate(i));
                }
                if response.secondary_clicked() {
                    events.push(TreeEvent::Context(i));
                }
                if response.drag_started() && !on_arrow && !on_check {
                    drag_started = Some(i);
                }
                if response.hovered() {
                    hovered = Some(i);
                }

                // Draw: background, arrow, check box, picture, label, kind,
                // detail, size.
                let (bg, fg) = if r.selected {
                    (Some(palette.highlight), palette.highlighted_text)
                } else if response.hovered() {
                    (Some(palette.hover_fill.gamma_multiply(0.45)), palette.view_text)
                } else {
                    (None, if r.dim { palette.view_text.gamma_multiply(0.55) } else { palette.view_text })
                };
                if let Some(bg) = bg {
                    painter.rect_filled(rect, 0.0, bg);
                }
                let weak = fg.gamma_multiply(0.65);
                if let Some(open) = r.folder {
                    super::paint_arrow(ui, arrow, fg, if open { 0.0 } else { -std::f32::consts::FRAC_PI_2 });
                }
                let mut text_x = arrow.right() + 2.0;
                if let Some((on, at)) = check {
                    let hovered = response.hover_pos().is_some_and(|p| at.expand(2.0).contains(p));
                    let pressed = on_check && response.is_pointer_button_down_on();
                    super::paint_indicator(&painter, &palette, at, on, false, pressed, hovered);
                    text_x = at.right() + 4.0;
                }
                if let Some((texture, size)) = r.thumb {
                    let side = row_h - 4.0;
                    let scale = side / size.x.max(size.y).max(1.0);
                    let fitted = vec2(size.x * scale, size.y * scale);
                    let square = Rect::from_min_size(pos2(text_x, rect.top() + 2.0), vec2(side, side));
                    let at = Rect::from_center_size(square.center(), fitted);
                    painter.image(
                        texture,
                        at,
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                    text_x += side + 4.0;
                }
                // The detail and kind columns are at least their usual width
                // and grow to fit longer text (a mesh's "48,004 triangles"),
                // up to half the row between them.  Where that leaves too
                // little for the label, the row goes without them.
                let edge = rect.right() - 8.0;
                let right = if size_w > 0.0 { edge - size_w - 10.0 } else { edge };
                let room = (right - text_x) * 0.5;
                let detail_full = weak_width(&r.detail);
                let detail_w = detail_full.clamp(detail_min, room.max(detail_min));
                let kind_full = weak_width(&r.kind);
                let kind_w = kind_full.clamp(64.0, (room - detail_w).max(64.0));
                let label_full = weak_width(&r.label);
                // A column this row has nothing for takes no room from its
                // label, except that the kind stays left of the details.
                let has_kind = !r.kind.is_empty();
                let kind_room = if has_kind { kind_w } else { 0.0 };
                let detail_room = if has_kind || !r.detail.is_empty() { detail_w } else { 0.0 };
                let (kind_fits, detail_fits) = columns_that_fit(right - text_x, label_full, kind_room, detail_room);
                let show_kind = has_kind && kind_fits;
                let show_detail = !r.detail.is_empty() && detail_fits;
                let taken = match (show_kind, show_detail) {
                    (true, _) => kind_w + detail_w + LABEL_GAP,
                    (false, true) => detail_w + LABEL_GAP,
                    (false, false) => 0.0,
                };
                let middle = |galley: &Galley| rect.center().y - galley.size().y / 2.0;
                let label = elided(&painter, &r.label, &font, fg, right - taken - text_x);
                let shortened = label.elided;
                painter.galley(pos2(text_x, middle(&label)), label, fg);
                // Right-aligned in its column, shortened when it doesn't fit.
                let column = |text: &str, end: f32, width: f32| {
                    let galley = elided(&painter, text, &font, weak, width + 0.5);
                    painter.galley(pos2(end - galley.size().x, middle(&galley)), galley, weak);
                };
                if show_kind {
                    column(&r.kind, right - detail_w - 6.0, kind_w);
                }
                if show_detail {
                    column(&r.detail, right, detail_w);
                }
                if !r.size.is_empty() {
                    column(&r.size, edge, size_w);
                }
                // Whatever the row had no room for is in its tooltip.
                if shortened || (has_kind && !show_kind) || (!r.detail.is_empty() && !show_detail) {
                    let facts: Vec<&str> = [&r.kind, &r.detail, &r.size]
                        .into_iter()
                        .map(String::as_str)
                        .filter(|t| !t.is_empty())
                        .collect();
                    let text =
                        if facts.is_empty() { r.label.clone() } else { format!("{}\n{}", r.label, facts.join(", ")) };
                    response.on_hover_text(text);
                }
                if focused && cursor == Some(i) {
                    painter.rect_stroke(
                        rect.shrink(0.5),
                        0.0,
                        Stroke::new(1.0, palette.focus),
                        egui::StrokeKind::Inside,
                    );
                }
            }
        });

    let _ = outer;
    TreeOutput { events, drag_started, response, focused, visible: shown, hovered }
}
