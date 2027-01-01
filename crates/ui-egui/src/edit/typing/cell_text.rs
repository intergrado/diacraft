//! Words typed in the cells of a table of an OpenDocument drawing: which cell is chosen, what typing and a double click open, where Tab goes and what the screen says about it.
//!
//! The table is picked as one shape. A click on a table that is already selected, or a double click, chooses the cell under the pointer. Typing, F2 and Edit Text then open that cell.

use diacraft_engine::draw::{
    any_table, is_table, shape_corners, table_cell, table_cell_at, table_cells, text_edit_refusal, typing_target, units_per_inch, words_owner,
};
use diacraft_i18n::{filled, tl};
use egui::{Context, CursorIcon, Pos2, Rect, Sense, Ui, pos2, vec2};

use super::text::ending::EndKey;
use crate::app::DiacraftApp;
use crate::edit::drags::gesture::{Gesture, Mode};
use crate::edit::geom::P;
use crate::edit::{Cx, Tool};
use crate::ribbon::spec::Ctl;
use crate::window::theme::Tokens;

/// The cell of a table that the person chose for typing, and the one the last press found selected.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CellChoice {
    chosen: Option<(u32, u32, u32)>,
    /// The table that was selected alone when the button last went down.
    pressed_on: Option<(u32, u32)>,
}

impl DiacraftApp {
    /// The table selected alone on the page on view, as `(page, id)`.
    fn selected_table(&self) -> Option<(u32, u32)> {
        let page = self.ui.edit.selection_page()?;
        let [id] = self.ui.edit.selection.as_slice() else { return None };
        self.is_table(page, *id).then_some((page, *id))
    }

    /// Whether shape `id` of `page` is a table.
    pub(in crate::edit) fn is_table(&self, page: u32, id: u32) -> bool {
        self.session.document().is_some_and(|doc| is_table(doc, page, id))
    }

    /// What to select to show the shape `id` of `page` that a search found. A table is picked as one shape, so a match in a cell selects the table and chooses the cell. A group that
    /// sends typing to the member that holds the words is picked as a whole.
    pub(crate) fn pick_of_found(&mut self, page: u32, id: u32) -> u32 {
        let Some(cell) = self.session.document().and_then(|doc| table_cell(doc, page, id)) else {
            return self.session.document().map_or(id, |doc| words_owner(doc, page, id));
        };
        self.ui.cells.chosen = Some((page, cell.table, id));
        cell.table
    }

    /// The corners, in paper inches, of the table cell `id` of `page`, when it is one.
    pub(crate) fn cell_corners(&self, page: u32, id: u32) -> Option<[P; 4]> {
        let doc = self.session.document()?;
        table_cell(doc, page, id)?;
        let per_inch = units_per_inch(doc, page);
        let corners = shape_corners(doc, page, id)?;
        Some(corners.map(|(x, y)| (x / per_inch, y / per_inch)))
    }

    /// Why the command `id` is greyed while a table is selected: a table keeps the fills, lines, behavior and cells of its own, takes no shape into it, turns its words only as a whole and is a group already.
    /// Each sentence gives the reason of the engine's own refusal in a person's words.
    pub(crate) fn table_look_refusal(&self, id: &str) -> Option<String> {
        let page = self.ui.edit.selection_page()?;
        let selection = self.ui.edit.selection();
        let holds = self.ui.table_look.answer(self.ui.generation, self.session.revision(), page, selection, || {
            self.session.document().is_some_and(|doc| any_table(doc, page, selection))
        });
        holds.then(|| {
            match id {
                // i18n: Why Add to Group is greyed: a table of an OpenDocument drawing is selected.
                "arrange.add_to_group" => tl!("Shapes cannot be added to a table. Group the table with them instead."),
                // i18n: Why Behavior is greyed: the shape selected is a table of an OpenDocument drawing.
                "window.behavior" => tl!("A table of an OpenDocument drawing keeps its own behavior. Ungroup it to change it."),
                // i18n: Why Rotate Text is greyed: a table of an OpenDocument drawing is selected. Its words cannot be turned by themselves.
                "format.rotateText" => tl!("The words of a table turn only with the whole table. Ungroup it to turn them on their own."),
                // i18n: Why Change Shape is greyed: a table of an OpenDocument drawing is selected.
                "arrange.changeShape" => tl!("A new shape would replace the cells of a table and their words. Ungroup it to change one cell."),
                // i18n: Why Convert to Group is greyed: a table of an OpenDocument drawing is selected. A table is a group of its cells.
                "arrange.convert_to_group" => tl!("A table is a group already. Ungroup it to get its cells as shapes."),
                // i18n: Why a command is greyed: the shape selected is a table of an OpenDocument drawing.
                _ => tl!("A table of an OpenDocument drawing keeps its own fills and lines. Ungroup it to change them."),
            }
            .to_owned()
        })
    }

