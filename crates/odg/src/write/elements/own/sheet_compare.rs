//! The phases of comparing two sheets of one shape.

use std::sync::Arc;

use super::{
    Followed, PIN_PLACES, POSE_CELLS, ROUTE_SECTION, SPECIAL_SECTIONS, Tier2Delta, WORDS_LINKS, carry, cell_moved, inherited_style_moved,
    pin_place_edited, section_delta_into, section_moved, section_same_to_save, text_rows_ride, user_same_but_values,
};
use crate::ext::native::gradient;
use crate::write::styling::stylemap::{CellVal, MARGINS, StyleEdit, ops_for, static_cell};
use crate::write::{splice, styling};

type Sections = Vec<Arc<diacraft_doc::Section>>;

fn of(v: &[&Arc<diacraft_doc::Section>], names: &[&str], keep: bool) -> Sections {
    v.iter().copied().filter(|s| names.contains(&s.name.as_str()) == keep).cloned().collect()
}

fn same_all(followed: Followed, a: &Sections, b: &Sections, steps: &mut u64) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| section_same_to_save(followed, x, y, steps))
}

/// The modifiers a handle drag changed, or nothing when the sheets and their handles are as they were.
pub(super) fn handle_drags(old: &diacraft_doc::Sheet, new: &diacraft_doc::Sheet, route: bool, steps: &mut u64) -> Option<Vec<(usize, f64)>> {
    // A handle's drag changes the cached value of a modifier's formula and not its formula: found by the number, before the sheets are compared.
    let modifiers = super::modifier_changes(old, new, steps);
    if super::sheets_same(old, new, route, steps) && modifiers.is_empty() {
        return None;
    }
    Some(modifiers)
}

/// The style sheet the shape's links name, when the links changed from one style sheet to another.
pub(super) fn linked_parent(old: &diacraft_doc::Sheet, new: &diacraft_doc::Sheet) -> Result<Option<u32>, &'static str> {
    // The three links name one style sheet or they do not: a shape whose links were one style and are another is written as another parent of its automatic style;
    // any other change of the links is refused.
    let mut parent: Option<u32> = None;
    if old.links != new.links {
        let one = |l: &diacraft_doc::Links| {
            let (line, fill, text) = (l.line.unwrap_or(0), l.fill.unwrap_or(0), l.text.unwrap_or(0));
            (line == fill && fill == text).then_some(line)
        };
        match (one(&old.links), one(&new.links)) {
            (Some(was), Some(now)) => parent = (was != now).then_some(now),
            _ => return Err(WORDS_LINKS),
        }
    }
    Ok(parent)
}

/// The sections of a sheet besides a connector's route.
pub(super) fn kept_sections(sheet: &diacraft_doc::Sheet, route: bool) -> Vec<&Arc<diacraft_doc::Section>> {
    let in_route = |s: &diacraft_doc::Section| route && s.name.as_str() == "Geometry" && s.ix == Some(ROUTE_SECTION);
    sheet.sections.iter().filter(|s| !in_route(s)).collect()
}

/// The sections of another name that the file's markup does not say, carried by the extension.
pub(super) fn carried_sections(
    ka: &[&Arc<diacraft_doc::Section>],
    kb: &[&Arc<diacraft_doc::Section>],
    followed: Followed,
    delta: &mut Tier2Delta,
    steps: &mut u64,
) {
    // What the file's markup does not say is carried by the extension: a changed section of another name is carried whole, and so is a `User` section that
    // differs in more than a modifier's value, and a `Control` section that no modifier follows.
    let special = SPECIAL_SECTIONS;
    let (oa, ob) = (of(ka, &special, false), of(kb, &special, false));
    if !same_all(followed, &oa, &ob, steps) {
        section_delta_into(&oa, &ob, followed, delta, steps);
    }
}

/// The title and the description of the shape, in the file's own markup.
pub(super) fn title_and_description(
    ka: &[&Arc<diacraft_doc::Section>],
    kb: &[&Arc<diacraft_doc::Section>],
    followed: Followed,
    delta: &mut Tier2Delta,
    steps: &mut u64,
) {
    // The title and the description, in the form the files hold, are the file's own markup (`svg:title`, `svg:desc`): they are no tier 2, and an edit of one is written as its element.
    let (ua, ub) = (of(ka, &["User"], true), of(kb, &["User"], true));
    let (fa, fb) = (splice::shapes::alt::without_standard_rows(&ua), splice::shapes::alt::without_standard_rows(&ub));
    // (A value that moved is a change too, but the modifiers' and equations' are the element's own, and the title's and the description's are their elements'.)
    let same = fa.len() == fb.len() && fa.iter().zip(&fb).all(|(x, y)| user_same_but_values(x, y, steps) && !section_moved(followed, x, y));
    if !same {
        // Carried whole, the title and the description among its rows (the reader reconciles them with their elements).
        section_delta_into(&ua, &ub, followed, delta, steps);
    }
}

