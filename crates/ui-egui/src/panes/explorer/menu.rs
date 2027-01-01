//! The right-click menus of Drawing Explorer's rows: the drawing's Properties..., Protect Document... and Show ShapeSheet; a pages folder's
//! Insert Page... and Reorder Pages...; a page's Page Setup..., Ruler & Grid..., Delete Page and Show ShapeSheet; a shape's Shape Data..., Layer..., Delete Shape, Show ShapeSheet and Rename;
//! a Layers folder's Layer Properties...; a layer's Visible, Active, Delete Layer and Rename; the Styles folder's Define Styles...; a style's Define Styles..., Delete Style and Show ShapeSheet;
//! the Masters folder's New Master... and Show Document Stencil; a master's rows (`menu/master.rs`); those of the patterns (`pattern_menu.rs`). Every row is a command, and one that cannot run now is gray with the reason. A right click on a shape's row picks
//! the shape first, as a click does, so that the commands that work on the selection work on it.

mod master;

use diacraft_engine::draw::is_built_in_style;
use diacraft_i18n::{reason, tc, tl};
use egui::{Align2, Response, Sense, Stroke, Ui, pos2, vec2};
use serde_json::{Value, json};

use super::Branch;
use super::pattern_menu::{PatternChoice, PatternMenu};
use super::sheet_of::SheetOf;
use super::tree::{Node, Tree};
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::edit::keyboard::keyboard_menu::{MenuAgain, opened_again};
use crate::help::ScreenTips as _;
use crate::panes::title::{fitted, tip_when_cut};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, label_colour, paint_button_bg};

/// The width of a row's menu, in points.
const MENU_WIDTH: f32 = 200.0;

/// What a row's menu is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RowMenu {
    Drawing,
    /// The Foreground Pages folder, or the Background Pages one.
    Pages {
        background: bool,
    },
    Page(u32),
    /// A page's Layers folder.
    Layers(u32),
    Shape {
        page: u32,
        id: u32,
    },
    Layer {
        page: u32,
        ix: u32,
    },
    /// The Styles folder.
    Styles,
    Style(u32),
    /// The Masters folder.
    Masters,
    /// A folder of patterns, or a pattern (`pattern_menu.rs`).
    Patterns(PatternMenu),
    /// A master's, which has its sheet alone.
    Sheet(SheetOf),
}

/// A row of a menu that was chosen, on the menu of which row of the tree (none for the drawing's).
#[derive(Clone, Copy, Debug)]
pub(super) struct Chosen {
    choice: Choice,
    menu: RowMenu,
    node: Option<Node>,
}

/// What a row of a menu does.
#[derive(Clone, Copy, Debug)]
enum Choice {
    Sheet(SheetOf),
    Properties,
    InsertPage { background: bool },
    ReorderPages,
    PageSetup(u32),
    RulerGrid(u32),
    DeletePage(u32),
    LayerProperties(u32),
    ShapeData,
    AssignLayer,
    Delete,
    Rename,
    Visible(bool),
    Active(bool),
    DeleteLayer,
    ProtectDocument,
    DefineStyles(Option<u32>),
    DeleteStyle(u32),
    DocumentStencil,
    NewMaster,
    Pattern(PatternChoice),
}

/// How a row is drawn and whether it can run.
struct MenuRow<'a> {
    /// The name `ui.elements` calls it after `explorer.menu.`.
    id: &'a str,
    words: &'a str,
    verdict: Result<(), String>,
    /// For a row that switches something, whether it is on.
    checked: Option<bool>,
}

/// A row of a menu that switches nothing: what it does, its name in `ui.elements`, its words and whether it can run.
type MenuChoice<'a> = (Choice, &'a str, &'a str, Result<(), String>);

impl RowMenu {
    pub(super) fn of(node: Node) -> Option<RowMenu> {
        match node {
            Node::Shape { page, id } | Node::LayerShape { page, id, .. } => Some(RowMenu::Shape { page, id }),
            Node::Layer { page, ix } => Some(RowMenu::Layer { page, ix }),
            Node::Layers(page) => Some(RowMenu::Layers(page)),
            Node::Page(id) => Some(RowMenu::Page(id)),
            Node::Branch(Branch::ForegroundPages) => Some(RowMenu::Pages { background: false }),
            Node::Branch(Branch::BackgroundPages) => Some(RowMenu::Pages { background: true }),
            Node::Branch(Branch::Styles) => Some(RowMenu::Styles),
            Node::Branch(Branch::Masters) => Some(RowMenu::Masters),
            Node::Style(id) => Some(RowMenu::Style(id)),
            node => SheetOf::of(node).map(RowMenu::Sheet),
        }
    }
}

