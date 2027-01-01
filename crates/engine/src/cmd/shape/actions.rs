//! `shape.actions` and `shape.run_action`: the items of a shape's shortcut menu, which are the rows of its `Actions` section, and the choice of one. The rules are
//! (`draw/behavior/actions.rs`): an item runs the behaviour its built-in master declares for the row, or a formula that sets cells or calls an application command DiaCraft has a command for.
//! Listing the items works no formula out, and no code of a file is run. A dialog is named in the answer and never opened by a command.

use serde_json::{Value, json};

use super::add_notes;
use crate::Session;
use crate::cmd::containers::swimlane;
use crate::cmd::insert::followed_json;
use crate::cmd::params::{optional_bool, optional_whole, page_for};
use crate::cmd::{CommandSpec, arrange, has_document, required_text, required_u32};
use crate::draw::actions::follow::Followed;
use crate::draw::actions::{self, ActionTag, Banded, Behaviour, Dialog, Effect, Item, Reason, RowBehaviour, Shows};
use crate::draw::layers::page_standing;
use crate::error::{Result, bad, failed};
use crate::stencil::hooks;
use crate::undo_label;

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "shape.actions",
            "Shape Actions",
            [],
            None,
            "id: whole number, optional, the shape; page: whole number, optional, the id of the page (default: the first page with the shape); all: true or false, optional. True lists in items every row, those of the action tags too, which is the menu a window shows with action tags off (default false). Without an id, page is needed: the items are then the rows of the page's sheet that have no TagName, which stand on the menu of an empty part of the page, and the tags are the rows of the page's Action Tag section, each with x and y in inches from the lower left of the page (at the drawing's scale), and shows false for display_mode 1, which no page can meet. Answers {page, id, items, tags}: the items of the shortcut menu in the order it shows them, those of its own \
             Actions rows and its master's that have no TagName. A row with a TagName is on the menu of the tags of that name, and on none where no tag has it. The tags of a shape are the rows of its Action Tag section: each is {row, tag_name, description, x, y, x_justify, y_justify, display_mode, disabled, shows, items}: x and y the cells of the point its button is seated at, in inches of the shape, the justify cells 0, 1 or 2 (x_justify puts the button left of the point, across it or right of it, y_justify above it, across it or below it), display_mode 0 while the pointer is over the shape, 1 while it is selected and 2 always, shows false for a disabled tag and for a shape on a hidden or locked layer, and items the rows of its menu as items holds them. Each item is {row, label, menu, access_key, access_at, enabled, checked, begins_group, at_bottom, effect, why, children}. Its row is the name of the row (what shape.run_action takes), label the text the menu \
             shows and menu the cell's text with its marks, which the label lacks. A leading % puts an item at the bottom, a _ first or after it puts a separator above, and an & before a letter makes it the access key. Its access_key is that \
             letter and access_at its place in the label from 0 (null for none). Its children are the items of the item's submenu, each as an item of the menu is and with none of its own: an item that has some opens them, runs nothing itself and \
             has the effect null. Its checked and begins_group (a separator goes above) are as the row says. Its effect is what the item does when DiaCraft can run it: set_cells for a formula whose SETF calls write cells, follow_link for one that calls HYPERLINK or GOTOPAGE and sets no cell, flip_horizontal, flip_vertical, bring_forward, bring_to_front, send_backward, send_to_back, insert_before, \
             or the word of what it opens (shape_data, document_properties, field, format_line, format_text, page_setup, text_tool, page_width, hyperlinks or group_window). It may also be an effect the built-in master of the shape declares for the row (restore_default_size, choose, toggle, step, ask_shape_data, \
             line_ends or a stencil's own word), else null. Its why is the words that say why it cannot be chosen (null when it can). It is a disabled or read-only row, a call of an add-on, a macro or a function DiaCraft does not run, a formula \
             that sets nothing, or an item with no formula, whose effect is unknown. No formula is worked out to list the items. Invisible rows and rows with no text are left out, and a shape with more than 256 Actions rows is refused in words",
            has_document,
            list
        ),
        cmd!(
            "shape.run_action",
            "Run Shape Action",
            [],
            None,
            "id: whole number, optional, the shape; row: text, the name of a row shape.actions lists, in any letter case; page: whole number, optional, the id of the page (default: the first page with the shape). Without an id, page is needed, and the row is one of the page's own. Chooses the item. A behaviour the shape's built-in \
             master declares for the row runs while the row holds no formula or the master's own. It writes cells of this shape alone, all or nothing and one undo step, and answers changed (false for a choice already made, which is no step). Or it writes \
             nothing and answers opens with the dialog's word (ask_shape_data with rows, line_ends, or a stencil's own), which a window opens and a program does not. Otherwise a formula that calls SETF runs (effect set_cells). It is worked out once on \
             the shape, and each SETF call writes its cell the moment it is reached, whatever GUARD or a Protection lock says, so a later call reads what an earlier one wrote. What reads them is worked out, all in one undo step named Shape Action. A cell that is not there and \
             a shape on a locked layer are left as they are and counted in notes, and the item is refused when nothing it asks for can be done. At most 64 writes are made, the others counted in setf_dropped. A formula that is the one call DOCMD(n) of an \
             application command DiaCraft has a command for runs too: 1045 to 1048 the order of the shapes, 1057 and 1058 the flips, and 2270 a new lane before a lane or a new phase before a phase (on any other shape the item is greyed). Each is one undo step, as \
             that command is. These write nothing and answer opens with a word, which a window opens and a program does not: 1009 document_properties (the Info page of the File view), 1032 field, 1065 format_line, 1067 format_text, 1076 page_setup, 1227 text_tool, \
             1312 shape_data, 1496 page_width and 1585 and 1619 hyperlinks. So does the one call OPENGROUPWIN() on a group, which answers opens group_window. Beside SETF calls a DOCMD runs after their writes in the same step, and where several open something the last one does. A formula that calls HYPERLINK or GOTOPAGE runs too, its writes first. Where the last of them says to go is answered under follow as hyperlink.follow \
             answers for a link: page, id, link, new_window, extra_info, kind and its target_page, target_shape or url. Nothing is opened and no page is turned by a command: a window goes there. A link a click refuses, and a page name no page has, are refused in those words, or noted beside what the item did. No code of a file is run: an item that calls an add-on or a macro anywhere in its formula \
             is refused. Answers {page, id, row, effect} (with opens, changed, notes in words, or the command's own answer under result). An item that cannot be chosen, and one that opens a submenu, is refused in words and changes nothing",
            has_document,
            run
        ),
        cmd!(
            "shape.restore_default_size",
            "Set to Default Size",
            [],
            None,
            "id: whole number, the shape; page: whole number, optional, the id of the page (default: the first page with the shape). \
             Sets Width and Height back to the User.DefaultWidth and User.DefaultHeight of the shape (a constant times its DropOnPageScale), the pin kept, for a shape whose built-in master declares this effect, whether or not its menu shows the row. \
             It is refused in words, with nothing changed, where the row is disabled, read only or holds a formula of its own. So is a call on a locked layer, against a size lock, and for a default size that is missing or not more than 0. A size that GUARD holds stays and is listed under guarded. \
             Answers {page, id, effect, changed} (notes: in words, the containers on locked layers that were not fitted). A shape at its default size is no undo step. Opens nothing",
            has_document,
            restore
        ),
    ]
}

