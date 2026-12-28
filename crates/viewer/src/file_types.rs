//! Settings > File Types, a window of its own beside the viewer's: which
//! formats get Slerp's thumbnails in the file manager and open in Slerp by
//! default.  Each category is a tab, down the left side since there are too
//! many for a row, with switches for the whole category and for each format
//! in it, a search box whose matches the tabs count, what makes each
//! format's thumbnails and opens it on this system now, and the notes the
//! association manager has for it (KDE's own plugins winning in Dolphin,
//! Windows' protected defaults).  Changes take effect with Apply, through
//! `slerp_associate`, as `slerp associate` does them.

use egui::mutex::Mutex;
use slerp_associate::{Context, Report, Status};
use slerp_core::choices::Choices;
use slerp_core::formats::{Category, FORMATS, Format};
use slerp_theme::widgets;
use std::sync::Arc;

/// The space around a tab's name and count: the padding at each end, the
/// gap between them, the scroll bar's width and the panel's margins.
const TAB_PADDING: f32 = 2.0 * 8.0 + 16.0 + 12.0 + 2.0 * 8.0;

/// The usual widths of a format's columns: its name, the two switches, what
/// makes its thumbnails and what opens it.
const COLUMNS: [f32; 5] = [380.0, 130.0, 170.0, 250.0, 180.0];

/// How far a narrower window may shrink the columns of text, as a share of
/// their usual widths.
const NARROWEST_TEXT: f32 = 0.6;

/// The page, held by the viewer, which keeps its window open, and by the
/// window, whose frames run apart from the viewer's.
pub type Page = Arc<Mutex<FileTypes>>;

/// The page's window, as egui knows it.
pub fn window_id() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("file-types")
}

/// Asks egui to keep the page's window open, as the viewer must in each of
/// its frames.  Returns false once the window has been closed.
pub fn show(page: &Page, ctx: &egui::Context) -> bool {
    if page.lock().closed {
        return false;
    }
    let builder = egui::ViewportBuilder::default()
        .with_title("File Types — Slerp")
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size([720.0, 420.0]);
    let page = page.clone();
    ctx.show_viewport_deferred(window_id(), builder, move |ui, _| page.lock().ui(ui));
    true
}

/// Brings the open window to the front.
pub fn raise(ctx: &egui::Context) {
    ctx.send_viewport_cmd_to(window_id(), egui::ViewportCommand::Focus);
}

pub struct FileTypes {
    ctx: Option<Context>,
    /// The choices as saved.
    saved: Choices,
    /// The choices being edited.
    edit: Choices,
    /// What handles each format now, read when the page opens and after
    /// each Apply.
    statuses: Vec<Status>,
    pub search: String,
    /// The category whose tab is open.
    category: Category,
    /// The outcome of the last Apply or Undo, and whether it failed.
    message: Option<(String, bool)>,
    /// Puts the keyboard in the search box on the first frame.
    focus_search: bool,
    /// The window has been closed; the viewer lets go of it in its next
    /// frame.
    closed: bool,
}

/// The widths of a row's first four columns, for a row `width` wide without
/// the gaps between them.  The last column takes what they leave.
fn column_widths(width: f32) -> [f32; 4] {
    let [name, thumbnails, default, thumbnails_by, opens_with] = COLUMNS;
    let text = (width - thumbnails - default) / (name + thumbnails_by + opens_with);
    let text = text.clamp(NARROWEST_TEXT, 1.0);
    [name * text, thumbnails, default, thumbnails_by * text]
}

impl FileTypes {
    pub fn open() -> Page {
        let ctx = Context::system();
        let saved = ctx.as_ref().map(Context::load_choices).unwrap_or_default();
        let statuses = ctx.as_ref().map(|c| slerp_associate::status(c, &saved)).unwrap_or_default();
        let message = ctx.as_ref().err().map(|e| (format!("Can't change file types here: {e}"), true));
        Arc::new(Mutex::new(FileTypes {
            ctx: ctx.ok(),
            edit: saved.clone(),
            saved,
            statuses,
            search: String::new(),
            category: Category::ALL[0],
            message,
            focus_search: true,
            closed: false,
        }))
    }

