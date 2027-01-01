//! A shape's shortcut menu: the rows of its `Actions` section as a menu shows them, and which of them DiaCraft runs (ours).
//!
//! **No formula of a menu row is worked out to build the menu, and no code of a file is run.** An item runs a behaviour that its built-in master declares (`own`) when the
//! row holds no formula or the one the declaration gives. Any other item runs when its `Action` formula sets cells, follows a link or goes to a page, is the one call `OPENGROUPWIN()` on a
//! group, or is the one call `DOCMD(<id>)` with a number that [`Effect::of_command_id`] has a command of ours for (`formula` walks it; `set_cells` runs it when the item is chosen). Every other
//! item is listed and refused in words.
//!
//! **The menu** ([`menu`]). A row that is `Invisible` or has no text is left out. The rows go by `SortKey` (as text in any letter case, 10 before 2, an empty key first,
//! equal keys in row order). A row with `FlyoutChild` stands in the submenu of the nearest row above it that has none, and is left out with it (`tree`). The items whose text starts with a
//! percent sign are last on the menu or in their submenu (`label` reads the marks). At most [`MAX_ACTIONS`] rows are read: a shape with more is refused in words.
//! A row with a `TagName` stands in the menu of the tags of that name, or in none ([`menus`], [`page_menus`]); [`menu`] and [`page_menu`] hold it while action tags are off.

pub(crate) mod apply;
pub(crate) mod follow;
mod formula;
mod item;
mod label;
mod own;
mod reason;
pub(crate) mod set_cells;
mod tags;

#[cfg(any(test, feature = "test-support"))]
pub use crate::test_support::actions as testing;
pub use item::Item;
pub use label::AccessKey;
pub use own::{Behaviour, Bound, Dialog, Handler, Literal, Local, MAX_STEP, Maker, RowBehaviour, Teller, drop_dialog, own_dialog_names, row_dialog};
pub use reason::Reason;
pub use tags::{ActionTag, MAX_TAGS, PageTag, SheetTag, Shows, page_has_tags, page_sheet_tags, page_tags, shape_tags};

use std::collections::HashMap;

use diacraft_doc::{Document, FormulaSlot, Resolver, RowKey, SectionKey, ShapeType, SheetRef};
use diacraft_formula::Formula;
use diacraft_sort::SharedSort as _;

use crate::draw::container::{Band, Holders};
use crate::draw::worked::{RowView, Worked};
use crate::draw::{Problem, require_page, require_shape};
pub(crate) use own::{builtin_at, declared_rows_of, row_of};

/// The most `Actions` rows a shape's menu is read from.
pub const MAX_ACTIONS: usize = 256;
/// The most characters of a row's menu text.
const MAX_TEXT_CHARS: usize = 256;
/// The most bytes of an `Action` formula that is held against the one a declaration gives.
const MAX_DECLARED_BYTES: usize = 256;
/// The most parts of formulas one menu looks at. The parser's own limit for one formula is an eighth of it; the menu of a file made to be slow ends here.
const MAX_MENU_NODES: usize = 1 << 20;

/// What a menu item does, of the things DiaCraft has a command for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// The formula's `SETF` calls write cells of the drawing.
    SetCells,
    /// The formula follows a link or goes to a page (`HYPERLINK`, `GOTOPAGE`): a window goes there, and a program is told where.
    Follow,
    /// The Shape Data window (`DOCMD(1312)`). It writes nothing: the window opens it.
    ShapeData,
    /// The window of the group (`OPENGROUPWIN()`), where its members stand alone. It writes nothing: the window opens it.
    GroupWindow,
    FlipVertical,
    FlipHorizontal,
    BringForward,
    BringToFront,
    SendBackward,
    SendToBack,
    /// The Info page of the File view (`DOCMD(1009)`).
    DocumentProperties,
    /// The Field dialog (`DOCMD(1032)`).
    Field,
    /// The Line section of the Format Shape pane (`DOCMD(1065)`).
    FormatLine,
    /// The Text dialog on its Font tab (`DOCMD(1067)`).
    FormatText,
    /// The Page Setup dialog (`DOCMD(1076)`).
    PageSetup,
    /// The Text Tool (`DOCMD(1227)`).
    TextTool,
    /// The view takes the width of the page (`DOCMD(1496)`).
    PageWidth,
    /// The Hyperlinks dialog (`DOCMD(1585)` and `DOCMD(1619)`).
    Hyperlinks,
    /// A new lane before a lane, or a new phase before a phase (`DOCMD(2270)`).
    InsertBefore,
}