/// What a save writes of the title and the description of the shape `new`, a group's element among them. **A shape with a master carries the row too**: a text that says what its master's says is the
/// shape's own by its data alone (`read::kept::master_alt`). A group's own rows are DiaCraft's document file's, so none is carried beside its element.
pub(super) fn alt_edit(old: &diacraft_doc::Shape, new: &diacraft_doc::Shape, delta: &mut Option<Tier2Delta>) -> Option<splice::shapes::alt::AltEdit> {
    let edit = splice::shapes::alt::edit_of(&old.sheet, &new.sheet)?;
    let user = new.sheet.section(&diacraft_doc::SectionKey::new(diacraft_doc::alt_text::SECTION, None));
    let linked = !super::is_drawn_group(new) && (new.master.is_some() || new.master_shape.is_some());
    if let Some(user) = user.filter(|_| linked) {
        let sections = &mut delta.get_or_insert_with(Tier2Delta::default).sections;
        if !sections.iter().any(|s| s.name == user.name && s.ix == user.ix) {
            sections.push(Arc::clone(user));
        }
    }
    Some(edit)
}

/// The text's rows that hold a formula, carried whole while one of them does.
pub(super) fn text_rows(
    ka: &[&Arc<diacraft_doc::Section>],
    kb: &[&Arc<diacraft_doc::Section>],
    new: &diacraft_doc::Sheet,
    followed: Followed,
    delta: &mut Tier2Delta,
    steps: &mut u64,
) {
    // **The text's rows that hold a formula ride in DiaCraft's data**: the retext writes each run's and paragraph's style with the value a formula was worked out to
    // (`runs::Rows::of_values`), and the markup cannot say the formula, so the rows are carried whole while one of them holds one.
    let (ta, tb) = (of(ka, &["Character", "Paragraph"], true), of(kb, &["Character", "Paragraph"], true));
    if text_rows_ride(new, steps) && !same_all(followed, &ta, &tb, steps) {
        delta.text = true;
        section_delta_into(&ta, &tb, followed, delta, steps);
    }
}

/// The handle sections that no modifier follows, carried by the extension.
pub(super) fn control_sections(
    ka: &[&Arc<diacraft_doc::Section>],
    kb: &[&Arc<diacraft_doc::Section>],
    modifiers: &[(usize, f64)],
    followed: Followed,
    delta: &mut Tier2Delta,
    steps: &mut u64,
) {
    let (ca, cb) = (of(ka, &[crate::sections::CONTROL], true), of(kb, &[crate::sections::CONTROL], true));
    if !same_all(followed, &ca, &cb, steps) && modifiers.is_empty() {
        section_delta_into(&ca, &cb, followed, delta, steps);
    }
}

/// Whether the outline's sections changed.
pub(super) fn outline_changed(ka: &[&Arc<diacraft_doc::Section>], kb: &[&Arc<diacraft_doc::Section>], followed: Followed, steps: &mut u64) -> bool {
    let (ga, gb) = (of(ka, &["Geometry"], true), of(kb, &["Geometry"], true));
    !same_all(followed, &ga, &gb, steps)
}

/// The style and carried edits of every cell of the two sheets.
pub(super) fn cell_changes(old: &diacraft_doc::Sheet, new: &diacraft_doc::Sheet, edit: &mut StyleEdit, delta: &mut Tier2Delta, steps: &mut u64) {
    let names: std::collections::BTreeSet<&diacraft_doc::CellName> = old.cells.keys().chain(new.cells.keys()).collect();
    let followed = Followed::of_shape(new, steps);
    for name in names {
        if POSE_CELLS.contains(&name.as_str()) {
            pose_cell_change(old, new, name, delta);
        } else {
            style_cell_change(old, new, name, followed, edit, delta, steps);
        }
    }
}