impl DiacraftApp {
    /// Draws the menu of the row whose response is `resp`. `node` is none for the drawing's row. → what was chosen in it, which is done when every row is drawn.
    pub(super) fn row_menu(&mut self, resp: &Response, tree: &Tree, node: Option<Node>) -> Option<Chosen> {
        let pattern = node.and_then(|node| PatternMenu::of(self.session().document(), node)).map(RowMenu::Patterns);
        let menu = pattern.or_else(|| node.map_or(Some(RowMenu::Drawing), RowMenu::of))?;
        let t = Tokens::get(&resp.ctx);
        let mut chosen = None;
        let popup = egui::Popup::context_menu(resp);
        let popup = opened_again(popup, resp, &mut self.ui.panes.explorer.menu);
        popup.show(|ui| {
            ui.set_width(MENU_WIDTH);
            chosen = match menu {
                RowMenu::Drawing => self.drawing_menu(ui, &t),
                RowMenu::Pages { background } => self.pages_menu(ui, &t, background),
                RowMenu::Page(id) => self.page_menu(ui, &t, id),
                RowMenu::Layers(page) => self.layers_menu(ui, &t, page),
                RowMenu::Shape { .. } => self.shape_menu(ui, &t, menu, node),
                RowMenu::Layer { page, ix } => self.layer_menu(ui, &t, tree, page, ix),
                RowMenu::Styles => self.styles_menu(ui, &t),
                RowMenu::Style(id) => self.style_menu(ui, &t, id),
                RowMenu::Masters => self.masters_menu(ui, &t),
                RowMenu::Patterns(menu) => {
                    let rows = self.pattern_menu_rows(menu).into_iter();
                    self.rows_at_left(ui, &t, rows.map(|(choice, id, words, verdict)| (Choice::Pattern(choice), id, words, verdict)))
                }
                RowMenu::Sheet(of) => self.style_or_master_menu(ui, &t, of),
            };
        });
        chosen.map(|choice| Chosen { choice, menu, node })
    }

    fn drawing_menu(&mut self, ui: &mut Ui, t: &Tokens) -> Option<Choice> {
        let properties = (Choice::Properties, "properties", tl!("Properties..."), self.command_enabled("window.backstage"));
        let protect = (Choice::ProtectDocument, "protect", tl!("Protect Document..."), self.command_enabled("window.protectDocument"));
        self.rows_at_left(ui, t, [properties, protect, sheet_row(SheetOf::Document)])
    }

    fn styles_menu(&mut self, ui: &mut Ui, t: &Tokens) -> Option<Choice> {
        let row = (Choice::DefineStyles(None), "definestyles", tl!("Define Styles..."), self.command_enabled("window.defineStyles"));
        self.rows_at_left(ui, t, [row])
    }

    fn style_menu(&mut self, ui: &mut Ui, t: &Tokens, id: u32) -> Option<Choice> {
        let rows = [
            (Choice::DefineStyles(Some(id)), "definestyles", tl!("Define Styles..."), self.command_enabled("window.defineStyles")),
            (Choice::DeleteStyle(id), "deletestyle", tl!("Delete Style"), self.delete_style_verdict(id)),
            sheet_row(SheetOf::Style(id)),
        ];
        self.rows_at_left(ui, t, rows)
    }

    /// Why the style `id` cannot be deleted, when it cannot: Protect Document's Styles box, or a built-in one stays.
    fn delete_style_verdict(&self, id: u32) -> Result<(), String> {
        self.styles_verdict()?;
        let built_in = self.session().document().is_some_and(|doc| doc.styles.iter().any(|s| s.id == id && is_built_in_style(s)));
        if built_in {
            return Err("A built-in style is not deleted.".to_owned());
        }
        self.command_enabled("style.delete")
    }