/// What `DOCMD(2270)` makes a new one before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Banded {
    Lane,
    Phase,
}

/// A sort key as it is ordered: its text in any letter case, an empty key first.
#[derive(Clone, Debug)]
struct Key(String);

/// A row as the menu is made from it.
struct Row {
    /// The row is `Invisible`, or has no text: no menu shows it.
    hidden: bool,
    /// The row stands in the submenu of the nearest row above it that does not.
    flyout: bool,
    /// The row's own cell that keeps it from being chosen, whatever its formula.
    held: Option<Reason>,
    /// The row's `TagName`: blank for a row of the shape's own menu, else the tag whose menu it is on.
    tag: String,
    key: Key,
    item: Item,
    /// The rows of its submenu, once they are grouped.
    under: Vec<Row>,
}

/// A shape's or a page's menus while its action tags show: its own, which holds no row with a `TagName`, and one for each tag.
pub struct Menus {
    pub own: Vec<Item>,
    pub tags: Vec<(ActionTag, Vec<Item>)>,
}

impl Effect {
    /// Whether the command works on a shape, so that the menu of a page's own rows cannot call it.
    pub fn needs_shape(self) -> bool {
        !matches!(
            self,
            Effect::SetCells
                | Effect::Follow
                | Effect::ShapeData
                | Effect::DocumentProperties
                | Effect::PageSetup
                | Effect::TextTool
                | Effect::PageWidth
        )
    }

    /// The effect of the application command `id`, for the ids name that DiaCraft has a command for.
    pub fn of_command_id(id: u32) -> Option<Effect> {
        Some(match id {
            1009 => Effect::DocumentProperties,
            1032 => Effect::Field,
            1045 => Effect::BringForward,
            1046 => Effect::BringToFront,
            1047 => Effect::SendBackward,
            1048 => Effect::SendToBack,
            1057 => Effect::FlipVertical,
            1058 => Effect::FlipHorizontal,
            1065 => Effect::FormatLine,
            1067 => Effect::FormatText,
            1076 => Effect::PageSetup,
            1227 => Effect::TextTool,
            1312 => Effect::ShapeData,
            1496 => Effect::PageWidth,
            1585 | 1619 => Effect::Hyperlinks,
            2270 => Effect::InsertBefore,
            _ => return None,
        })
    }

    /// The word a command answers.
    pub fn word(self) -> &'static str {
        match self {
            Effect::SetCells => "set_cells",
            Effect::Follow => "follow_link",
            Effect::ShapeData => "shape_data",
            Effect::GroupWindow => "group_window",
            Effect::FlipVertical => "flip_vertical",
            Effect::FlipHorizontal => "flip_horizontal",
            Effect::BringForward => "bring_forward",
            Effect::BringToFront => "bring_to_front",
            Effect::SendBackward => "send_backward",
            Effect::SendToBack => "send_to_back",
            Effect::DocumentProperties => "document_properties",
            Effect::Field => "field",
            Effect::FormatLine => "format_line",
            Effect::FormatText => "format_text",
            Effect::PageSetup => "page_setup",
            Effect::TextTool => "text_tool",
            Effect::PageWidth => "page_width",
            Effect::Hyperlinks => "hyperlinks",
            Effect::InsertBefore => "insert_before",
        }
    }
}

