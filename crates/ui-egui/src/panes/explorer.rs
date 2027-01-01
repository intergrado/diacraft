//! Drawing Explorer: a tree of the document: the foreground and background pages, each
//! with its Shapes and Layers folders, the styles, the masters and the patterns.
//!
//! A page's row goes to the page (`page.select`), a shape's selects it (`window.explorerPick`) and folders open and close (`window.explorerBranch`), a layer's among them, which lists
//! its shapes. F2 on a page's, a shape's, a layer's, a style's or a master's row opens the box of its name (`window.explorerRename`). A right click, or the Menu key, opens a row's menu
//! (`menu.rs`). The work is bounded (counted by tests through `test_support/work.rs`): the tree is made once for each revision, a folder's names are read when it is open, a page's layers are
//! read a part at a time and only the rows in view are drawn. Ours, where no specification settles it: a master whose pattern flags name a fill pattern, a line pattern or a line end is listed
//! under that name and not under Masters, and a page `UIVisibility` hides is listed, as the page tabs list it.

pub(crate) mod delete_pattern;
mod pattern_copy;
pub(crate) mod pattern_dialog;

mod branch;
mod commands;
mod layer_reading;
mod master_explorer;
mod menu;
mod pattern_menu;
mod rename;
mod rows;
mod sheet_of;
mod tree;

pub use branch::Branch;
pub(crate) use master_explorer::MasterExplorerState;

use std::collections::{HashMap, HashSet};

