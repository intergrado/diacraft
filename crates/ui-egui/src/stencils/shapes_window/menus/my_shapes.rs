//! **More Shapes › My Shapes** and a master's **Add to My Shapes** (and -5): the two submenus, and the list of My Shapes they draw.
//!
//! The list is `stencil.my_shapes`', read when a menu that holds one of the two rows is first drawn and kept while it is drawn; a command that writes to My Shapes, or that
//! opens or closes a stencil, has it read again (`app/execute.rs`). Both rows are greyed, with the engine's words, where My Shapes cannot be listed.

mod add;
mod card;
mod list;

use std::sync::Arc;

use diacraft_i18n::{reason, tl, tn};
use egui::{Context, Rect, Ui, vec2};
use serde_json::json;

use super::{Marks, kept_row, line, mark_centre, menu_width, row};
use crate::app::DiacraftApp;
use crate::files::save::Then;
use crate::help::ScreenTips as _;
use crate::stencils::MasterInfo;
use crate::window::theme::Tokens;
use crate::window::widgets::menu_scroll;
pub(crate) use card::NewStencilCard;
pub(crate) use list::MyShapesList;

/// What the Shapes window keeps of My Shapes.
#[derive(Default)]
pub(crate) struct MyShapesState {
    /// The list, while a menu that draws it is open.
    pub list: Option<Arc<MyShapesList>>,
    /// The frame in which a row last drew the list.
    used: u64,
    /// The card of Add to New Stencil, while it is open.
    pub card: Option<NewStencilCard>,
}

/// What a row of My Shapes was asked to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::stencils::shapes_window) enum MineChoice {
    /// Open the file and show its stencil.
    Open(String),
    /// Close the stencil that is open from a file.
    Close { id: String, editable: bool },
}

/// Where Add to My Shapes puts masters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::stencils::shapes_window) enum AddTo {
    /// The stencil called Favorites, made at the first use.
    Favorites,
    /// A file that is there.
    File(String),
    /// A stencil with a name the card asks for.
    New,
}

impl DiacraftApp {
    /// The list of My Shapes for the row drawn in the frame `frame`: the one the last frame drew, else read now, since no menu has held it.
    fn my_shapes_list(&mut self, frame: u64) -> Arc<MyShapesList> {
        let state = &mut self.ui.stencils.my_shapes;
        if frame.saturating_sub(state.used) > 1 {
            state.list = None;
        }
        state.used = frame;
        if let Some(list) = &state.list {
            return Arc::clone(list);
        }
        let list = Arc::new(self.read_my_shapes());
        self.ui.stencils.my_shapes.list = Some(Arc::clone(&list));
        list
    }

    /// `stencil.my_shapes`, read now.
    fn read_my_shapes(&mut self) -> MyShapesList {
        MyShapesList::of(self.session.execute("stencil.my_shapes", &json!({})))
    }

    /// The My Shapes row of More Shapes, with its submenu. → what the person chose.
    pub(super) fn my_shapes_row(&mut self, ui: &mut Ui, t: &Tokens) -> Option<MineChoice> {
        let list = self.my_shapes_list(ui.ctx().cumulative_frame_nr());
        let resp = self.submenu_row(ui, t, tl!("My Shapes"), "shapes.moreMenu.myShapes", list.problem.clone())?;
        let inner = egui::containers::menu::SubMenu::new().show(ui, &resp, |ui| {
            let width = menu_width(ui);
            let listed = menu_scroll::tall_menu(ui, t, width, |ui| self.mine_rows(ui, t, &list));
            self.note("shapes.myShapesMenu", listed.inner_rect, true);
            listed.inner
        });
        inner.and_then(|i| i.inner)
    }

    /// The Add to My Shapes row of a master's menu, with its submenu. → where the person chose to put the masters.
    pub(super) fn add_to_row(&mut self, ui: &mut Ui, t: &Tokens) -> Option<AddTo> {
        let list = self.my_shapes_list(ui.ctx().cumulative_frame_nr());
        let why = list.problem.clone().or_else(|| self.command_enabled("master.add_to_my_shapes").err().map(|why| reason(&why).into_owned()));
        let resp = self.submenu_row(ui, t, tl!("Add to My Shapes"), "shapes.tileMenu.addToMyShapes", why)?;
        let inner = egui::containers::menu::SubMenu::new().show(ui, &resp, |ui| {
            let width = menu_width(ui);
            menu_scroll::tall_menu(ui, t, width, |ui| self.target_rows(ui, t, &list)).inner
        });
        inner.and_then(|i| i.inner)
    }

    /// A row that opens a submenu, noted as `name`, greyed with the words `why` where there are any. → the row, when the submenu may open.
    fn submenu_row(&mut self, ui: &mut Ui, t: &Tokens, label: &str, name: &str, why: Option<String>) -> Option<egui::Response> {
        let resp = row(ui, t, label, why.is_none(), Marks { opens: true, told: why.is_some(), ..Marks::default() });
        self.note(name, resp.rect, why.is_none());
        match why {
            Some(why) => {
                resp.menu_tip(format!("{label} ({why})"));
                None
            }
            None => Some(resp),
        }
    }