/// Whether the formula of a row is the one a declaration gives: as written, without the white space at its ends and one leading `=`.
fn same_formula(declared: &str, held: &str) -> bool {
    let plain = |text: &'_ str| {
        let text = text.trim();
        text.strip_prefix('=').unwrap_or(text).trim().to_owned()
    };
    declared.len() <= MAX_DECLARED_BYTES && held.len() <= MAX_DECLARED_BYTES && plain(declared) == plain(held)
}

fn cut(text: &str) -> String {
    text.chars().take(MAX_TEXT_CHARS).collect()
}

fn truth(row: &RowView<'_, '_>, name: &str) -> bool {
    row.number(name).is_some_and(|n| n != 0.0) || row.text(name).is_some_and(|t| t.trim().eq_ignore_ascii_case("true"))
}

fn order(a: &Key, b: &Key) -> std::cmp::Ordering {
    a.0.cmp(&b.0)
}

fn sort_key(text: &str) -> Key {
    Key(cut(text.trim()).to_lowercase())
}

/// Whether the shape `id` of `page` is a lane or a phase of a flowchart or a pool.
pub(crate) fn band_of(doc: &Document, page: u32, id: u32) -> Option<Banded> {
    let holders = Holders::read(doc, page).ok()?;
    if matches!(holders.band(id), Ok(Band::Lane(_))) {
        return Some(Banded::Lane);
    }
    holders.is_phase(id).is_ok_and(|phase| phase).then_some(Banded::Phase)
}

/// What an item with the formula `formula` does, or why it cannot be chosen, where no declaration is the row's. `on_group` says that the shape is a group. `unfit` says why the sheet cannot
/// take a command of the formula, if it cannot.
fn asked(
    formula: Option<&Formula>,
    held: Option<Reason>,
    on_group: bool,
    nodes: &mut usize,
    unfit: &dyn Fn(u32, Effect) -> Option<Reason>,
) -> (Option<Effect>, Option<Reason>) {
    let Some(formula) = formula else { return (None, Some(Reason::NoCommand)) };
    match formula::runs(formula, nodes) {
        Ok(runs) if runs.effect() == Effect::GroupWindow && !on_group => (None, Some(held.unwrap_or(Reason::NoGroup))),
        Ok(runs) => match formula::commands(formula).into_iter().find_map(|(number, effect)| unfit(number, effect)) {
            Some(reason) => (None, Some(held.unwrap_or(reason))),
            None => (Some(runs.effect()), held),
        },
        Err(reason) => (None, Some(held.unwrap_or(reason))),
    }
}