    /// The menu rows that open the Format Shape pane on its fills, lines or effects are greyed while a table is selected, as everything on those tabs is refused. `None` for any other control. (The
    /// command itself stays live by name: its Alt Text tab works for a table.)
    pub(crate) fn table_pane_verdict(&self, ctl: &Ctl) -> Option<Result<(), String>> {
        if ctl.command != Some("format.options") {
            return None;
        }
        self.table_look_refusal("format.options").map(Err)
    }

    /// Whether the menu of Fill or of Line opens although a table is selected and every row of it is greyed: each row then says why.
    pub(crate) fn table_keeps_menu_open(&self, ctl: &Ctl) -> bool {
        ctl.palette.is_some() && ctl.command == Some("format.shape") && self.table_look_refusal("format.shape").is_some()
    }

    /// The cell chosen in the table `id` of `page`, if one is and it is still there.
    fn chosen_in(&self, page: u32, table: u32) -> Option<u32> {
        let (chosen_page, chosen_table, cell) = self.ui.cells.chosen?;
        let doc = self.session.document()?;
        (chosen_page == page && chosen_table == table && table_cell(doc, page, cell).is_some_and(|at| at.table == table)).then_some(cell)
    }

    /// Where typing on shape `id` goes: the cell chosen in a table, the table itself when none is, and else what [`typing_target`] says.
    pub(super) fn typing_target(&self, page: u32, id: u32) -> u32 {
        if self.is_table(page, id) {
            return self.chosen_in(page, id).unwrap_or(id);
        }
        self.session.document().map_or(id, |doc| typing_target(doc, page, id))
    }

    /// Why no box opens on `target`, in the window's words: a table has none until a cell is chosen.
    pub(super) fn typing_refusal(&self, page: u32, target: u32) -> Option<String> {
        if self.is_table(page, target) {
            // i18n: The status bar, when a person types on a table of which no cell is chosen.
            return Some(tl!("Click a cell to type in it.").to_owned());
        }
        text_edit_refusal(self.session.document()?, page, target)
    }

    /// The double click on shape `id` at `p`: it is selected, and on a table the cell under the pointer is chosen.
    pub(super) fn select_for_double_click(&mut self, page: u32, id: u32, p: P) {
        self.select(&[id]);
        if self.is_table(page, id) {
            self.choose_cell(page, id, p);
        }
    }

    /// Chooses the cell of `table` under `p`, a place on the page in paper inches.
    fn choose_cell(&mut self, page: u32, table: u32, p: P) {
        let cell = self.session.document().and_then(|doc| {
            let per_inch = units_per_inch(doc, page);
            table_cell_at(doc, page, table, (p.0 * per_inch, p.1 * per_inch))
        });
        self.ui.cells.chosen = cell.map(|cell| (page, table, cell));
    }

    /// Once a frame, before anything reads the pointer: a choice whose table is no longer selected is forgotten, and a press keeps which table was selected when it came.
    pub(in crate::edit) fn note_cell_press(&mut self, pressed: bool) {
        let selected = self.selected_table();
        if self.ui.cells.chosen.is_some_and(|(page, table, _)| selected != Some((page, table))) {
            self.ui.cells.chosen = None;
        }
        if pressed {
            self.ui.cells.pressed_on = selected;
        }
    }

    /// A press on a selected table that ends as a click chooses the cell under it.
    pub(in crate::edit) fn choose_cell_on_click(&mut self, cx: &Cx, gesture: &Gesture) {
        let Mode::Move { ids, .. } = &gesture.mode else { return };
        let [table] = ids.as_slice() else { return };
        if self.ui.edit.tool == Tool::Pointer && self.ui.cells.pressed_on == Some((cx.page, *table)) {
            self.choose_cell(cx.page, *table, gesture.origin);
        }
    }

    /// The text cursor over the cells of the selected table.
    pub(in crate::edit) fn cell_cursor(&self, ctx: &Context, cx: &Cx, over: Option<Pos2>) {
        if self.ui.edit.tool != Tool::Pointer || self.ui.edit.gesture.is_some() {
            return;
        }
        let (Some(at), Some((page, table))) = (over, self.selected_table()) else { return };
        let Some(doc) = self.session.document().filter(|_| page == cx.page) else { return };
        let p = cx.page_at(at);
        let per_inch = units_per_inch(doc, page);
        // A handle and the rotation knob keep their own cursors: only where a drag would move the table is typing what a click is for.
        let plain = ctx.output(|output| matches!(output.cursor_icon, CursorIcon::Default | CursorIcon::Move));
        if plain && table_cell_at(doc, page, table, (p.0 * per_inch, p.1 * per_inch)).is_some() {
            ctx.set_cursor_icon(CursorIcon::Text);
        }
    }