    fn status(&self, f: &Format) -> Option<&Status> {
        self.statuses.iter().find(|s| s.format.id == f.id)
    }

    fn matches(&self, f: &Format) -> bool {
        let q = self.search.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        let q = q.trim_start_matches('.');
        f.name.to_lowercase().contains(q)
            || f.id.contains(q)
            || f.category.name().to_lowercase().contains(q)
            || f.extensions().iter().any(|e| e.contains(q))
            || f.mime_names().any(|m| m.contains(q))
    }

    /// Fills the window: the search and what the switches mean along the
    /// top, the buttons along the bottom, the tabs down the left and the
    /// open tab's formats in the rest, which panels fit to the window's size.
    fn ui(&mut self, ui: &mut egui::Ui) {
        let p = slerp_theme::palette(ui.ctx());
        let weak = p.inactive_text;
        let frame = egui::Frame::central_panel(ui.style());

        // 1. Search and what the switches mean.
        egui::Panel::top("file-types-search").frame(frame).show_separator_line(false).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Search:");
                let field =
                    ui.add(widgets::text_field(ui.ctx(), &mut self.search).hint_text("Name, extension or MIME type"));
                if std::mem::take(&mut self.focus_search) {
                    field.request_focus();
                }
            });
            ui.label(
                egui::RichText::new(
                    "Thumbnails: Slerp draws the file manager's previews of the format.  Open by default: Slerp opens \
                     the format when you double-click it (otherwise Slerp is only offered in \"Open with\").",
                )
                .color(weak),
            );
            for limit in slerp_associate::limits() {
                ui.label(egui::RichText::new(*limit).color(weak).small());
            }
        });

        // 2. The buttons and the last outcome.  Esc closes the window too,
        //    as it does Qt's dialogs.
        let mut close = ui.input(|i| i.viewport().close_requested())
            || ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        egui::Panel::bottom("file-types-buttons").frame(frame).show(ui, |ui| {
            ui.horizontal(|ui| {
                let changed = self.edit != self.saved;
                if ui.add_enabled(changed && self.ctx.is_some(), egui::Button::new("Apply")).clicked() {
                    self.apply();
                }
                if ui
                    .add_enabled(self.edit != Choices::default(), egui::Button::new("Restore Defaults"))
                    .on_hover_text("Slerp's own choice for every format; Apply makes it take effect")
                    .clicked()
                {
                    self.edit = Choices::default();
                }
                if ui
                    .add_enabled(self.ctx.is_some(), egui::Button::new("Undo Slerp's Changes"))
                    .on_hover_text(
                        "Puts back everything Slerp changed outside its own settings, other apps' defaults \
                         included (slerp associate --reset)",
                    )
                    .clicked()
                {
                    self.reset();
                }
                if ui.button("Close").clicked() {
                    close = true;
                }
                if changed {
                    ui.label(egui::RichText::new("Not applied yet").color(weak));
                }
            });
            if let Some((text, error)) = &self.message {
                let color = if *error { p.negative } else { weak };
                ui.label(egui::RichText::new(text).color(color));
            }
        });
        if close {
            self.closed = true;
            ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
        }

        // 3. A tab for each category down the left, counting the formats the
        //    search matches, and the open tab's formats beside them.  When
        //    the search leaves the open tab empty, the first tab with matches
        //    opens instead.  Ctrl+Page Up and Ctrl+Page Down (Command on a Mac) step
        //    through the tabs, as in other tabbed windows.
        let counts: Vec<(Category, usize)> = Category::ALL
            .into_iter()
            .map(|c| (c, FORMATS.iter().filter(|f| f.category == c && self.matches(f)).count()))
            .collect();
        let with_matches: Vec<Category> = counts.iter().filter(|(_, n)| *n > 0).map(|(c, _)| *c).collect();
        if !with_matches.is_empty() && !with_matches.contains(&self.category) {
            self.category = with_matches[0];
        }
        let (back, forward) = ui.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::PageUp),
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::PageDown),
            )
        });
        if let Some(at) = with_matches.iter().position(|c| *c == self.category) {
            let n = with_matches.len();
            if back {
                self.category = with_matches[(at + n - 1) % n];
            } else if forward {
                self.category = with_matches[(at + 1) % n];
            }
        }
        // The tab column is as wide as the longest name and count, so no
        // name runs into its count whatever the font.
        let font = egui::TextStyle::Body.resolve(ui.style());
        let text_width = |text: String| ui.painter().layout_no_wrap(text, font.clone(), weak).size().x;
        let name = Category::ALL.into_iter().map(|c| text_width(c.name().to_string())).fold(0.0, f32::max);
        let count = text_width(FORMATS.len().to_string());
        egui::Panel::left("file-types-tabs")
            .frame(frame)
            .resizable(false)
            .exact_size(name + count + TAB_PADDING)
            .show(ui, |ui| self.tabs_ui(ui, &counts));
        egui::CentralPanel::default_margins().show(ui, |ui| {
            let formats: Vec<&'static Format> =
                FORMATS.iter().filter(|f| f.category == self.category && self.matches(f)).collect();
            if formats.is_empty() {
                ui.label(egui::RichText::new("No format matches the search.").color(weak));
            } else {
                self.category_ui(ui, &formats);
            }
        });
    }

    /// The category tabs, one row each: the open one in the selection
    /// colour, each with how many of its formats the search matches (all of
    /// them without a search).  A tab with no matches can't be opened.
    fn tabs_ui(&mut self, ui: &mut egui::Ui, counts: &[(Category, usize)]) {
        let p = slerp_theme::palette(ui.ctx());
        let row = ui.spacing().interact_size.y + 6.0;
        let font = egui::TextStyle::Body.resolve(ui.style());
        egui::ScrollArea::vertical().id_salt("file-type-tabs").auto_shrink([false, false]).show(ui, |ui| {
            for &(category, count) in counts {
                let sense = if count > 0 { egui::Sense::click() } else { egui::Sense::hover() };
                let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), row), sense);
                let open = category == self.category;
                let (fill, text) = if open {
                    (p.highlight, p.highlighted_text)
                } else if count == 0 {
                    (egui::Color32::TRANSPARENT, p.inactive_text)
                } else if response.hovered() {
                    (p.hover_fill, p.window_text)
                } else {
                    (egui::Color32::TRANSPARENT, p.window_text)
                };
                let inner = rect.shrink2(egui::vec2(8.0, 0.0));
                let painter = ui.painter();
                painter.rect_filled(rect, 3.0, fill);
                painter.text(inner.left_center(), egui::Align2::LEFT_CENTER, category.name(), font.clone(), text);
                let count_color = if open { text } else { p.inactive_text };
                painter.text(
                    inner.right_center(),
                    egui::Align2::RIGHT_CENTER,
                    count.to_string(),
                    font.clone(),
                    count_color,
                );
                if response.clicked() {
                    self.category = category;
                }
            }
        });
    }

    /// The open tab: the category's own switches, then a row per format.
    fn category_ui(&mut self, ui: &mut egui::Ui, formats: &[&'static Format]) {
        let p = slerp_theme::palette(ui.ctx());
        let weak = p.inactive_text;
        let category = self.category;
        // 1. The category's own switches, on when every format is.
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(category.name()).strong());
            ui.add_space(12.0);
            let can: Vec<&&Format> = formats.iter().filter(|f| f.can_thumbnail()).collect();
            let mut all_thumbs = !can.is_empty() && can.iter().all(|f| self.edit.thumbnails(f));
            if !can.is_empty()
                && ui
                    .add(widgets::CheckBox::new(&mut all_thumbs, "Thumbnails"))
                    .on_hover_text(format!("Slerp's thumbnails for every format in {}", category.name()))
                    .changed()
            {
                for f in &can {
                    self.edit.set_thumbnails(f, all_thumbs);
                }
            }
            let mut all_default = formats.iter().all(|f| self.edit.open_by_default(f));
            if ui
                .add(widgets::CheckBox::new(&mut all_default, "Open by default"))
                .on_hover_text(format!("Slerp as the default app for every format in {}", category.name()))
                .changed()
            {
                for f in formats {
                    self.edit.set_open_by_default(f, all_default);
                }
            }
        });

        // 2. One row per format, in columns as wide in every category, so
        //    they line up down the page: the format and its extensions, the
        //    two switches, what makes its thumbnails and what opens it now.
        //    The columns of text give up room in a narrower window, and one
        //    too narrow even then scrolls sideways.
        ui.add_space(4.0);
        let row = ui.spacing().interact_size.y;
        let rows = egui::ScrollArea::both().id_salt(("file-type-rows", category)).auto_shrink([false, false]);
        rows.show(ui, |ui| {
            let widths = column_widths(ui.available_width() - 4.0 * ui.spacing().item_spacing.x);
            for (i, f) in formats.iter().enumerate() {
                let status = self.status(f);
                let thumbs_by = match status.and_then(|s| s.thumbnails_by.as_deref()) {
                    Some(program) => format!("Thumbnails by {program}"),
                    None => "No thumbnails".to_string(),
                };
                let opens_with = match status.and_then(|s| s.opens_with.as_deref()) {
                    Some(program) => format!("Opens with {program}"),
                    None => "No default app".to_string(),
                };
                let notes: Vec<String> = status.map(|s| s.notes.clone()).unwrap_or_default();
                let rivals: Vec<String> = status.map(|s| s.kde_rivals.clone()).unwrap_or_default();
                let exts: Vec<String> = f
                    .extensions()
                    .iter()
                    .chain(f.by_content.iter())
                    .map(|e| format!(".{e}"))
                    .chain(f.mime.iter().flat_map(|m| m.patterns.iter().map(|p| p.to_string())))
                    .collect();
                let mut shown = exts.iter().take(5).cloned().collect::<Vec<_>>().join(" ");
                if exts.len() > 5 {
                    shown.push_str(&format!(" +{}", exts.len() - 5));
                }
                let background = ui.painter().add(egui::Shape::Noop);
                let cell = |ui: &mut egui::Ui, width: f32, add: &mut dyn FnMut(&mut egui::Ui)| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, row),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.set_min_width(width);
                            add(ui);
                        },
                    );
                };
                let response = ui.horizontal(|ui| {
                    cell(ui, widths[0], &mut |ui| {
                        // The name and its extensions as one label, cut
                        // together when too long for the column so the
                        // switches stay in line; the tooltip has them whole.
                        let mut job = egui::text::LayoutJob::default();
                        let (font, align) = (egui::FontSelection::Default, egui::Align::Center);
                        egui::RichText::new(f.name).append_to(&mut job, ui.style(), font.clone(), align);
                        egui::RichText::new(format!("  {shown}")).color(weak).small().append_to(
                            &mut job,
                            ui.style(),
                            font,
                            align,
                        );
                        let mime = f.mime_names().collect::<Vec<_>>().join("\n");
                        ui.add(egui::Label::new(job).truncate()).on_hover_text(format!(
                            "{}\n{}\n{mime}",
                            f.name,
                            exts.join(" ")
                        ));
                    });
                    cell(ui, widths[1], &mut |ui| {
                        let mut thumbs = self.edit.thumbnails(f);
                        let r = ui.add_enabled(f.can_thumbnail(), widgets::CheckBox::new(&mut thumbs, "Thumbnails"));
                        if r.changed() {
                            self.edit.set_thumbnails(f, thumbs);
                        }
                    });
                    cell(ui, widths[2], &mut |ui| {
                        let mut default = self.edit.open_by_default(f);
                        if ui.add(widgets::CheckBox::new(&mut default, "Open by default")).changed() {
                            self.edit.set_open_by_default(f, default);
                        }
                    });
                    cell(ui, widths[3], &mut |ui| {
                        ui.add(egui::Label::new(egui::RichText::new(&thumbs_by).color(weak)).truncate());
                    });
                    ui.add(egui::Label::new(egui::RichText::new(&opens_with).color(weak)).truncate());
                });
                // Notes and the extra KDE choice, under the format.
                if !notes.is_empty() || (!rivals.is_empty() && self.edit.thumbnails(f)) {
                    ui.indent(("notes", f.id), |ui| {
                        for n in &notes {
                            ui.label(egui::RichText::new(n).color(p.neutral).small());
                        }
                        if !rivals.is_empty() && self.edit.thumbnails(f) {
                            let mut replace = self.edit.replace_kde_previews.get(f.id).copied().unwrap_or(false);
                            let text =
                                format!("Use Slerp's thumbnails instead of KDE's {} in Dolphin", rivals.join(" and "));
                            if ui
                                .add(widgets::CheckBox::new(&mut replace, text))
                                .on_hover_text(
                                    "Switches KDE's plugin off in Dolphin's preview settings: Dolphin then previews \
                                 none of the other types it handles either, unless Slerp's thumbnails are on for them",
                                )
                                .changed()
                            {
                                self.edit.set_replace_kde_previews(f, replace);
                            }
                        }
                    });
                }
                if i % 2 == 1 {
                    let rect = response.response.rect.expand2(egui::vec2(4.0, 1.0));
                    ui.painter().set(background, egui::Shape::rect_filled(rect, 2.0, p.alternate_row));
                }
            }
        });
    }

    fn apply(&mut self) {
        let Some(ctx) = &self.ctx else { return };
        // Windows lets only its Settings choose default apps: open its page
        // when a format newly asks for Slerp.
        #[cfg(windows)]
        let new_default = FORMATS.iter().any(|f| self.edit.open_by_default(f) && !self.saved.open_by_default(f));
        let saved = self.edit.save_to(&ctx.choices_path);
        let result = saved.map_err(|e| e.to_string()).and_then(|()| slerp_associate::apply(ctx, &mut self.edit, false));
        #[cfg(windows)]
        if new_default && result.is_ok() {
            slerp_associate::windows::open_default_apps_settings();
        }
        self.finish(result, "Applied");
        #[cfg(windows)]
        if new_default && let Some((text, false)) = &mut self.message {
            *text = "Applied.  Settings is open at Default apps, where you choose Slerp for each type.".into();
        }
        self.saved = self.edit.clone();
    }

    fn reset(&mut self) {
        let Some(ctx) = &self.ctx else { return };
        let result = slerp_associate::reset(ctx, false);
        self.finish(result, "Undone");
    }

    /// Reads the system again and says what happened.
    fn finish(&mut self, result: Result<Report, String>, verb: &str) {
        self.message = Some(match result {
            Ok(report) => {
                let mut text = match report.changes.len() {
                    0 => format!("{verb}: nothing needed changing."),
                    1 => format!("{verb}: 1 change."),
                    n => format!("{verb}: {n} changes."),
                };
                for n in report.notes {
                    text.push(' ');
                    text.push_str(&n);
                }
                (text, false)
            }
            Err(e) => (format!("Couldn't apply: {e}"), true),
        });
        if let Some(ctx) = &self.ctx {
            self.statuses = slerp_associate::status(ctx, &self.edit);
        }
    }
}
