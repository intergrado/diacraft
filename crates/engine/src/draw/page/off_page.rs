//! Linking an off-page reference to another page of the drawing: which shapes are one, where the second one goes, what it takes from the first and the rows that lead over (M12).

pub(crate) mod follow;
pub(crate) mod moved;
pub(crate) mod twin;

mod edited;
mod partner;
mod partners;
mod reference_rows;
mod unique_ids;

use diacraft_doc::{Document, SheetRef};

use crate::draw::actions::{self, Behaviour, Literal, Local};
use crate::draw::links::{self, LinkSpec, Target};
use crate::draw::route::P;
use crate::draw::{Follow, Problem, Reader, drop_shape_from, require_shape, set_text, shape_corners, typing_target, units_per_inch, words_holder};
use crate::stencil::{self, MasterSpec};

/// The masters whose shape is an off-page reference, by identity: the flowchart's, those of the stencils whose drop opens the same dialog, and the Off-Sheet Labels, which have no form of their own.
pub(crate) const REFERENCES: [&str; 9] = [
    "off_page_reference",
    "audit.off-page-reference",
    "process-improvement.off-page-reference",
    "tqm.off-page-reference",
    "work-flow-diagram.off-page-reference",
    "sdl.off-page-connector",
    "pe-annotations.off-sheet-label-1",
    "pe-annotations.off-sheet-label-2",
    "pe-annotations.off-sheet-label-3",
];

/// The name of the window's dialog that a person's drop of a reference asks for (`Dialog::Own`, M12).
pub(crate) const DIALOG: &str = "off_page_reference";

/// The cell that holds the form of a reference: 1 outgoing, 2 incoming, 3 a circle and 4 an arrow.
const FORM: Local = Local::User("ShapeAppearance");

/// Whether shape `id` of page `page` is an off-page reference.
pub(crate) fn is_reference(doc: &Document, page: u32, id: u32) -> bool {
    stencil::builtin_of_shape(doc, page, id).is_some_and(|spec| REFERENCES.contains(&spec.id))
}

/// The name of the hyperlink row a double click on the reference `id` of page `page` follows: the first visible row to a page or a shape of this drawing that is there, the one to another
/// reference before any other. `None` for a shape that is no reference.
pub(crate) fn followed_link(doc: &Document, page: u32, id: u32) -> Option<String> {
    if !is_reference(doc, page, id) {
        return None;
    }
    let listed = links::read_links(doc, page, id).ok()?;
    let mut first = None;
    for link in links::menu_order(&listed).into_iter().filter_map(|at| listed.get(at)) {
        if !link.address.trim().is_empty() {
            continue;
        }
        match links::follow(doc, link) {
            Ok((Target::Shape { page, shape }, _)) if is_reference(doc, page, shape) => return Some(link.name.clone()),
            Ok((Target::Page { .. } | Target::Shape { .. }, _)) => {
                first.get_or_insert_with(|| link.name.clone());
            }
            _ => {}
        }
    }
    first
}

/// Where the second reference for the shape `from` goes on the page `to`, in paper inches from the page's lower left corner: the place of the shape, moved in until a whole shape of `spec`
/// is on the page. `above` is the floor of the `ID` of that shape, as a drop takes it.
pub(crate) fn place(doc: &Document, from: (u32, u32), to: u32, spec: &MasterSpec, above: u32) -> Result<(f64, f64), Problem> {
    let missing = || Problem::failed("the off-page reference went away");
    let (low, high) = shape_corners(doc, from.0, from.1).and_then(|corners| bounds(&corners)).ok_or_else(missing)?;
    let (k_from, k_to) = (units_per_inch(doc, from.0), units_per_inch(doc, to));
    let at = ((low.0 + high.0) / 2.0 / k_from * k_to, (low.1 + high.1) / 2.0 / k_from * k_to);
    // A trial of the drop says how far the shape reaches round the place: the master's size and the page's drawing scale both count.
    let mut trial = doc.clone();
    let made = drop_shape_from(&mut trial, to, spec, at, above, Follow::Page, None)?;
    let (least, most) = shape_corners(&trial, to, made.id).and_then(|corners| bounds(&corners)).ok_or_else(missing)?;
    let reader = Reader::new(doc);
    let sheet = SheetRef::Page(to);
    let x = inside(at.0, (least.0 - at.0, most.0 - at.0), reader.number(&sheet, "PageWidth"));
    let y = inside(at.1, (least.1 - at.1, most.1 - at.1), reader.number(&sheet, "PageHeight"));
    Ok((x / k_to, y / k_to))
}