/// The carried change of a pose cell, when its value is the frame's and its rest is carried.
fn pose_cell_change(old: &diacraft_doc::Sheet, new: &diacraft_doc::Sheet, name: &diacraft_doc::CellName, delta: &mut Tier2Delta) {
    // A change of a pose cell's value is the frame's, written natively; a change of its formula, error, attributes or content is carried.
    match (old.cells.get(name), new.cells.get(name)) {
        (Some(a), Some(b)) if a.formula.text() != b.formula.text() || a.error != b.error || a.raw != b.raw || a.extra != b.extra => {
            delta.cells.insert(name.clone(), b.clone());
        }
        // The place of the pin edited as a constant: the markup cannot say it, and it is carried (a move or a resize that leaves the place is the frame's).
        (Some(_), Some(b)) if PIN_PLACES.contains(&name.as_str()) && pin_place_edited(old, new, name.as_str()) => {
            delta.cells.insert(name.clone(), b.clone());
        }
        (None, Some(b)) => {
            delta.cells.insert(name.clone(), b.clone());
        }
        (Some(_), None) => delta.removed_cells.push(name.as_str().to_owned()),
        _ => {}
    }
}

/// The style edit or carried change of a cell that is not a pose cell.
fn style_cell_change(
    old: &diacraft_doc::Sheet,
    new: &diacraft_doc::Sheet,
    name: &diacraft_doc::CellName,
    followed: Followed,
    edit: &mut StyleEdit,
    delta: &mut Tier2Delta,
    steps: &mut u64,
) {
    let (was, now) = (old.cells.get(name), new.cells.get(name));
    if let (Some(a), Some(b)) = (was, now)
        && super::cell_same(a, b)
        && !inherited_style_moved(name.as_str(), a, b)
        && !cell_moved(followed.by_cell(name.as_str()), false, a, b)
    {
        return;
    }
    // A gradient that is not enabled writes no attribute, and a cell that is 0 is the same as one that is not there (a fill turned to none reads
    // back with no such cell, where the model made of a solid fill had it at 0).
    let off = |c: Option<&diacraft_doc::Cell>| c.is_none_or(|c| c.value.as_ref().and_then(diacraft_doc::Value::number) == Some(0.0));
    if name.as_str() == "FillGradientEnabled" && off(was) && off(now) {
        return;
    }
    *steps = steps.saturating_add(1);
    let Some(cell) = static_cell(name.as_str()) else {
        // A cell no attribute of the file stands for is carried by the extension.
        carry(delta, name, now);
        return;
    };
    // The custom end (254) is drawn as number 4's marker and its cell is carried: the reader rebuilds 4 from the marker.
    if let Some(c) = now.filter(|c| styling::stylemap::is_custom_end(cell, c)) {
        carry(delta, name, Some(c));
        edit.changes.push((cell, Some(CellVal::stand_in())));
        return;
    }
    // A style cell that holds a formula, or is held as an inherited one, is written with its value, so that another program draws it, and carried, so that the file read again holds the formula.
    // (So is a line weight or a margin whose formula shows another value.) [`formulas_written`] names it, so that its stamp is of the value written here.
    if let Some(c) = now
        && let Some(value) = CellVal::cached(c)
    {
        edit.changes.push((cell, Some(value)));
        carry(delta, name, Some(c));
        return;
    }
    match now.map(CellVal::of).transpose() {
        Ok(value) => edit.changes.push((cell, value)),
        // A style cell whose formula comes to no value is carried; the attribute the file has is its last value written.
        Err(_) => carry(delta, name, now),
    }
}

/// The margins of a changed box, and the inherited padding values the reader rebuilds.
pub(crate) fn margins(new: &diacraft_doc::Sheet, edit: &mut StyleEdit, delta: &mut Tier2Delta) {
    if edit.changes.iter().any(|(c, _)| MARGINS.iter().any(|(m, _)| m == c)) {
        for (cell, _) in MARGINS {
            let Some(c) = static_cell(cell) else { continue };
            let margin = new.cells.get(cell);
            match margin.map(CellVal::of).transpose() {
                Ok(v) => edit.margins.push((c, v)),
                Err(_) => {
                    carry(delta, &diacraft_doc::CellName::new(cell), margin);
                    // Rebuilding the four paddings also rewrites unchanged siblings, inherited or of a formula. Draw their cached lengths and carry the cells.
                    if let Some(value) = margin.and_then(CellVal::cached)
                        && value.number.is_some()
                    {
                        edit.margins.push((c, Some(value)));
                    }
                }
            }
        }
    }
}

