//! A data graphic travels with the shapes that name it: the definitions a copy takes, the gap row of the page they are pasted on, and the definitions a paste gives the drawing.
//!
//! A paste into a drawing that has no definition of the same content brings the definition's master as the file held it, after the masters of the styles its members name, so that what
//! DiaCraft does not show is kept. Only a master that cannot be brought is made again from its items.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, Document, MAX_SHAPE_DEPTH, Master, Shape, ShapeList};

use crate::draw::Problem;
use crate::draw::data_graphic::definition::{self, Definition, MAX_DEFINITIONS, same_name};
use crate::draw::data_graphic::page::{self, Definitions, top_of};
use crate::draw::data_graphic::{saved, style_master};
use crate::stencil::{Copying, Identity};

/// The most characters of a name a note says.
const SAID: usize = 64;

/// The shapes of `shapes` and every shape inside them.
fn every_shape(shapes: &[Arc<Shape>]) -> Vec<&Shape> {
    let mut found = Vec::new();
    let mut stack: Vec<(usize, &Shape)> = shapes.iter().map(|s| (0, &**s)).collect();
    while let Some((depth, shape)) = stack.pop() {
        found.push(shape);
        if depth < MAX_SHAPE_DEPTH {
            stack.extend(shape.children.iter().map(|c| (depth + 1, &**c)));
        }
    }
    found
}

/// The `ID`s of the definition masters of `from` that the shapes `shapes`, or those inside them, name: what a copy takes with them.
pub(crate) fn definition_masters(from: &Document, shapes: &[Arc<Shape>]) -> HashSet<u32> {
    let known = Definitions::of(from.masters.iter());
    let named = every_shape(shapes).into_iter().filter_map(|s| known.named_by(s));
    named.map(|m| m.id).collect()
}

/// Gives page `page` the row `User.msvDGCalloutGap` where any of `shapes`, or a shape inside them, holds members of a data graphic: their pins refer to the row of the page they stand on.
pub(crate) fn carry_gap(doc: &mut Document, page: u32, shapes: &[Arc<Shape>]) -> Result<(), Problem> {
    if every_shape(shapes).into_iter().any(|s| page::holds_members(doc, s)) {
        page::callout_gap(doc, page)?;
    }
    Ok(())
}

/// Brings the definitions of `from`, what a copy from another drawing holds, into `doc`, and has the shapes naming them name the ones they are there: the drawing's definition of
/// the same name when it is the same, or one it has that is the same under another name; else the one copied, under its name when the drawing has no master of it and under the next free
/// `Data Graphic.<n>` when it has. What could not come as it was is said in `notes`.
pub(crate) fn bring_definitions(
    doc: &mut Document,
    from: &Document,
    shapes: Vec<Arc<Shape>>,
    notes: &mut Vec<String>,
) -> Result<Vec<Arc<Shape>>, Problem> {
    // By the `ID` a definition has in the copy, the row a shape that names it is given in the drawing.
    let mut rows: HashMap<u32, Cell> = HashMap::new();
    for (position, master) in from.masters.iter().enumerate() {
        let Some(definition) = definition::read(master) else { continue };
        let name = match held_as(doc, &definition) {
            Some(name) => name,
            None => bring_new(doc, from, position, &definition, notes)?,
        };
        if let Some(here) = page::definition_master(doc, &name) {
            rows.insert(master.id, page::format_cell(here));
        }
    }
    if rows.is_empty() {
        return Ok(shapes);
    }
    let theirs = Definitions::of(from.masters.iter());
    shapes.iter().map(|s| renamed(s, &theirs, &rows, 0)).collect()
}

/// The name of the drawing's definition that says what `definition` says: the one of its name where that does, else any that does.
fn held_as(doc: &Document, definition: &Definition) -> Option<String> {
    let same = |other: &Definition| {
        let mut as_named = definition.clone();
        as_named.name = other.name.clone();
        as_named.same_content(other)
    };
    let held = definition::definitions(doc);
    let found = held.iter().find(|d| same_name(&d.name, &definition.name) && same(d)).or_else(|| held.iter().find(|d| same(d)));
    found.map(|d| d.name.clone())
}