/// Every row of the menu of shape `id` of `page`, or with no `id` of the page's own sheet, hidden rows too, in row order.
fn rows(doc: &Document, page: u32, id: Option<u32>) -> Result<Vec<Row>, Problem> {
    let sheet = sheet_of(doc, page, id)?;
    let on_group = matches!(&sheet, SheetRef::Shape(at) if doc.shape(at).is_some_and(|shape| shape.kind == ShapeType::Group));
    let section = SectionKey::new("Actions", None);
    let res = Resolver::new(doc);
    let found = match res.effective_rows_within(&sheet, &section, MAX_ACTIONS) {
        None => return Ok(Vec::new()),
        Some(Err(n)) => {
            return Err(Problem::failed(match id {
                Some(_) => format!("the shape's Actions section has {n} rows, and at most {MAX_ACTIONS} are read"),
                None => format!("the page's Actions section has {n} rows, and at most {MAX_ACTIONS} are read"),
            }));
        }
        Some(Ok(rows)) => rows,
    };
    let worked = Worked::new(doc);
    let declared = id.map_or_else(Vec::new, |id| own::declared_rows_of(doc, page, id));
    let band = std::cell::OnceCell::new();
    let unfit = |number: u32, effect: Effect| match id {
        None => effect.needs_shape().then_some(Reason::NeedsShape(number)),
        // DiaCraft has no command that makes a new item of another list.
        Some(id) => {
            (effect == Effect::InsertBefore && band.get_or_init(|| band_of(doc, page, id)).is_none()).then_some(Reason::UnknownCommand(number))
        }
    };
    let mut nodes = MAX_MENU_NODES;
    let mut out = Vec::with_capacity(found.len());
    for effective in &found {
        let RowKey::Name(name) = &effective.key else { continue };
        let row = worked.row(&sheet, &section, effective);
        let menu = cut(&row.text("Menu").unwrap_or_default());
        // The formula where the sheet finds it, as it is written; `No Formula` and a constant of 0 are no command (the default does nothing).
        let formula = match row.found("Action").and_then(|r| r.formula.cell).map(|c| &c.formula) {
            Some(FormulaSlot::Local(formula)) => Some(&**formula).filter(|f| !matches!(f.source.trim(), "" | "0")),
            _ => None,
        };
        // The declaration is the row's where the row holds no formula of its own, or the very one the declaration gives.
        let mine = own::row_of(&declared, name)
            .filter(|d| formula.is_none_or(|held| d.formula.is_some_and(|given| same_formula(given, held.source.trim()))));
        let held =
            [("Disabled", Reason::Disabled), ("ReadOnly", Reason::ReadOnly)].into_iter().find(|(cell, _)| truth(&row, cell)).map(|(_, why)| why);
        let (effect, why) = if mine.is_some() { (None, held) } else { asked(formula, held, on_group, &mut nodes, &unfit) };
        let marked = label::read(&menu);
        let item = Item {
            row: name.to_string(),
            at_bottom: marked.at_bottom,
            label: marked.label,
            access: marked.access,
            // A choice whose row holds no `Checked` cell is checked while its cell holds its value.
            checked: match (id, mine.map(|d| d.behaviour)) {
                (Some(id), Some(Behaviour::Choose { cell, value }))
                    if !row.found("Checked").is_some_and(|c| c.value.cell.is_some() || c.formula.cell.is_some()) =>
                {
                    apply::holds(doc, page, id, cell, value)?
                }
                _ => truth(&row, "Checked"),
            },
            begins_group: marked.separator || truth(&row, "BeginGroup"),
            effect,
            own: mine.map(|d| d.behaviour.word()),
            why,
            menu,
            submenu: Vec::new(),
        };
        let key = sort_key(&row.text("SortKey").unwrap_or_default());
        let hidden = truth(&row, "Invisible") || item.label.is_empty();
        let tag = cut(&row.text("TagName").unwrap_or_default());
        out.push(Row { hidden, flyout: truth(&row, "FlyoutChild"), held, tag, key, item, under: Vec::new() });
    }
    Ok(out)
}

/// **The menu tree**. Which of the two steps comes first is decided here alone, and each works in either place: the rows go in the order of their sort keys, then
/// those of a submenu under the nearest row above them, in that order, that is in none.
fn tree(mut rows: Vec<Row>) -> Vec<Item> {
    sort(&mut rows);
    rows = grouped(rows);
    shown(rows)
}

/// Puts `rows` in the order of their sort keys, equal keys in the order they came in, and the rows under each of them likewise.
fn sort(rows: &mut [Row]) {
    for row in &mut *rows {
        row.under.shared_sort_by(|a, b| order(&a.key, &b.key));
    }
    rows.shared_sort_by(|a, b| order(&a.key, &b.key));
}

/// Puts each row of a submenu under the nearest row above it that is in none. A row with no such row above it stays on the menu.
fn grouped(rows: Vec<Row>) -> Vec<Row> {
    let mut tops: Vec<Row> = Vec::new();
    for row in rows {
        match tops.last_mut().filter(|top| row.flyout && !top.flyout) {
            Some(top) => top.under.push(row),
            None => tops.push(row),
        }
    }
    tops
}