use diacraft_i18n::tl;
use egui::{Align2, Id, Key, Modifiers, Rect, Sense, Ui, pos2, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::edit::keyboard::keyboard_menu::MenuAgain;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{is_double_click, paint_button_bg};
use crate::work;

use diacraft_engine::doc::{CellAddr, Document, Resolver, ShapeType, SheetRef};
use rename::Naming;
use rows::{Glyph, Look, Place, ROW_H, element_of};
use tree::{Line, Node, Tree};

/// What the tree remembers: the branches and folders the person has folded or opened, the tree as it was made for the last revision, the row last picked and the
/// name being typed.
#[derive(Default)]
pub(crate) struct ExplorerState {
    chosen: HashMap<Branch, bool>,
    open: HashSet<Node>,
    /// Counts the folds and unfolds, so that the rows are laid out again after one.
    version: u64,
    tree: Option<Tree>,
    menu: Option<MenuAgain>,
    /// Why the right click on a shape's row did not select its shape, and on which row: the rows of its menu that need it selected say so.
    refused: Option<(Node, String)>,
    naming: Option<Naming>,
    /// The last pass in which a row of the tree or its name box held the keyboard.
    keys_pass: Option<u64>,
    /// What a master's row was asked to do, done when every row is drawn.
    asked: Option<MasterAsk>,
}

/// What a master's row was asked to do.
#[derive(Clone, Copy)]
pub(super) enum MasterAsk {
    /// Open the master in a window.
    Edit(u32),
    Delete(u32),
}

/// The row that has the keyboard: its node, none for the drawing's row, and where it is.
#[derive(Clone, Copy)]
struct Focused {
    node: Option<Node>,
    id: Id,
    rect: Rect,
}

/// What a press on a row asks for; done when every row is drawn, so that the tree does not change under them.
enum Act {
    Toggle(Node),
    Pick(Node),
    /// A right click on a shape's row.
    RightClick(Node),
    /// A row of a menu was chosen.
    Choose(menu::Chosen),
}

impl ExplorerState {
    /// A drawing replaced the open one: the tree of the old one is not shown for the new. The branches the person folded or unfolded stay as they are.
    pub(crate) fn forget_tree(&mut self) {
        self.tree = None;
        self.open.clear();
        self.refused = None;
        self.version += 1;
        self.naming = None;
    }

    /// Closes the layers of `page` that are open: the numbers of the layers have changed.
    fn close_layers(&mut self, page: u32) {
        self.open.retain(|node| !matches!(node, Node::Layer { page: of, .. } if *of == page));
        self.version += 1;
    }

    pub fn is_open(&self, branch: Branch) -> bool {
        self.chosen.get(&branch).copied().unwrap_or(branch.unfolded_at_first())
    }

    fn is_open_node(&self, node: Node) -> bool {
        match node {
            Node::Branch(branch) => self.is_open(branch),
            node => self.open.contains(&node),
        }
    }

    fn set_open(&mut self, node: Node, open: bool) {
        match node {
            Node::Branch(branch) => {
                self.chosen.insert(branch, open);
            }
            node if open => {
                self.open.insert(node);
            }
            node => {
                self.open.remove(&node);
            }
        }
        self.version += 1;
    }
}

impl DiacraftApp {
    /// The window state's word for the branches that are unfolded.
    pub(crate) fn explorer_state(&self) -> Value {
        json!(Branch::ALL.iter().filter(|b| self.ui.panes.explorer.is_open(**b)).map(|b| b.word()).collect::<Vec<_>>())
    }

    /// Whether a row of the tree or its name box holds the keyboard, so that the drawing's keys stand aside.
    pub(crate) fn explorer_keys_held(&self, ctx: &egui::Context) -> bool {
        self.ui.panes.explorer.keys_pass.is_some_and(|pass| ctx.cumulative_pass_nr().saturating_sub(pass) <= 1)
    }

    fn explorer_hold_keys(&mut self, ctx: &egui::Context) {
        self.ui.panes.explorer.keys_pass = Some(ctx.cumulative_pass_nr());
    }

    pub(super) fn explorer_body(&mut self, ui: &mut Ui, t: &Tokens) {
        let key = (self.ui.generation, self.session.revision());
        // The tree is made again only when the drawing is another revision of another generation.
        let counted = self.ui.panes.explorer.tree.take().filter(|tree| tree.key == key);
        let mut tree = match counted {
            Some(tree) => tree,
            None => match self.session.document() {
                Some(doc) => {
                    let mut tree = Tree::counted(doc, key);
                    tree.of_a_master = self.session.master_windows().any(|window| window.in_front);
                    tree
                }
                None => {
                    ui.add(egui::Label::new(egui::RichText::new(tl!("No drawing open.")).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
                    return;
                }
            },
        };
        self.lay_out_tree(ui.ctx(), &mut tree);
        // A name box whose row is not listed any more is dropped.
        let gone = self.ui.panes.explorer.naming.as_ref().is_some_and(|n| !tree.lines.iter().any(|l| l.node == n.node));
        if gone {
            self.ui.panes.explorer.naming = None;
        }
        let (drawing_focused, chosen) = self.drawing_row(ui, t, &tree);
        let (mut acts, row_focused) = self.tree_rows(ui, t, &mut tree);
        acts.extend(chosen.map(Act::Choose));
        for act in acts {
            self.explorer_act(act);
        }
        if let Some(asked) = self.ui.panes.explorer.asked.take() {
            self.do_master_ask(asked);
        }
        if let Some(focused) = row_focused.or(drawing_focused) {
            self.explorer_hold_keys(ui.ctx());
            self.explorer_keys(ui, focused);
        }
        self.ui.panes.explorer.tree = Some(tree);
    }

    /// Makes the rows of the folders that are open, and reads the layers of the open Layers folders one part further.
    fn lay_out_tree(&mut self, ctx: &egui::Context, tree: &mut Tree) {
        let Some(doc) = self.session.document() else { return };
        let state = &self.ui.panes.explorer;
        let open = |node: Node| state.is_open_node(node);
        tree.lay_out(doc, state.version, &open);
        let (read, more) = tree.read_layers_on(doc);
        if read {
            tree.lay_out(doc, state.version, &open);
        }
        if more {
            ctx.request_repaint();
        }
    }

    /// F2 and the Menu key go by the row that has the keyboard, however it came there.
    fn explorer_keys(&mut self, ui: &Ui, focused: Focused) {
        if self.ui.panes.explorer.naming.is_some() {
            return;
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::F10) || i.consume_key(Modifiers::NONE, Key::Menu)) {
            self.open_row_menu_by_key(ui.ctx(), focused.node, (focused.id, focused.rect));
        } else if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F2)) {
            // The drawing's row takes no name.
            if let Some(node) = focused.node {
                self.explorer_f2(node);
            }
        }
    }

    /// Draws the rows in view, and takes the room the others would have. → what was pressed, and the row whose row or arrow holds the keyboard.
    fn tree_rows(&mut self, ui: &mut Ui, t: &Tokens, tree: &mut Tree) -> (Vec<Act>, Option<Focused>) {
        let gap = ui.spacing().item_spacing.y;
        let stride = ROW_H + gap;
        let total = tree.lines.len();
        let (top, clip) = (ui.cursor().top(), ui.clip_rect());
        let row_at = |y: f32| (((y - top) / stride).max(0.0) as usize).min(total);
        let (first, last) = (row_at(clip.top()), row_at(clip.bottom()).saturating_add(1).min(total));
        let space = |ui: &mut Ui, rows: usize| {
            if rows > 0 {
                let height = rows as f32 * stride - gap;
                ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
            }
        };
        let marked = self.explorer_marks();
        let current = self.current_page();
        let mut acts = Vec::new();
        let mut focused = None;
        space(ui, first);
        let lines = tree.lines.get(first..last).unwrap_or_default().to_vec();
        for (line, (words, glyph)) in lines.iter().zip(self.explorer_looks(tree, &lines)) {
            let selected = match line.node {
                Node::Page(page) => Some(page) == current,
                Node::Shape { page, id } | Node::LayerShape { page, id, .. } => Some(page) == current && marked.contains(&id),
                _ => false,
            };
            let place = Place { depth: line.depth, folder: line.folder, open: line.open, strong: matches!(line.node, Node::Branch(_)) };
            let row = rows::draw(ui, t, Id::unique(("explorer.row", line.node)), place, &Look { words: &words, glyph, marked: selected });
            if row.row.has_focus() || row.arrow.as_ref().is_some_and(egui::Response::has_focus) {
                focused = Some(Focused { node: Some(line.node), id: row.row.id, rect: row.row.rect });
            }
            let name = element_of(line.node);
            self.note(name.clone(), row.row.rect, true);
            if let Some(arrow) = &row.arrow {
                self.note(format!("explorer.toggle.{}", name.trim_start_matches("explorer.")), arrow.rect, true);
            }
            self.row_pressed(line, &row, &mut acts);
            acts.extend(self.row_menu(&row.row, tree, Some(line.node)).map(Act::Choose));
            self.explorer_name_box(ui, t, tree, line, row.words);
        }
        space(ui, total.saturating_sub(last));
        (acts, focused)
    }

    /// The words and the icon of each of the rows `lines`, read with one resolver of the drawing for them all.
    fn explorer_looks(&self, tree: &mut Tree, lines: &[Line]) -> Vec<(String, Glyph)> {
        let Some(doc) = self.session.document() else { return lines.iter().map(|_| (String::new(), Glyph::None)).collect() };
        work::count(|w| w.explorer_resolvers_made += 1);
        let resolver = Resolver::new(doc);
        lines.iter().map(|line| (tree.caption(doc, line), glyph_of(doc, &resolver, tree, line))).collect()
    }

    /// What a press on a row or on its arrow asks for.
    fn row_pressed(&mut self, line: &Line, row: &rows::Row, acts: &mut Vec<Act>) {
        if row.arrow.as_ref().is_some_and(egui::Response::clicked) {
            acts.push(Act::Toggle(line.node));
        }
        if row.row.secondary_clicked() && matches!(line.node, Node::Shape { .. } | Node::LayerShape { .. }) {
            row.row.request_focus();
            acts.push(Act::RightClick(line.node));
        }
        let folder_row = matches!(line.node, Node::Branch(_) | Node::Shapes(_) | Node::Layers(_) | Node::Members { .. });
        let double_click = is_double_click(&row.row);
        if row.row.clicked() {
            row.row.request_focus();
            if !folder_row {
                acts.push(Act::Pick(line.node));
            } else if line.folder && !double_click {
                // A folder's row opens and closes it; the second click of a double click does not close it again.
                acts.push(Act::Toggle(line.node));
            }
        }
        if !folder_row && line.folder && double_click {
            acts.push(Act::Toggle(line.node));
        }
        // A double click on a master's row opens the master, as its menu's Edit Master does.
        if let Node::Master(id) = line.node
            && double_click
        {
            self.ui.panes.explorer.asked = Some(MasterAsk::Edit(id));
        }
    }

    /// The shapes selected on the page on view, whose rows are marked.
    fn explorer_marks(&mut self) -> HashSet<u32> {
        let current = self.current_page();
        if self.ui.edit.selection_page() != current {
            return HashSet::new();
        }
        self.ui.edit.selection().iter().chain(self.selected_guide_ids()).copied().collect()
    }

    fn explorer_act(&mut self, act: Act) {
        let done = match act {
            Act::Toggle(node) => {
                let open = !self.ui.panes.explorer.is_open_node(node);
                self.ui.panes.explorer.set_open(node, open);
                return;
            }
            Act::Pick(Node::Page(id)) => self.execute("page.select", &json!({ "id": id })),
            Act::Pick(Node::Shape { page, id } | Node::LayerShape { page, id, .. }) => {
                self.execute("window.explorerPick", &json!({ "id": id, "page": page }))
            }
            Act::Pick(_) => return,
            Act::RightClick(node) => {
                self.pick_for_menu(node);
                return;
            }
            Act::Choose(chosen) => {
                self.menu_chose(chosen);
                return;
            }
        };
        if let Err(e) = done {
            self.say_failure(&e);
        }
    }

    /// Edit Master opens the master's window, and Delete Master deletes it after the question where shapes use it.
    fn do_master_ask(&mut self, asked: MasterAsk) {
        match asked {
            MasterAsk::Edit(id) => {
                if let Err(e) = self.execute("master.edit", &json!({"stencil": "document", "master": id})) {
                    self.say_failure(&e);
                }
            }
            MasterAsk::Delete(id) => {
                let name = self.session.document().and_then(|doc| doc.master(id)).and_then(|master| master.name.as_deref().map(str::to_owned));
                self.delete_document_master(id, &name.unwrap_or_else(|| format!("Master.{id}")));
            }
        }
    }

    /// F2 on the row of `node`: its name box, or why it has none.
    fn explorer_f2(&mut self, node: Node) {
        if matches!(node, Node::Branch(_) | Node::Shapes(_) | Node::Layers(_) | Node::Members { .. }) {
            self.set_notice(tl!("Folders keep their names."));
            return;
        }
        if let Err(e) = self.open_name_box(node) {
            self.say_failure(&e);
        }
    }

    /// The first row, the drawing: a right click opens its ShapeSheet. → the row, when it holds the keyboard, and what was chosen in its menu.
    fn drawing_row(&mut self, ui: &mut Ui, t: &Tokens, tree: &Tree) -> (Option<Focused>, Option<menu::Chosen>) {
        let name = self.display_name();
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ListItem, true, &name));
        paint_button_bg(ui, r, &resp, true, false, t, 3);
        let clip = ui.painter().with_clip_rect(r);
        clip.text(pos2(r.left() + 8.0, r.center().y), Align2::LEFT_CENTER, &name, theme::font_strong(size::LABEL), t.text);
        self.note("explorer.drawing", r, true);
        let chosen = self.row_menu(&resp, tree, None);
        if resp.clicked() {
            resp.request_focus();
        }
        (resp.has_focus().then_some(Focused { node: None, id: resp.id, rect: r }), chosen)
    }
}