    /// The rows of the My Shapes submenu: a tick at each open stencil.
    fn mine_rows(&mut self, ui: &mut Ui, t: &Tokens, list: &MyShapesList) -> Option<MineChoice> {
        if list.files.is_empty() {
            let resp = row(ui, t, tl!("No stencils yet"), false, Marks { told: true, ..Marks::default() });
            self.note("shapes.myShapesEmpty", resp.rect, false);
            return None;
        }
        let mut chosen = None;
        for file in &list.files {
            let marks = Marks { checked: Some(file.open.is_some()), ..Marks::default() };
            let resp = kept_row(ui, t, &file.label, marks, ("mine", &file.name));
            self.note(format!("shapes.myShapes.{}", file.label), resp.rect, true);
            if file.open.is_some() {
                let mark = Rect::from_center_size(mark_centre(resp.rect), vec2(12.0, 12.0));
                self.note(format!("shapes.myShapesOpen.{}", file.label), mark, true);
            }
            if resp.clicked() {
                chosen = Some(match &file.open {
                    Some(id) => MineChoice::Close { id: id.clone(), editable: file.editable },
                    None => MineChoice::Open(file.name.clone()),
                });
            }
        }
        self.files_left_out(ui, t, list.more, "shapes.myShapesMore");
        chosen
    }

    /// The rows of the Add to My Shapes submenu: the same files with no ticks, Favorites where there is none yet, and Add to New Stencil.
    fn target_rows(&mut self, ui: &mut Ui, t: &Tokens, list: &MyShapesList) -> Option<AddTo> {
        let mut chosen = None;
        for file in &list.files {
            let resp = kept_row(ui, t, &file.label, Marks::default(), ("target", &file.name));
            self.note(format!("shapes.addTo.{}", file.label), resp.rect, true);
            if resp.clicked() {
                chosen = Some(AddTo::File(file.name.clone()));
            }
        }
        if !list.files.iter().any(|file| file.title.eq_ignore_ascii_case("favorites")) {
            let resp = kept_row(ui, t, "Favorites", Marks::default(), ("target", "favorites"));
            self.note("shapes.addTo.Favorites", resp.rect, true);
            if resp.clicked() {
                chosen = Some(AddTo::Favorites);
            }
        }
        self.files_left_out(ui, t, list.more, "shapes.addToMore");
        line(ui, t);
        let resp = row(ui, t, tl!("Add to New Stencil..."), true, Marks::default());
        self.note("shapes.addToNew", resp.rect, true);
        if resp.clicked() {
            chosen = Some(AddTo::New);
        }
        chosen
    }

    /// The greyed last row of a list that leaves `more` files out.
    fn files_left_out(&mut self, ui: &mut Ui, t: &Tokens, more: u64, name: &str) {
        if more == 0 {
            return;
        }
        let words = tn!(more, "{n} more in the folder", "{n} more in the folder");
        let resp = row(ui, t, &words, false, Marks { told: true, ..Marks::default() });
        self.note(name, resp.rect, false);
    }

    /// What a row of the My Shapes submenu chose: the stencil is opened and shown, or closed, and one with changes is asked about first.
    pub(super) fn choose_my_stencil(&mut self, ctx: &Context, choice: MineChoice) -> diacraft_engine::Result<()> {
        match choice {
            MineChoice::Open(file) => {
                let opened = self.execute("stencil.open", &json!({ "my_shapes": file }))?;
                let id = opened.get("id").and_then(serde_json::Value::as_str).unwrap_or_default().to_owned();
                self.execute("window.stencil", &json!({ "stencil": id }))?;
            }
            MineChoice::Close { id, editable: true } => {
                egui::Popup::close_all(ctx);
                self.ask_then(ctx, Then::CloseStencil(id));
            }
            MineChoice::Close { id, editable: false } => {
                self.execute("shapes.closeStencil", &json!({ "id": id }))?;
            }
        }
        Ok(())
    }

    /// What Add to My Shapes chose for the menu of `tile`; `shown` is the stencil on view.
    pub(in crate::stencils::shapes_window) fn add_from_tile(&mut self, tile: &MasterInfo, shown: &str, to: AddTo) -> diacraft_engine::Result<()> {
        let sources = self.masters_for_my_shapes(tile, shown);
        match to {
            AddTo::Favorites => self.add_to_my_shapes(&sources, &json!("favorites")),
            AddTo::File(name) => self.add_to_my_shapes(&sources, &json!(name)),
            AddTo::New => {
                self.open_new_stencil_card(sources);
                Ok(())
            }
        }
    }
}