/// The items of `rows`: a hidden row is left out with the rows under it, and those that stand at the bottom come last.
fn shown(rows: Vec<Row>) -> Vec<Item> {
    let (bottom, rest): (Vec<Row>, Vec<Row>) = rows.into_iter().filter(|row| !row.hidden).partition(|row| row.item.at_bottom);
    rest.into_iter().chain(bottom).map(|row| with_submenu(row.item, row.held, shown(row.under))).collect()
}

/// `item` with the submenu `children`. An item with one runs nothing itself, so only its own cells keep it from opening (`held`), and then nothing inside can be chosen either.
fn with_submenu(mut item: Item, held: Option<Reason>, mut children: Vec<Item>) -> Item {
    if children.is_empty() {
        return item;
    }
    if held.is_some() {
        for child in &mut children {
            child.why = held;
        }
    }
    item.effect = None;
    item.own = None;
    item.why = held;
    item.submenu = children;
    item
}

/// The sheet whose rows a menu is made of: that of the shape `id` of `page`, or with no `id` the page's own.
fn sheet_of(doc: &Document, page: u32, id: Option<u32>) -> Result<SheetRef, Problem> {
    match id {
        Some(id) => Ok(SheetRef::Shape(require_shape(doc, page, id)?)),
        None => require_page(doc, page).map(|()| SheetRef::Page(page)),
    }
}

/// The menu of every row of shape `id` on `page`, a tag's too, in the order it shows, each item with those of its submenu: the shape's menu while action tags are off.
pub fn menu(doc: &Document, page: u32, id: u32) -> Result<Vec<Item>, Problem> {
    Ok(tree(rows(doc, page, Some(id))?))
}

/// The menu of every row of the page's own sheet, a tag's too, in the order it shows them: the menu of an empty part of the page while action tags are off.
pub fn page_menu(doc: &Document, page: u32) -> Result<Vec<Item>, Problem> {
    Ok(tree(rows(doc, page, None)?))
}

/// The rows without a `TagName` as one menu and those of each name as the menu of every tag of `tags` that has it. A row whose `TagName` no tag has is on none, and a tag with a blank one has
/// a blank menu.
fn menus_of(rows: Vec<Row>, tags: Vec<ActionTag>) -> Menus {
    let (own, tagged): (Vec<Row>, Vec<Row>) = rows.into_iter().partition(|row| row.tag.is_empty());
    let mut named: HashMap<String, Vec<Row>> = HashMap::new();
    for row in tagged {
        named.entry(row.tag.clone()).or_default().push(row);
    }
    let trees: HashMap<String, Vec<Item>> = named.into_iter().map(|(name, rows)| (name, tree(rows))).collect();
    let tags = tags.into_iter().map(|tag| {
        let items = trees.get(&tag.tag_name).cloned().unwrap_or_default();
        (tag, items)
    });
    Menus { own: tree(own), tags: tags.collect() }
}

/// The menus of shape `id` on `page`.
pub fn menus(doc: &Document, page: u32, id: u32) -> Result<Menus, Problem> {
    let rows = rows(doc, page, Some(id))?;
    Ok(menus_of(rows, shape_tags(doc, page, id)?))
}

/// [`menus`] for the page's own sheet and its tags.
pub fn page_menus(doc: &Document, page: u32) -> Result<Menus, Problem> {
    let rows = rows(doc, page, None)?;
    Ok(menus_of(rows, page_sheet_tags(doc, page).into_iter().map(|own| own.tag).collect()))
}

/// The item of `items` that names the row `row` in any letter case, in a submenu or not.
fn named_item(items: Vec<Item>, row: &str) -> Option<Item> {
    for mut top in items {
        if top.row.eq_ignore_ascii_case(row) {
            return Some(top);
        }
        if let Some(at) = top.submenu.iter().position(|child| child.row.eq_ignore_ascii_case(row)) {
            return Some(top.submenu.swap_remove(at));
        }
    }
    None
}