/// The page the shape is on: the one named, else the first with the shape.
fn target(s: &Session, p: &Value, cmd: &str) -> Result<(u32, u32)> {
    let id = required_u32(p, "id", cmd)?;
    let named = optional_whole(p, "page", cmd)?;
    let doc = s.document_or(cmd)?;
    Ok((page_for(doc, named, &[id], cmd)?, id))
}

/// Whose menu is asked: that of the shape `id`, on its page as [`target`] finds it, or with no `id` that of the own rows of the page `page`.
fn menu_of(s: &Session, p: &Value, cmd: &str) -> Result<(u32, Option<u32>)> {
    if optional_whole(p, "id", cmd)?.is_some() {
        let (page, id) = target(s, p, cmd)?;
        return Ok((page, Some(id)));
    }
    let page = optional_whole(p, "page", cmd)?.ok_or_else(|| bad(cmd, "`id` or `page` is needed: a shape, or a page for its own rows"))?;
    crate::draw::require_page(s.document_or(cmd)?, page).map_err(|problem| problem.into_engine(cmd))?;
    Ok((page, None))
}

fn item_json(item: &Item) -> Value {
    json!({
        "row": item.row,
        "label": item.label,
        "menu": item.menu,
        "access_key": item.access.map(|access| access.key),
        "access_at": item.access.map(|access| access.at),
        "enabled": item.enabled(),
        "checked": item.checked,
        "begins_group": item.begins_group,
        "at_bottom": item.at_bottom,
        "effect": item.word().filter(|_| item.enabled()),
        "why": item.why.map(actions::Reason::words),
        "children": item.submenu.iter().map(item_json).collect::<Vec<_>>(),
    })
}