    /// The cell whose words the open box holds, if the box is on a cell.
    fn edited_cell(&self) -> Option<(u32, u32, diacraft_engine::draw::TableCell)> {
        let editing = self.ui.edit.text.as_ref().filter(|editing| editing.new.is_none() && !editing.review)?;
        let cell = table_cell(self.session.document()?, editing.page, editing.id)?;
        Some((editing.page, editing.id, cell))
    }

    /// Whether the open box is on a cell of a table, which keeps the Tab key.
    pub(super) fn is_cell_box(&self) -> bool {
        self.edited_cell().is_some()
    }

    /// "Table, row 2, column 3" for the open box on a cell.
    fn cell_words(&self) -> Option<String> {
        let (_, _, cell) = self.edited_cell()?;
        let (row, column) = (cell.row.to_string(), cell.column.to_string());
        // i18n: The place of the table cell whose words are typed, for the status bar and a screen reader. {row} and {column}: whole numbers from 1.
        Some(filled(tl!("Table, row {row}, column {column}"), &[("row", &row), ("column", &column)]))
    }

    /// The name of the box for a screen reader: the cell's place, or "Shape text".
    pub(super) fn text_box_label(&self) -> String {
        // i18n: The name of the box a shape's text is typed in, for a screen reader.
        self.cell_words().unwrap_or_else(|| tl!("Shape text").to_owned())
    }

    /// Tab and Shift+Tab while a cell's words are typed: the words are kept and the next cell, or the one before, opens. → true when the key was taken.
    pub(in crate::edit) fn takes_cell_tab(&mut self, ctx: &Context) -> bool {
        let Some((page, id, cell)) = self.edited_cell() else { return false };
        // Tab is the box's only while it has the keyboard.
        let keyboard = ctx.memory(|memory| memory.focused()) == self.text_box_field();
        let tab = self.box_ends(false, keyboard, false).take(ctx, |key| matches!(key, EndKey::NextCell | EndKey::CellBefore));
        let Some(tab) = tab else { return false };
        let back = tab == EndKey::CellBefore;
        let Some(doc) = self.session.document() else { return true };
        let cells = table_cells(doc, page, cell.table);
        let at = cells.iter().position(|one| *one == id);
        let next = at.and_then(|at| if back { at.checked_sub(1) } else { at.checked_add(1) }).and_then(|at| cells.get(at)).copied();
        match next {
            Some(next) => {
                self.ui.cells.chosen = Some((page, cell.table, next));
                self.start_text(page, next);
                if let Some(editing) = self.ui.edit.text.as_mut() {
                    editing.armed = true;
                }
            }
            // i18n: The status bar, when Tab is pressed in the last cell of a table.
            None if !back => self.set_notice(tl!("This is the last cell. DiaCraft does not add rows yet.")),
            None => {}
        }
        true
    }

    /// How wide the status bar's place of the cell that is typed in is, where there is one.
    pub(crate) fn cell_mark_width(&self, ui: &Ui) -> Option<f32> {
        let words = self.cell_words()?;
        let font = crate::window::theme::font(crate::window::theme::size::BAR);
        Some(crate::window::widgets::text_width(ui, &words, &font))
    }

    /// The status bar's place of the cell that is typed in. → where the next item starts.
    pub(crate) fn cell_mark(&mut self, ui: &mut Ui, t: &Tokens, x: f32, bar: Rect, right: f32) -> f32 {
        let Some(words) = self.cell_words() else { return x };
        let font = crate::window::theme::font(crate::window::theme::size::BAR);
        let width = ui.painter().layout_no_wrap(words.clone(), font.clone(), t.status_bar_text).size().x;
        if x + width + 8.0 >= right {
            return x;
        }
        ui.painter().text(pos2(x, bar.center().y), egui::Align2::LEFT_CENTER, &words, font, t.status_bar_text);
        let rect = Rect::from_min_size(pos2(x, bar.top()), vec2(width, bar.height()));
        let response = ui.interact(rect, ui.scope_id().with("table_cell"), Sense::hover());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &words));
        self.note("status.cell", rect, true);
        x + width + 18.0
    }
}