/// Gives the drawing the definition of the master at `position` of `from`, which it has none of the content of. → the name it has.
fn bring_new(doc: &mut Document, from: &Document, position: usize, definition: &Definition, notes: &mut Vec<String>) -> Result<String, Problem> {
    let source = from.masters.get(position).ok_or_else(|| Problem::failed("the shapes are damaged: a data graphic of theirs went away"))?;
    let styles = bring_styles(doc, from, source, notes)?;
    let taken = doc.masters.iter().any(|m| [&m.name, &m.name_u].into_iter().flatten().any(|n| same_name(n, &definition.name)));
    let name = if taken { definition::next_name(doc) } else { definition.name.clone() };
    // A drawing that holds its most is refused below, in the words for that.
    if definition::definitions(doc).len() < MAX_DEFINITIONS {
        let before = doc.clone();
        match Copying::of_pasted().add(doc, from, position) {
            Ok(added) => {
                notes.extend(added.notes.iter().cloned());
                dress(doc, added.id, &name, &styles)?;
                return Ok(name);
            }
            Err(why) => {
                *doc = before;
                let said = crate::text::shown(&definition.name, SAID);
                notes.push(format!(
                    crate::said!("the data graphic \"{said}\" was made from its items, as its master cannot be brought: {why}"),
                    said = said,
                    why = why
                ));
            }
        }
    }
    let mut copy = definition.clone();
    copy.name.clone_from(&name);
    definition::put(doc, copy)?;
    Ok(name)
}

/// Brings the master of each style the members of the definition master `source` name, where the drawing has none of that style. → each name the members give a style master with the name
/// that master has in the drawing. A master that cannot be brought is made anew when the drawing needs it, and `notes` says so.
fn bring_styles(doc: &mut Document, from: &Document, source: &Master, notes: &mut Vec<String>) -> Result<Vec<(String, String)>, Problem> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    let Some(top) = top_of(source) else { return Ok(pairs) };
    for member in top.children.iter().filter(|c| !c.del).take(saved::MAX_MEMBERS_READ) {
        let Some(used) = saved::used_master(member) else { continue };
        if pairs.iter().any(|(was, _)| same_name(was, &used)) {
            continue;
        }
        let called = |m: &Master| [&m.name, &m.name_u].into_iter().flatten().any(|n| same_name(n, &used));
        let Some((position, theirs)) = from.masters.iter().enumerate().find(|(_, m)| style_master::is_style_master(m) && called(m)) else { continue };
        let style = top_of(theirs).and_then(|top| top.name_u.as_deref()).unwrap_or(&used);
        let mut here = style_master::find(doc, style);
        if here.is_none() {
            match Copying::of_pasted().bring_by_ids(doc, from, position, Identity::within(from, position)) {
                Ok(brought) => {
                    notes.extend(brought.notes.iter().cloned());
                    here = Some(brought.id);
                }
                Err(why) => {
                    let said = crate::text::shown(&used, SAID);
                    notes.push(format!(
                        crate::said!("the master of the style \"{said}\" cannot be brought, so it is DiaCraft's own: {why}"),
                        said = said,
                        why = why
                    ));
                }
            }
        }
        let now = here.and_then(|id| doc.master(id)).and_then(|m| m.name_u.clone().or_else(|| m.name.clone()));
        if let Some(now) = now {
            pairs.push((used, now.to_string()));
        }
    }
    Ok(pairs)
}

/// Gives the master `id`, a definition just brought, the name `name`, and has its members name the masters of the styles by the names they have in the drawing.
fn dress(doc: &mut Document, id: u32, name: &str, styles: &[(String, String)]) -> Result<(), Problem> {
    let at = doc.masters.iter().position(|m| m.id == id).ok_or_else(|| Problem::failed("the data graphic is not where it was"))?;
    let slot = doc.masters.get_mut(at).ok_or_else(|| Problem::failed("the data graphic is not where it was"))?;
    if saved::name_of(slot) != Some(name) {
        let master = Arc::make_mut(slot);
        master.name = Some(Arc::from(name));
        master.name_u = Some(Arc::from(name));
    }
    for (was, now) in styles.iter().filter(|(was, now)| was != now) {
        style_master::repoint(doc, Some(id), was, now)?;
    }
    Ok(())
}

/// `shape` and what is inside it, each shape that names a definition of the copy naming the one it is in the drawing instead.
fn renamed(shape: &Arc<Shape>, theirs: &Definitions<'_>, ours: &HashMap<u32, Cell>, depth: usize) -> Result<Arc<Shape>, Problem> {
    if depth >= MAX_SHAPE_DEPTH {
        return Ok(Arc::clone(shape));
    }
    let mut changed: Option<Shape> = None;
    if let Some(cell) = theirs.named_by(shape).and_then(|m| ours.get(&m.id)) {
        saved::set_user(changed.get_or_insert_with(|| (**shape).clone()), page::FORMAT_ROW, cell.clone())?;
    }
    let members = shape.children.iter().map(|m| renamed(m, theirs, ours, depth + 1)).collect::<Result<Vec<_>, _>>()?;
    if shape.children.iter().zip(&members).any(|(was, now)| !Arc::ptr_eq(was, now)) {
        changed.get_or_insert_with(|| (**shape).clone()).edit_members(|list| *list = ShapeList::from_vec(members));
    }
    Ok(changed.map_or_else(|| Arc::clone(shape), Arc::new))
}