fn tag_json(tag: &ActionTag, items: &[Item], shows: bool) -> Value {
    json!({
        "row": tag.row,
        "tag_name": tag.tag_name,
        "description": tag.description,
        "x": tag.x,
        "y": tag.y,
        "x_justify": tag.x_justify,
        "y_justify": tag.y_justify,
        "display_mode": tag.shows.number(),
        "disabled": tag.disabled,
        "shows": shows && !tag.disabled,
        "items": items.iter().map(item_json).collect::<Vec<_>>(),
    })
}

/// → `{page, id, items, tags}`.
fn list(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.actions";
    let (page, id) = menu_of(s, p, ID)?;
    let all = optional_bool(p, "all", ID)?.unwrap_or(false);
    let doc = s.document_or(ID)?;
    let menus = match id {
        Some(id) => actions::menus(doc, page, id),
        None => actions::page_menus(doc, page),
    }
    .map_err(|problem| problem.into_engine(ID))?;
    let items = match (all, id) {
        (false, _) => Ok(menus.own),
        (true, Some(id)) => actions::menu(doc, page, id),
        (true, None) => actions::page_menu(doc, page),
    }
    .map_err(|problem| problem.into_engine(ID))?;
    // A shape on a hidden or locked layer takes no click, so its tags do not show. A page whose layer table the commands refuse has no standing. A page's own tags are on no
    // layer.
    let shows = id.is_none_or(|id| {
        let standing = page_standing(doc, page).unwrap_or_default().get(&id).copied().unwrap_or_default();
        !standing.hidden && !standing.locked
    });
    // A page cannot be selected, so a tag of its own that shows while selected never does.
    let never = |tag: &ActionTag| id.is_none() && tag.shows == Shows::Selected;
    let tags: Vec<Value> = menus.tags.iter().map(|(tag, items)| tag_json(tag, items, shows && !never(tag))).collect();
    Ok(json!({ "page": page, "id": id, "items": items.iter().map(item_json).collect::<Vec<_>>(), "tags": tags }))
}

/// → `{page, id, row, effect, opens}` for the Shape Data item, `{page, id, row, effect, changed, notes}` for one that sets cells, else `{page, id, row, effect, result}`.
fn run(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.run_action";
    let (page, id) = menu_of(s, p, ID)?;
    let row = required_text(p, "row", ID)?;
    let doc = s.document_or(ID)?;
    let item = match id {
        Some(id) => actions::item(doc, page, id, row),
        None => actions::page_item(doc, page, row),
    }
    .map_err(|problem| problem.into_engine(ID))?;
    if let Some(why) = item.why {
        return Err(failed(ID, format!("`{}` cannot be chosen: {}", crate::error::shown(&item.label), why.words())));
    }
    if !item.submenu.is_empty() {
        return Err(failed(ID, format!("`{}` opens a submenu and does nothing itself: choose one of its items", crate::error::shown(&item.label))));
    }
    // A drain part whose new size is not that of an end it is joined to says so.
    let sizes = id.map(|id| (id, hooks::fitting_sizes(doc, page, id)));
    let mut answer = run_item(s, (page, id), &item)?;
    if let Some((id, sizes)) = sizes {
        add_notes(&mut answer, hooks::unlike_fittings(s.document_or(ID)?, page, id, sizes));
    }
    Ok(answer)
}