    fn masters_menu(&mut self, ui: &mut Ui, t: &Tokens) -> Option<Choice> {
        let new = self.masters_verdict().and_then(|()| self.command_enabled("window.masterProperties"));
        let new = MenuRow { id: "newmaster", words: tl!("New Master..."), verdict: new, checked: None };
        let new = self.menu_row(ui, t, new, 26.0).then_some(Choice::NewMaster);
        let row = MenuRow {
            id: "documentstencil",
            words: tl!("Show Document Stencil"),
            verdict: self.command_enabled("window.documentStencil"),
            checked: Some(self.document_stencil_shown()),
        };
        new.or(self.menu_row(ui, t, row, 26.0).then_some(Choice::DocumentStencil))
    }

    fn pages_menu(&mut self, ui: &mut Ui, t: &Tokens, background: bool) -> Option<Choice> {
        let rows = [
            (Choice::InsertPage { background }, "insertpage", tl!("Insert Page..."), self.command_enabled("window.pageSetup")),
            (Choice::ReorderPages, "reorderpages", tl!("Reorder Pages..."), self.command_enabled("window.reorderPages")),
        ];
        self.rows_at_left(ui, t, rows)
    }

    fn page_menu(&mut self, ui: &mut Ui, t: &Tokens, id: u32) -> Option<Choice> {
        let rows = [
            (Choice::PageSetup(id), "pagesetup", tl!("Page Setup..."), self.command_enabled("window.pageSetup")),
            (Choice::RulerGrid(id), "rulergrid", tl!("Ruler & Grid..."), self.command_enabled("window.rulerGrid")),
            (Choice::DeletePage(id), "deletepage", tl!("Delete Page"), self.delete_page_verdict(id)),
            sheet_row(SheetOf::Page(id)),
        ];
        self.rows_at_left(ui, t, rows)
    }

    fn layers_menu(&mut self, ui: &mut Ui, t: &Tokens, page: u32) -> Option<Choice> {
        let row = (Choice::LayerProperties(page), "layerproperties", tl!("Layer Properties..."), self.command_enabled("window.layerProperties"));
        self.rows_at_left(ui, t, [row])
    }

    fn shape_menu(&mut self, ui: &mut Ui, t: &Tokens, menu: RowMenu, node: Option<Node>) -> Option<Choice> {
        let RowMenu::Shape { page, id } = menu else { return None };
        // Why the row's shape was not selected, when the right click could not select it: what needs it selected says so.
        let refused = self.ui.panes.explorer.refused.as_ref().filter(|(of, _)| Some(*of) == node).map(|(_, why)| why.clone());
        let needs = |app: &DiacraftApp, command: &str| refused.clone().map_or_else(|| app.command_enabled(command), Err);
        let rows = [
            (Choice::ShapeData, "data", tc!("ribbon", "Shape Data..."), needs(self, "window.pane")),
            (Choice::AssignLayer, "layer", tl!("Layer..."), needs(self, "window.assignLayer")),
            (Choice::Delete, "delete", tl!("Delete Shape"), needs(self, "shape.delete")),
            sheet_row(SheetOf::Shape { page, id }),
            (Choice::Rename, "rename", tl!("Rename"), self.command_enabled("window.explorerRename")),
        ];
        self.rows_at_left(ui, t, rows)
    }

