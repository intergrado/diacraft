//! The shortcut menu of a part: the items that write its own rows.
//!
//! Swap Sides, Turn 45°, Join to Nearest End, Join by Next End, Let Go, Show Size Label and Properties are rows of the catalogue; which of the three items of a join a part shows follows its
//! `User.JoinEnd`. The items of the submenus of sizes hold their effect as a formula
//! that sets the Shape Data row, since a US and a metric master write other texts and a declared choice has one text for both. View is a submenu of
//! the same kind, which sets `User.View`; it stands between Swap Sides and Turn 45°.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Row, RowKey, Section, SectionKey, Sheet, Value};

use super::cells::Naming;
use super::part::SizeRow;
use super::{Branches, Part};
use crate::draw::actions::{Behaviour, Local};
use crate::draw::plumbing::TURN;
use crate::stencil::build::put_cell;
use crate::stencil::hooks::{JOIN_NEAREST, LET_GO, NEXT_END};
use crate::stencil::{ActionRow, put};

/// The row of Show Size Label.
const SHOW_SIZE: &str = "ShowSize";

const SWAP: ActionRow = ActionRow::new("SwapSides", "Swap Sides").does(Behaviour::Toggle { cell: Local::User("Swap") });
/// A joined part keeps the turn its join gives it.
const TURNED: ActionRow = ActionRow::new("Turn", "Turn 45°").does(Behaviour::Run(TURN)).disabled_when("User.JoinEnd>0");
const NEAREST: ActionRow = ActionRow::new("JoinNearest", "Join to Nearest End").does(Behaviour::Tell(JOIN_NEAREST)).hidden_when("User.JoinEnd>0");
const NEXT: ActionRow = ActionRow::new("NextEnd", "Join by Next End").does(Behaviour::Tell(NEXT_END)).hidden_when("User.JoinEnd=0");
const LET_GO_ROW: ActionRow = ActionRow::new("LetGo", "Let Go").does(Behaviour::Run(LET_GO)).hidden_when("User.JoinEnd=0");
const SIZED: ActionRow = ActionRow::new(SHOW_SIZE, "Show Size Label").does(Behaviour::Toggle { cell: Local::User("ShowSize") });
/// The Shape Data window, as the item of this name opens it on every other stencil's masters.
const PROPERTIES: ActionRow = ActionRow::new("Properties", "Properties").runs("DOCMD(1312)");

/// The menu of a pipe, of a part with two different sides, of one whose sides are alike, and of one with a single end, which has no next end.
pub(super) static PIPE: [ActionRow; 3] = [NEAREST, SIZED, PROPERTIES];
pub(super) static SIDED: [ActionRow; 7] = [SWAP, TURNED, NEAREST, NEXT, LET_GO_ROW, SIZED, PROPERTIES];
pub(super) static EVEN: [ActionRow; 6] = [TURNED, NEAREST, NEXT, LET_GO_ROW, SIZED, PROPERTIES];
pub(super) static ENDED: [ActionRow; 5] = [TURNED, NEAREST, LET_GO_ROW, SIZED, PROPERTIES];

fn truth(text: &str) -> Cell {
    Cell::with_formula(text, None).with_unit("BOOL")
}

/// A row of the menu named `name` that says `words`.
fn item(name: &str, words: &str) -> Row {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    put(&mut row.cells, "Menu", Cell::constant(Value::from_text(words)).with_unit("STR"));
    row
}

/// An item of a submenu that writes `chosen` when it is chosen and is ticked while `checked` holds.
fn choice(name: &str, words: &str, chosen: &str, checked: &str) -> Row {
    let mut row = item(name, words);
    // An action is worked out when its item is chosen, and holds 0 until then.
    put(&mut row.cells, "Action", Cell::with_formula(chosen, Some(Value::from_text("0"))));
    put(&mut row.cells, "Checked", truth(checked));
    put(&mut row.cells, "FlyoutChild", Cell::constant(Value::from_text("1")).with_unit("BOOL"));
    row
}

/// A submenu of sizes: its item, and one for each size of `list`, named by its place in the whole list. The one that `place` holds is checked. With
/// `greyed`, a comparison of `User.N` with an item's place, the items for which it holds are greyed.
fn sizes(list: &SizeRow, naming: &Naming, words: &str, place: &str, greyed: Option<&str>) -> Vec<Row> {
    let data = list.row;
    let mut rows = vec![item(&format!("{data}Menu"), words)];
    for (at, text) in naming.texts(list.from, list.to) {
        // The text of the new formula is the size in quotes.
        let chosen = format!("SETF(GetRef(Prop.{data}),\"\"\"{text}\"\"\")");
        let mut row = choice(&format!("{data}{at}"), &text, &chosen, &format!("User.{place}={at}"));
        if let Some(compare) = greyed {
            put(&mut row.cells, "Disabled", truth(&format!("User.N{compare}{at}")));
        }
        rows.push(row);
    }
    rows
}

/// The View submenu: From the Side and the part's other views, each writing `User.View`. None for a part seen from the side alone.
fn views(names: &[&str]) -> Vec<Row> {
    if names.is_empty() {
        return Vec::new();
    }
    let mut rows = vec![item("ViewMenu", "View")];
    for (at, name) in std::iter::once("From the Side").chain(names.iter().copied()).enumerate() {
        let chosen = format!("SETF(GetRef(User.View),{at})");
        rows.push(choice(&format!("View{at}"), name, &chosen, &format!("User.View={at}")));
    }
    rows
}

/// Writes the submenus of sizes ahead of the rows of the catalogue, View before Turn 45°, and the tick of Show Size Label, which follows what is
/// shown.
pub(super) fn write(part: &Part, naming: &Naming, sheet: &mut Sheet) {
    let mut section = Section::new("Actions", None);
    let mut rows = sizes(&part.size_row(), naming, "Size", "N", None);
    if let Some(second) = part.second_row() {
        // A branch larger than the run is greyed; a small end as large as the large end is greyed too.
        let (words, greyed) = if part.branches == Branches::Small { ("Small End Size", "<=") } else { ("Branch Size", "<") };
        rows.extend(sizes(&second, naming, words, "M", Some(greyed)));
    }
    for row in rows {
        section.append_row(Arc::new(row));
    }
    // The name is one of the model's own, so the sheet finds or makes the section.
    if let Ok(held) = sheet.section_mut(&SectionKey::new("Actions", None)) {
        let mut seen = views(part.views());
        for row in held.rows.iter() {
            if row.name.as_deref() == Some(TURNED.row) {
                seen.drain(..).for_each(|row| section.append_row(Arc::new(row)));
            }
            section.append_row(Arc::clone(row));
        }
        *held = section;
    }
    put_cell(sheet, &CellAddr::in_row("Actions", None, RowKey::name(SHOW_SIZE), "Checked"), truth("User.ShowSize"));
}