/// Runs an item that can be chosen.
fn run_item(s: &mut Session, (page, id): (u32, Option<u32>), item: &Item) -> Result<Value> {
    const ID: &str = "shape.run_action";
    // A declaration of a built-in master is a shape's: the rows of a page have none.
    if let Some(id) = id.filter(|_| item.own.is_some()) {
        return run_own(s, page, id, item);
    }
    let effect = item.effect.ok_or_else(|| failed(ID, "the item has no command DiaCraft runs"))?;
    // The formula of these is worked out: it may set cells, call commands and say where to go.
    if matches!(effect, Effect::SetCells | Effect::Follow) {
        return set_cells(s, page, id, item, effect);
    }
    let mut answer = json!({ "page": page, "id": id, "row": item.row, "effect": effect.word() });
    let result = perform(s, effect, page, id)?;
    if let Some(map) = answer.as_object_mut() {
        match result {
            Some(result) => map.insert("result".to_owned(), result),
            None => map.insert("opens".to_owned(), json!(effect.word())),
        };
    }
    Ok(answer)
}

/// Runs the command of `effect` on the shape. → its answer, none for a window to open, which a command does not do.
fn perform(s: &mut Session, effect: Effect, page: u32, id: Option<u32>) -> Result<Option<Value>> {
    if !effect.needs_shape() {
        return Ok(None);
    }
    // The menu of a page's own rows greys an item whose command needs a shape.
    let id = id.ok_or_else(|| failed("shape.run_action", "the item has no command DiaCraft runs"))?;
    let flip = |s: &mut Session, axis: &str| arrange::flip(s, &json!({ "ids": [id], "axis": axis, "page": page })).map(Some);
    let order = |s: &mut Session, to: &str| arrange::order(s, &json!({ "ids": [id], "to": to, "page": page })).map(Some);
    match effect {
        Effect::ShapeData
        | Effect::GroupWindow
        | Effect::SetCells
        | Effect::Follow
        | Effect::DocumentProperties
        | Effect::Field
        | Effect::FormatLine
        | Effect::FormatText
        | Effect::PageSetup
        | Effect::TextTool
        | Effect::PageWidth
        | Effect::Hyperlinks => Ok(None),
        Effect::InsertBefore => insert_before(s, page, id).map(Some),
        Effect::FlipVertical => flip(s, "vertical"),
        Effect::FlipHorizontal => flip(s, "horizontal"),
        Effect::BringForward => order(s, "forward"),
        Effect::BringToFront => order(s, "front"),
        Effect::SendBackward => order(s, "backward"),
        Effect::SendToBack => order(s, "back"),
    }
}

/// A new lane before the lane, or a new phase before the phase, as `swimlane.insert` and `swimlane.insert_phase` make one.
fn insert_before(s: &mut Session, page: u32, id: u32) -> Result<Value> {
    const ID: &str = "shape.run_action";
    match actions::band_of(s.document_or(ID)?, page, id) {
        Some(Banded::Lane) => swimlane::insert(s, &json!({ "lane": id, "where": "before", "page": page })),
        Some(Banded::Phase) => swimlane::insert_phase(s, &json!({ "phase": id, "where": "before", "page": page })),
        None => Err(failed(ID, Reason::UnknownCommand(2270).words())),
    }
}

/// Sets the cells the formula of `item` asks for and runs the commands it asks for beside them, as one undo step: none where nothing changes. Where the formula says to go is answered
/// under `follow`, and nothing here goes there.
fn set_cells(s: &mut Session, page: u32, id: Option<u32>, item: &Item, effect: Effect) -> Result<Value> {
    const ID: &str = "shape.run_action";
    let options = crate::cmd::sheet::options_of(s);
    let revision = s.revision();
    let steps = |s: &mut Session| -> Result<(Vec<String>, Option<&'static str>, Option<Followed>)> {
        let ran = s.edit_if(undo_label::SHAPE_ACTION, |doc| {
            let ran = actions::set_cells::run(doc, (page, id), &item.row, &options).map_err(|problem| problem.into_engine(ID))?;
            Ok((ran, true))
        })?;
        let mut opens = None;
        for effect in &ran.commands {
            if perform(s, *effect, page, id)?.is_none() {
                opens = Some(effect.word());
            }
        }
        Ok((ran.notes, opens, ran.follow))
    };
    let (notes, opens, follow) = if s.in_group() { steps(s)? } else { s.grouped(undo_label::SHAPE_ACTION, steps)? };
    let mut answer = json!({ "page": page, "id": id, "row": item.row, "effect": effect.word(), "changed": s.revision() != revision, "notes": notes });
    if let Some(map) = answer.as_object_mut() {
        if let Some(word) = opens {
            map.insert("opens".to_owned(), json!(word));
        }
        if let Some(found) = follow {
            map.insert("follow".to_owned(), followed_json(page, id, &found.link, found.target, found.note));
        }
    }
    Ok(answer)
}