    /// The rows of a menu that switches nothing, in their order. → what was chosen.
    fn rows_at_left<'a>(&mut self, ui: &mut Ui, t: &Tokens, rows: impl IntoIterator<Item = MenuChoice<'a>>) -> Option<Choice> {
        let mut chosen = None;
        for (choice, id, words, verdict) in rows {
            if self.menu_row(ui, t, MenuRow { id, words, verdict, checked: None }, 12.0) {
                chosen = Some(choice);
            }
        }
        chosen
    }

    fn layer_menu(&mut self, ui: &mut Ui, t: &Tokens, tree: &Tree, page: u32, ix: u32) -> Option<Choice> {
        let layer = tree.layer(page, ix)?;
        let (visible, active, lock) = (layer.visible, layer.active, layer.lock);
        let set = self.command_enabled("layer.set");
        // The engine refuses it in these words.
        let can_be_active = set.clone().and_then(|()| if lock && !active { Err("a locked layer cannot be active".to_owned()) } else { Ok(()) });
        let rows = [
            (Choice::Visible(!visible), "visible", tc!("dialog.layers", "Visible"), set, Some(visible)),
            (Choice::Active(!active), "active", tc!("dialog.layers", "Active"), can_be_active, Some(active)),
            (Choice::DeleteLayer, "deletelayer", tl!("Delete Layer"), self.command_enabled("layer.delete"), None),
            (Choice::Rename, "rename", tl!("Rename"), self.command_enabled("window.explorerRename"), None),
        ];
        let mut chosen = None;
        for (choice, name, words, verdict, checked) in rows {
            if self.menu_row(ui, t, MenuRow { id: name, words, verdict, checked }, 26.0) {
                chosen = Some(choice);
            }
        }
        chosen
    }

    /// One row of a menu, its words at `inset` from the left. A row that cannot run is gray and says why in its tooltip. → whether it was chosen.
    fn menu_row(&mut self, ui: &mut Ui, t: &Tokens, row: MenuRow<'_>, inset: f32) -> bool {
        let enabled = row.verdict.is_ok();
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), if enabled { Sense::click() } else { Sense::hover() });
        match row.checked {
            Some(on) => widgets::name_toggle(&resp, enabled, on, row.words),
            None => widgets::name_button(&resp, enabled, row.words),
        }
        paint_button_bg(ui, rect, &resp, enabled, false, t, 3);
        let colour = label_colour(t, enabled);
        if row.checked == Some(true) {
            let c = pos2(rect.left() + 12.0, rect.center().y);
            let pen = Stroke::new(1.5, colour);
            ui.painter().line_segment([c + vec2(-4.0, 0.0), c + vec2(-1.0, 3.5)], pen);
            ui.painter().line_segment([c + vec2(-1.0, 3.5), c + vec2(5.0, -3.5)], pen);
        }
        let font = theme::font(size::LABEL);
        let shown = fitted(ui, row.words, &font, rect.width() - inset - 8.0);
        ui.painter().text(pos2(rect.left() + inset, rect.center().y), Align2::LEFT_CENTER, &shown, font, colour);
        self.note(format!("explorer.menu.{}", row.id), rect, enabled);
        let resp = match &row.verdict {
            Err(why) => resp.menu_tip(format!("{} ({})", row.words, reason(why))),
            Ok(()) => tip_when_cut(resp, &shown, row.words),
        };
        let chosen = enabled && resp.clicked();
        if chosen {
            ui.close();
        }
        chosen
    }

    pub(super) fn menu_chose(&mut self, chosen: Chosen) {
        let Chosen { choice, menu, node } = chosen;
        // Show ShapeSheet and Rename of a pattern are those of any master.
        let choice = match choice {
            Choice::Pattern(PatternChoice::Sheet(id)) => Choice::Sheet(SheetOf::Master(id)),
            Choice::Pattern(PatternChoice::Rename(_)) => Choice::Rename,
            choice => choice,
        };
        let done = match (choice, menu) {
            (Choice::Pattern(choice), _) => match self.pattern_chose(choice) {
                Some(done) => done,
                None => return,
            },
            (Choice::Sheet(of), _) => self.show_sheet_of(of),
            (Choice::Properties, _) => self.execute("window.backstage", &json!({"page": "Info"})),
            (Choice::InsertPage { background }, _) => {
                let new = if background { "background" } else { "foreground" };
                self.execute("window.pageSetup", &json!({"tab": "Page Properties", "new": new}))
            }
            (Choice::ReorderPages, _) => self.execute("window.reorderPages", &json!({})),
            (Choice::PageSetup(page), _) => self.execute("window.pageSetup", &json!({"tab": "Page Size", "page": page})),
            (Choice::RulerGrid(page), _) => self.execute_on_page(page, "window.rulerGrid"),
            (Choice::DeletePage(page), _) => self.delete_page_and_say(page).map(|()| Value::Null),
            (Choice::LayerProperties(page), _) => self.execute_on_page(page, "window.layerProperties"),
            (Choice::ShapeData, _) => self.execute("window.pane", &json!({"pane": "shape_data", "shown": true})),
            (Choice::AssignLayer, _) => self.execute("window.assignLayer", &json!({})),
            (Choice::Delete, _) => {
                self.delete_selected_whole();
                return;
            }
            (Choice::Rename, _) => match node {
                Some(node) => self.open_name_box(node),
                None => return,
            },
            (Choice::Visible(on), RowMenu::Layer { page, ix }) => self.execute("layer.set", &json!({"page": page, "layer": ix, "visible": on})),
            (Choice::Active(on), RowMenu::Layer { page, ix }) => self.execute("layer.set", &json!({"page": page, "layer": ix, "active": on})),
            (Choice::DeleteLayer, RowMenu::Layer { page, ix }) => {
                let done = self.execute("layer.delete", &json!({"page": page, "layer": ix}));
                if done.is_ok() {
                    // The layers after it move up, and a row that was open would be another's.
                    self.ui.panes.explorer.close_layers(page);
                }
                done
            }
            (Choice::Visible(_) | Choice::Active(_) | Choice::DeleteLayer, _) => return,
            (Choice::ProtectDocument, _) => self.execute("window.protectDocument", &json!({})),
            (Choice::DefineStyles(style), _) => {
                let params = style.map_or_else(|| json!({}), |style| json!({"style": style}));
                self.execute("window.defineStyles", &params)
            }
            (Choice::DeleteStyle(id), _) => self.execute("style.delete", &json!({"id": id})),
            (Choice::DocumentStencil, _) => self.execute("window.documentStencil", &json!({})),
            (Choice::NewMaster, _) => self.execute("window.masterProperties", &json!({"stencil": "document"})),
        };
        if let Err(e) = done {
            self.say_failure(&e);
        }
    }

    /// Runs a command that opens on the page on view, on page `page`, which is shown first.
    fn execute_on_page(&mut self, page: u32, command: &str) -> diacraft_engine::Result<Value> {
        if self.current_page() != Some(page) {
            self.execute("page.select", &json!({"id": page}))?;
        }
        self.execute(command, &json!({}))
    }

    fn show_sheet_of(&mut self, of: SheetOf) -> diacraft_engine::Result<Value> {
        let params = match of {
            SheetOf::Document => json!({"of": "document"}),
            SheetOf::Page(id) => json!({"of": "page", "page": id}),
            SheetOf::Shape { page, id } => json!({"of": "shape", "page": page, "id": id}),
            SheetOf::Style(id) => json!({"of": "style", "style": id}),
            SheetOf::Master(id) => {
                // The master's first top-level shape that is not deleted, where its cells are; a master with none has its page sheet.
                let shape = self.session().document().and_then(|d| d.master(id)).and_then(|m| m.shapes.iter().find(|s| !s.del).map(|s| s.id));
                match shape {
                    Some(shape) => json!({"of": "master", "master": id, "id": shape}),
                    None => json!({"of": "master", "master": id}),
                }
            }
        };
        self.execute("window.shapesheet", &params)
    }

    /// The right click, or the Menu key, on a shape's row picks the shape, as a click does: the menu's rows work on it.
    pub(super) fn pick_for_menu(&mut self, node: Node) {
        let (Node::Shape { page, id } | Node::LayerShape { page, id, .. }) = node else { return };
        match self.execute("window.explorerPick", &json!({"id": id, "page": page})) {
            Ok(_) => self.ui.panes.explorer.refused = None,
            Err(e) => {
                self.ui.panes.explorer.refused = Some((node, refusal_words(&e)));
                self.say_failure(&e);
            }
        }
    }

    /// Shift+F10 or the Menu key on the row with the keyboard: its menu opens under it, as a right click opens it.
    pub(super) fn open_row_menu_by_key(&mut self, ctx: &egui::Context, node: Option<Node>, row: (egui::Id, egui::Rect)) {
        if let Some(node) = node {
            self.pick_for_menu(node);
        }
        self.ui.panes.explorer.menu = Some(MenuAgain { widget: row.0, at: row.1.left_bottom(), fresh: true, after: false });
        ctx.request_repaint();
    }
}

/// The row of a menu that opens the ShapeSheet of `of`.
fn sheet_row(of: SheetOf) -> MenuChoice<'static> {
    (Choice::Sheet(of), "sheet", tc!("ribbon", "Show ShapeSheet"), Ok(()))
}