/// The item of the shape's menus that names the row `row` (in any letter case), in a submenu or not: the shape's own menu first, then the menu of each tag, and the menu of all rows
/// only for a row that is on none of them. The `Err` says whether the rows hold the row at all: a row they hold that no menu shows is told apart from one that is not there.
fn found(rows: Vec<Row>, row: &str, menus: impl FnOnce() -> Result<Menus, Problem>) -> Result<Result<Item, bool>, Problem> {
    let known = rows.iter().any(|r| r.item.row.eq_ignore_ascii_case(row));
    if known {
        let menus = menus()?;
        if let Some(item) = named_item(menus.own, row).or_else(|| menus.tags.into_iter().find_map(|(_, items)| named_item(items, row))) {
            return Ok(Ok(item));
        }
    }
    if let Some(item) = named_item(tree(rows), row) {
        return Ok(Ok(item));
    }
    Ok(Err(known))
}

/// The item of the menu of shape `id` that names the row `row` (in any letter case), in a submenu or not: refused in words when the shape has no such row or the row is not on the menu.
pub fn item(doc: &Document, page: u32, id: u32, row: &str) -> Result<Item, Problem> {
    let known = match found(rows(doc, page, Some(id))?, row, || menus(doc, page, id))? {
        Ok(item) => return Ok(item),
        Err(known) => known,
    };
    let row = crate::error::shown(row);
    Err(Problem::bad(if known {
        format!("the row `{row}` is not on the shape's menu")
    } else {
        format!("shape {id} has no menu row `{row}` (see shape.actions)")
    }))
}

/// [`item`] for the menu of the page's own rows.
pub fn page_item(doc: &Document, page: u32, row: &str) -> Result<Item, Problem> {
    let known = match found(rows(doc, page, None)?, row, || page_menus(doc, page))? {
        Ok(item) => return Ok(item),
        Err(known) => known,
    };
    let row = crate::error::shown(row);
    Err(Problem::bad(if known {
        format!("the row `{row}` is not on the page's menu")
    } else {
        format!("page {page} has no menu row `{row}` (see shape.actions)")
    }))
}

/// The declared row through which the shape's size goes back to the default one, and the declared rows of its menu, for the command that asks for it directly: refused in words for a shape whose
/// built-in master declares no such effect, and where the shape holds the row disabled, read only or with a formula that is not the declared one. A hidden row refuses nothing.
pub(crate) fn restoring_row(doc: &Document, page: u32, id: u32) -> Result<(&'static str, Vec<RowBehaviour>), Problem> {
    require_shape(doc, page, id)?;
    let declared = own::declared_rows_of(doc, page, id);
    let row = declared
        .iter()
        .find(|d| matches!(d.behaviour, Behaviour::RestoreDefaultSize))
        .ok_or_else(|| Problem::failed(format!("shape {id} has no default size of its stencil to go back to")))?
        .row;
    // The row as the sheet holds it, hidden or not: its own state is not overridden.
    if let Some(item) = rows(doc, page, Some(id))?.into_iter().map(|r| r.item).find(|item| item.row.eq_ignore_ascii_case(row)) {
        let why = match (&item.why, item.own) {
            (Some(why), _) => Some(why.words()),
            (None, None) => Some(crate::said!("the row holds a command of its own").to_owned()),
            (None, Some(_)) => None,
        };
        if let Some(why) = why {
            return Err(Problem::failed(format!("Set to Default Size cannot be chosen: {why}")));
        }
    }
    Ok((row, declared))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/behavior/actions/catalog_tests.rs"]
mod catalog_tests;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/behavior/actions/contract_tests.rs"]
mod contract_tests;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/behavior/actions/effect_tests.rs"]
mod effect_tests;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/behavior/actions/scale_tests.rs"]
mod scale_tests;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/behavior/actions/tests.rs"]
mod tests;