/// Runs the behaviour a built-in master declares for the row of `item`.
fn run_own(s: &mut Session, page: u32, id: u32, item: &Item) -> Result<Value> {
    const ID: &str = "shape.run_action";
    let doc = s.document_or(ID)?;
    let rows = actions::declared_rows_of(doc, page, id);
    let declared = actions::row_of(&rows, &item.row).ok_or_else(|| failed(ID, "the item has no command DiaCraft runs"))?;
    let behaviour = declared.behaviour;
    let mut answer = json!({ "page": page, "id": id, "row": item.row, "effect": behaviour.word() });
    let label = match behaviour {
        Behaviour::Open(dialog) => {
            if let Some(map) = answer.as_object_mut() {
                map.insert("opens".to_owned(), json!(dialog.word()));
                if let Dialog::ShapeData(rows) = dialog {
                    map.insert("rows".to_owned(), json!(rows));
                }
            }
            return Ok(answer);
        }
        Behaviour::RestoreDefaultSize => crate::step!("Set to Default Size"),
        Behaviour::Choose { .. }
        | Behaviour::Toggle { .. }
        | Behaviour::Step { .. }
        | Behaviour::Run(_)
        | Behaviour::Make(_)
        | Behaviour::Tell(_) => undo_label::SHAPE_ACTION,
    };
    apply_effect(s, ID, label, (page, id), (declared.row, behaviour, &rows), answer)
}

/// Makes the writes of a declared behaviour as one undo step, none where nothing changes, and says in `changed` which it was.
fn apply_effect(
    s: &mut Session,
    command: &str,
    label: &str,
    (page, id): (u32, u32),
    (row, behaviour, rows): (&str, Behaviour, &[RowBehaviour]),
    mut answer: Value,
) -> Result<Value> {
    let revision = s.revision();
    // Any shape the effect makes takes an `ID` above every one the session has given on the page and the file it saved from holds (`Session::id_floor`).
    let (above, follow) = (s.id_floor(page), s.apply_theme_to_new_shapes());
    let mut answer = s.edit_if(label, |doc| {
        let floor = crate::theme::shapes_floor(doc, page);
        let ran = actions::apply::run(doc, (page, id), row, behaviour, rows, above).map_err(|problem| problem.into_engine(command))?;
        if !ran.notes.is_empty()
            && let Some(map) = answer.as_object_mut()
        {
            map.insert("notes".to_owned(), json!(ran.notes));
        }
        crate::cmd::container::note_locked(doc, page, &ran.passed, &mut answer).map_err(|problem| problem.into_engine(command))?;
        super::protect::note_guarded(&ran.guarded, &mut answer);
        // What the item made on the page takes its theme, or keeps its own look.
        crate::theme::new_shapes_above(doc, page, floor, follow).map_err(|problem| problem.into_engine(command))?;
        Ok((answer, true))
    })?;
    // The `ID`s it gave are noted as given.
    if matches!(behaviour, Behaviour::Make(_))
        && let Some((highest, _)) = s.page_stats(page)
    {
        s.note_id(page, highest);
    }
    if let Some(map) = answer.as_object_mut() {
        map.insert("changed".to_owned(), json!(s.revision() != revision));
    }
    Ok(answer)
}

/// `shape.restore_default_size`: the effect of a Set to Default Size row, asked for directly.
fn restore(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.restore_default_size";
    let (page, id) = target(s, p, ID)?;
    let doc = s.document_or(ID)?;
    let (row, rows) = actions::restoring_row(doc, page, id).map_err(|problem| problem.into_engine(ID))?;
    let answer = json!({ "page": page, "id": id, "effect": Behaviour::RestoreDefaultSize.word() });
    apply_effect(s, ID, crate::step!("Set to Default Size"), (page, id), (row, Behaviour::RestoreDefaultSize, &rows), answer)
}