/// The style cells of a change the attributes cannot say, carried instead as a group.
pub(super) fn carry_unwritten(new: &diacraft_doc::Sheet, edit: &mut StyleEdit, delta: &mut Tier2Delta) {
    // A change the attributes cannot say is carried instead, and the style cells that go with it are not written either, as a group.
    loop {
        let failed = edit.changes.iter().find(|(cell, value)| ops_for(cell, value.as_ref(), edit).is_err()).map(|(cell, _)| *cell);
        let Some(bad) = failed else { break };
        let group: &[&str] = if MARGINS.iter().any(|(m, _)| *m == bad) {
            &["TopMargin", "BottomMargin", "LeftMargin", "RightMargin"]
        } else if styling::stylemap::ARROW_CELLS.contains(&bad) {
            &styling::stylemap::ARROW_CELLS
        } else {
            &[]
        };
        let gone: Vec<&'static str> = edit.changes.iter().map(|(c, _)| *c).filter(|c| *c == bad || group.contains(c)).collect();
        edit.changes.retain(|(c, _)| !gone.contains(c));
        if group.contains(&"TopMargin") {
            edit.margins.clear();
        }
        for name in gone {
            carry(delta, &diacraft_doc::CellName::new(name), new.cells.get(name));
        }
    }
    switch_rides(new, delta);
}

/// The switch that says whether a gradient turns with its shape rides beside every gradient that DiaCraft's data is to speak of: a reader takes the
/// switch of 0, which it gives the markup of another program's gradient, out of a sheet whose data speaks of the gradient.
fn switch_rides(new: &diacraft_doc::Sheet, delta: &mut Tier2Delta) {
    let gone = delta.removed_cells.iter().map(String::as_str).chain(delta.removed_sections.iter().map(|key| key.name.as_str()));
    if gradient::is_spoken_of(&delta.cells, &delta.sections, gone)
        && let Some(switch) = new.cells.get(gradient::ROTATES)
    {
        carry(delta, &diacraft_doc::CellName::new(gradient::ROTATES), Some(switch));
    }
}

/// The style cells with a formula, their own or an inherited one, that are written as attributes with the value the formula was last worked out to.
pub(super) fn formulas_written(new: &diacraft_doc::Sheet, edit: &StyleEdit) -> Vec<diacraft_doc::CellName> {
    // The ones no attribute could say were taken out of the edit above, and are carried alone. A cell whose fingerprint is on a grid is written only where it is a number: a margin that is none has no padding of its own.
    let is_read_back = |name: &str, cell: &diacraft_doc::Cell, written: &CellVal| {
        let is_number = written.number.is_some();
        // A custom end is written as another number, and a color that is a number is one of the palette, which is written as the color it is.
        let is_a_color = matches!(name, "FillForegnd" | "FillBkgnd" | "LineColor");
        cell.value.as_ref().is_some_and(|value| value.text() == written.text)
            && !written.automatic
            && if crate::ext::fingerprint::is_grid_cell(name) { is_number } else { !(is_number && is_a_color) }
    };
    let of_a_formula = |(name, written): &(&'static str, Option<CellVal>)| {
        let (cell, written) = (new.cells.get(*name)?, written.as_ref()?);
        let is_one = crate::ext::fingerprint::is_fingerprinted_cell(name) && cell.formula != diacraft_doc::FormulaSlot::Absent;
        (is_one && is_read_back(name, cell, written)).then(|| diacraft_doc::CellName::new(name))
    };
    edit.changes.iter().filter_map(of_a_formula).collect()
}

/// [`alt_edit`], and **the change of a picture's `Transparency`, which its style says** (`draw:image-opacity`): the cell leaves DiaCraft's data where the attribute alone gives it back.
pub(super) fn alt_and_picture_edits(
    old: &diacraft_doc::Shape,
    new: &diacraft_doc::Shape,
    style: &mut Option<StyleEdit>,
    delta: &mut Option<Tier2Delta>,
) -> Option<splice::shapes::alt::AltEdit> {
    transparency_into_style(new, style, delta);
    alt_edit(old, new, delta)
}

/// Moves the change of a picture's `Transparency` from the data to the style, where the style can say it.
fn transparency_into_style(new: &diacraft_doc::Shape, style: &mut Option<StyleEdit>, delta: &mut Option<Tier2Delta>) {
    const NAME: &str = "Transparency";
    let is_picture = new.foreign.as_ref().is_some_and(|foreign| foreign.picture.is_some());
    let Some(carried) = delta.as_mut().filter(|_| is_picture) else { return };
    let cell = diacraft_doc::CellName::new(NAME);
    if !(carried.cells.contains_key(&cell) || carried.removed_cells.iter().any(|name| name == NAME)) {
        return;
    }
    let (said, is_alone) = styling::stylemap::said_of(&new.sheet);
    if styling::stylemap::of_transparency(said.as_ref()).is_err() {
        return;
    }
    style.get_or_insert_with(Default::default).changes.push((NAME, said));
    if is_alone {
        super::forget_cells(carried, &[NAME]);
        if carried.is_empty() {
            *delta = None;
        }
    }
}