/// Makes the second reference `made` match the shape `from`: the matching form, and with `same_text` its text, plain, in the new shape's own look.
pub(crate) fn dress(doc: &mut Document, from: (u32, u32), made: (u32, u32), same_text: bool, above: u32) -> Result<(), Problem> {
    if let Some(form) = form_of(doc, from)? {
        take_form(doc, made, matching(form), above)?;
    }
    let text = if same_text { plain_text(doc, from)? } else { String::new() };
    let holder = typing_target(doc, made.0, made.1);
    set_text(doc, made.0, holder, &text)?;
    Ok(())
}

/// Adds to the shape `own`, a page and a shape, a row of its `Hyperlink` section that goes to `target`, unless a row of it goes there already.
pub(crate) fn link_to(doc: &mut Document, own: (u32, u32), target: &Target) -> Result<(), Problem> {
    let (page, id) = own;
    let there = links::read_links(doc, page, id)?
        .iter()
        .any(|link| link.address.trim().is_empty() && links::resolve(doc, link).is_ok_and(|found| found == *target));
    if there {
        return Ok(());
    }
    let spec = LinkSpec { sub_address: Some(sub_address(doc, target)?), ..LinkSpec::default() };
    links::add_links(doc, page, &[id], &[spec])?;
    Ok(())
}

/// The lowest and the highest corner of the box round `corners`.
fn bounds(corners: &[P; 4]) -> Option<((f64, f64), (f64, f64))> {
    let xs = corners.map(|corner| corner.0);
    let ys = corners.map(|corner| corner.1);
    let low = (xs.into_iter().reduce(f64::min)?, ys.into_iter().reduce(f64::min)?);
    let high = (xs.into_iter().reduce(f64::max)?, ys.into_iter().reduce(f64::max)?);
    Some((low, high))
}

/// `at` moved so that what reaches `low` below and `high` above it lies within 0 and `size`, and the middle of the page when it cannot.
fn inside(at: f64, (low, high): (f64, f64), size: f64) -> f64 {
    let (least, most) = (-low, size - high);
    if least <= most { at.clamp(least, most) } else { (size - low - high) / 2.0 }
}

/// The form of the reference `shape`, `None` for a shape with no form.
fn form_of(doc: &Document, (page, id): (u32, u32)) -> Result<Option<u8>, Problem> {
    for form in 1..=4_u8 {
        if actions::apply::holds(doc, page, id, FORM, Literal::Number(f64::from(form)))? {
            return Ok(Some(form));
        }
    }
    Ok(None)
}

/// The form of the second reference for the form of the first: outgoing and incoming turn into each other.
const fn matching(form: u8) -> u8 {
    match form {
        1 => 2,
        2 => 1,
        other => other,
    }
}

/// Gives the shape the form `form` through the row of its menu that chooses it, so that the outlines follow. A shape with no such row keeps its form.
fn take_form(doc: &mut Document, (page, id): (u32, u32), form: u8, above: u32) -> Result<(), Problem> {
    let wanted = Literal::Number(f64::from(form));
    if actions::apply::holds(doc, page, id, FORM, wanted)? {
        return Ok(());
    }
    let rows = actions::declared_rows_of(doc, page, id);
    let chosen = rows.iter().find(|row| matches!(row.behaviour, Behaviour::Choose { cell, value } if cell == FORM && value == wanted));
    if let Some(chosen) = chosen {
        actions::apply::run(doc, (page, id), chosen.row, chosen.behaviour, &rows, above)?;
    }
    Ok(())
}

/// The text the shape shows as plain characters, each field as its result.
fn plain_text(doc: &Document, (page, id): (u32, u32)) -> Result<String, Problem> {
    let at = require_shape(doc, page, id)?;
    let holder = words_holder(&Reader::new(doc), &at);
    Ok(crate::draw::text_edit::displayed(&crate::draw::text_edit::shown_parts(doc, &holder)))
}

/// What a link to `target` holds as its sub-address: the page's name, and after a slash the shape's name, or `Sheet.<ID>` for a shape its name does not find.
fn sub_address(doc: &Document, target: &Target) -> Result<String, Problem> {
    let page_name = |page: u32| doc.page(page).map(|found| found.name.to_string()).ok_or_else(|| Problem::failed("the page went away"));
    match *target {
        Target::Page { page } => page_name(page),
        Target::Shape { page, shape } => {
            let at = require_shape(doc, page, shape)?;
            let name = doc.shape(&at).and_then(|found| found.name.as_deref()).filter(|name| links::shape_named(doc, page, name) == Some(shape));
            let name = name.map_or_else(|| format!("Sheet.{shape}"), str::to_owned);
            Ok(format!("{}/{name}", page_name(page)?))
        }
        Target::Web { .. } | Target::Mail { .. } => Err(Problem::failed("a link of this drawing names a page or a shape")),
    }
}