/// The icon of a row.
fn glyph_of(doc: &Document, resolver: &Resolver<'_>, tree: &Tree, line: &Line) -> Glyph {
    match line.node {
        Node::Page(_) => Glyph::Page,
        Node::Branch(_) | Node::Shapes(_) | Node::Layers(_) | Node::Members { .. } => Glyph::Folder,
        Node::Layer { .. } => Glyph::Layer,
        Node::Style(_) => Glyph::Style,
        Node::Master(_) => Glyph::Master,
        Node::Shape { .. } | Node::LayerShape { .. } => {
            let Some((shape, at)) = tree.shape_of(doc, line).zip(tree.shape_ref(line)) else { return Glyph::Shape };
            match shape.kind {
                ShapeType::Guide => Glyph::Guide,
                _ if is_one_d(resolver, &SheetRef::Shape(at)) => Glyph::Connector,
                ShapeType::Group => Glyph::Group,
                _ => Glyph::Shape,
            }
        }
    }
}

/// Whether a shape has two ends: a connector or a line.
fn is_one_d(resolver: &Resolver<'_>, sheet: &SheetRef) -> bool {
    ["BeginX", "EndX"]
        .iter()
        .all(|name| resolver.resolve(sheet, &CellAddr::direct(name)).is_some_and(|f| f.formula.cell.is_some() || f.value.cell.is_some()))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/panes/explorer/tests.rs"]
mod tests;
