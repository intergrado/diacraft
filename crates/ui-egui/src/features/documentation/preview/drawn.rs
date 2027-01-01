//! The blocks of a preview as they are drawn: headings, words with their marks, quotes, code, lists, tables, rules and links that open nothing.

use diacraft_report::{Align, Block, Cell, Link, Run, Table, Target, TextKind};
use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align2, Color32, FontId, Frame, Grid, Label, Layout, Margin, Rect, Response, RichText, ScrollArea, Sense, Stroke, Ui, WidgetInfo, accesskit, vec2,
};

use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::text_width;

/// The indent of one level of a list, and the least room of a list's mark.
const LEVEL_INDENT: f32 = 14.0;
const MARK_ROOM: f32 = 10.0;

/// What drawing the blocks needs, and where the parts it drew are.
pub(super) struct Drawn<'a> {
    pub(super) t: &'a Tokens,
    pub(super) name: &'a str,
    pub(super) seen: &'a mut Vec<(String, Rect)>,
    pub(super) links: usize,
    pub(super) tables: usize,
}

/// How the words of a block are set.
#[derive(Clone, Copy)]
struct Look {
    points: f32,
    strong: bool,
    colour: Color32,
}

impl Drawn<'_> {
    /// Draws one block at the place `ui` is at.
    pub(super) fn block(&mut self, ui: &mut Ui, block: &Block) {
        let look = Look { points: size::LABEL, strong: false, colour: self.t.text };
        match block {
            Block::Text { kind, runs } => self.text(ui, kind, runs, look),
            Block::Table(table) => self.table(ui, table, look),
            Block::Picture(picture) => {
                self.words(ui, &[Run::plain(picture.alt.as_str())], look);
            }
            Block::Rule => {
                ui.separator();
            }
        }
    }

    fn text(&mut self, ui: &mut Ui, kind: &TextKind, runs: &[Run], look: Look) {
        match kind {
            TextKind::Paragraph => {
                self.words(ui, runs, look);
            }
            TextKind::Heading { level, .. } => self.heading(ui, *level, runs, look),
            TextKind::Quote => self.quote(ui, runs, look),
            TextKind::Code => self.code(ui, runs),
            TextKind::ListItem { level, number } => {
                let mark = number.map_or_else(|| "\u{2022}".to_owned(), |n| format!("{n}."));
                self.item(ui, *level, Some(mark), runs, look);
            }
            TextKind::ListMore { level } => self.item(ui, *level, None, runs, look),
        }
    }

    fn heading(&mut self, ui: &mut Ui, level: u8, runs: &[Run], look: Look) {
        let look = Look { points: heading_points(level), strong: true, ..look };
        if let Some(said) = self.words(ui, runs, look) {
            ui.ctx().accesskit_node_builder(said.id, |node| {
                node.set_role(accesskit::Role::Heading);
                node.set_level(usize::from(level));
            });
        }
    }

    /// A quotation, with a bar at its left.
    fn quote(&mut self, ui: &mut Ui, runs: &[Run], look: Look) {
        let t = self.t;
        let shown = ui.horizontal_top(|ui| {
            ui.add_space(12.0);
            ui.vertical(|ui| {
                self.words(ui, runs, Look { colour: t.text_dim, ..look });
            });
        });
        let bar = shown.response.rect;
        ui.painter().vline(bar.left() + 3.0, bar.y_range(), Stroke::new(3.0, t.input_border));
    }

    /// A block of code, in the face of one width.
    fn code(&self, ui: &mut Ui, runs: &[Run]) {
        let text: String = runs.iter().map(|run| run.text.as_str()).collect();
        Frame::new().fill(self.t.input_fill).inner_margin(Margin::same(6)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(Label::new(RichText::new(text).font(FontId::monospace(size::LABEL)).color(self.t.text)).wrap());
        });
    }

    /// An item of a list, or with no mark a further paragraph of the item above. The mark is painted, so that a screen reader is told the words alone.
    fn item(&mut self, ui: &mut Ui, level: u8, mark: Option<String>, runs: &[Run], look: Look) {
        let t = self.t;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.add_space(4.0 + LEVEL_INDENT * f32::from(level));
            let font = theme::font(look.points);
            let width = mark.as_deref().map_or(MARK_ROOM, |mark| text_width(ui, mark, &font).max(MARK_ROOM));
            let high = ui.fonts_mut(|f| f.row_height(&font));
            let (room, _) = ui.allocate_exact_size(vec2(width, high), Sense::hover());
            if let Some(mark) = mark {
                ui.painter().text(room.left_top(), Align2::LEFT_TOP, mark, font, t.text_dim);
            }
            ui.vertical(|ui| {
                self.words(ui, runs, look);
            });
        });
    }

    fn table(&mut self, ui: &mut Ui, table: &Table, look: Look) {
        let columns = table.columns.len().max(1);
        let width = ((ui.available_width() - 8.0 * columns as f32) / columns as f32).max(40.0);
        let n = self.tables;
        self.tables += 1;
        let head = (!table.header.is_empty()).then_some((&table.header, true));
        let rows = head.into_iter().chain(table.rows.iter().map(|row| (row, false)));
        let name = self.name;
        ScrollArea::horizontal().id_salt((name, "table", n)).show(ui, |ui| {
            Grid::new((name, "grid", n)).striped(true).num_columns(columns).max_col_width(width).spacing(vec2(8.0, 4.0)).show(ui, |ui| {
                for (cells, is_head) in rows {
                    self.row(ui, table, cells, width, Look { strong: is_head, ..look });
                    ui.end_row();
                }
            });
        });
    }

    fn row(&mut self, ui: &mut Ui, table: &Table, cells: &[Cell], width: f32, look: Look) {
        for (column, cell) in table.columns.iter().zip(cells) {
            let align = match column.align {
                Align::Left => egui::Align::Min,
                Align::Center => egui::Align::Center,
                Align::Right => egui::Align::Max,
            };
            ui.with_layout(Layout::top_down(align), |ui| {
                ui.set_max_width(width);
                self.words(ui, &cell.runs, look);
            });
        }
    }

    /// The words of `runs`: one label when none of them is a link, else a label to a run, so that a link is a thing of its own. → the one label.
    fn words(&mut self, ui: &mut Ui, runs: &[Run], look: Look) -> Option<Response> {
        if runs.iter().all(|run| run.link.is_none()) {
            let mut job = LayoutJob::default();
            for run in runs {
                job.append(&run.text, 0.0, self.format_of(run, look, false));
            }
            return Some(ui.add(Label::new(job).wrap()));
        }
        let row = ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
            for run in runs {
                self.word(ui, run, look);
            }
        });
        Some(row.response)
    }

    /// One run of a block that holds a link. A link is named with its address, which is its tip; it opens nothing.
    fn word(&mut self, ui: &mut Ui, run: &Run, look: Look) {
        let address = run.link.as_ref().map(Link::target).and_then(|to| if let Target::Address(address) = to { Some(address) } else { None });
        let mut job = LayoutJob::default();
        job.append(&run.text, 0.0, self.format_of(run, look, address.is_some()));
        let Some(address) = address else {
            ui.add(Label::new(job).wrap());
            return;
        };
        let response = ui.add(Label::new(job).wrap().sense(Sense::hover()));
        let said = format!("{} ({address})", run.text);
        response.widget_info(|| WidgetInfo::labeled(accesskit::Role::Link, true, said.as_str()));
        self.seen.push((format!("{}.link.{}", self.name, self.links), response.rect));
        self.links += 1;
        response.on_hover_text(address);
    }

    fn format_of(&self, run: &Run, look: Look, is_link: bool) -> TextFormat {
        let style = run.style;
        let font = if style.code {
            FontId::monospace(look.points)
        } else if look.strong || style.bold {
            theme::font_strong(look.points)
        } else {
            theme::font(look.points)
        };
        let colour = if is_link { self.t.accent } else { look.colour };
        let line = |on: bool| if on { Stroke::new(1.0, colour) } else { Stroke::NONE };
        let plain = TextFormat::default();
        TextFormat {
            font_id: font,
            color: colour,
            italics: style.italic,
            strikethrough: line(style.strike),
            underline: line(is_link),
            background: if style.code { self.t.input_fill } else { plain.background },
            ..plain
        }
    }
}

/// The size of the words of a heading of `level`, 1 to 6.
fn heading_points(level: u8) -> f32 {
    size::LABEL
        + match level {
            1 => 7.0,
            2 => 5.0,
            3 => 3.0,
            4 => 2.0,
            _ => 1.0,
        }
}
