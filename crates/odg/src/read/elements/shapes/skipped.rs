//! The element of a shape that the read skips (`crate::read::scope`): the page's index takes the number of each shape in it, and what it names of the file counts as named, so that no style and no
//! picture of it is held as one that nothing names. Nothing of it is built. One walk over the element, with a stack of its own.

use diacraft_container::xml::El;

use super::frame_shows::MOST_GROUP_DEPTH;
use super::level_read::LevelIn;
use super::{Cx, Kindof, Numbered, Scope, empty_groups, of_master, resolve_href, shape_kind};
use crate::error::OdgError;
use crate::ext::names::VSDX;
use crate::read::Reader;
use crate::read::kept::style_names;
use crate::read::styling::styles::Family;
use crate::read::values::names::{Names, Ns};

/// Where an element of the walk stands: the element of the group it is in (none at the top level of the page), and how many groups are round it.
#[derive(Clone, Copy, Default)]
struct Stands<'t> {
    group: Option<&'t El>,
    depth: usize,
}

/// The element of a shape that the walk is in: its number, whether it is a group, and the element of the group it is in.
#[derive(Clone, Copy)]
struct Passed<'t> {
    numbered: Numbered,
    is_group: bool,
    group: Option<&'t El>,
}

/// One step of the walk.
enum Step<'t> {
    Enter(&'t El, Stands<'t>),
    /// The declarations to undo and, for the element of a shape, what the index is told of it. The members of a group are left before it, as a read builds them.
    Leave(usize, Option<Passed<'t>>),
}

/// Passes over `el`, the element of a shape at the top level of a page, which the caller has entered.
pub(super) fn pass<'t>(r: &mut Reader, el: &'t El, input: &mut LevelIn<'_, '_, '_, 't>) -> Result<(), OdgError> {
    let mut stack = vec![Step::Enter(el, Stands::default())];
    while let Some(step) = stack.pop() {
        match step {
            Step::Enter(here, stands) => {
                r.saw_element();
                let numbered = input.sc.numbers.get(&(here as *const El as usize)).copied();
                // No shape, and its element stays in the file as it is: what it names is named by no shape.
                if numbered.as_ref().is_some_and(empty_groups::is_left) {
                    empty_groups::leave(r, here, input.sc);
                    continue;
                }
                let mark = input.names.enter(here);
                let is_group = numbered.is_some() && shape_kind(input.names, here) == Some(Kindof::Group);
                let inside = match numbered.filter(|_| is_group) {
                    Some(group) => enter_group(here, group, stands, input)?,
                    None => stands,
                };
                tell_named(r, here, input)?;
                stack.push(Step::Leave(mark, numbered.map(|numbered| Passed { numbered, is_group, group: stands.group })));
                let at = stack.len();
                stack.extend(here.elements().map(|child| Step::Enter(child, inside)));
                if let Some(children) = stack.get_mut(at..) {
                    children.reverse();
                }
            }
            Step::Leave(mark, shape) => {
                input.names.leave(mark);
                if let Some(shape) = shape {
                    count(input.sc, shape);
                }
            }
        }
    }
    Ok(())
}

/// Whether the element `el` or one in it may be one that an earlier build wrote for a deleted-member marker (item 7): the VSDX data on its style speaks of a deleted flag. Only the
/// whole shape says whether it is one, so an element that may be is read whole.
pub(super) fn may_hold_a_marker<'t>(r: &mut Reader, el: &'t El, input: &mut LevelIn<'_, '_, '_, 't>) -> bool {
    let mut stack = vec![Step::Enter(el, Stands::default())];
    let mut found = false;
    while let Some(step) = stack.pop() {
        match step {
            Step::Leave(mark, _) => input.names.leave(mark),
            // What was entered is left, whatever is still to be looked at.
            Step::Enter(..) if found => {}
            Step::Enter(here, stands) => {
                stack.push(Step::Leave(input.names.enter(here), None));
                found = input.sc.numbers.contains_key(&(here as *const El as usize)) && says_deleted(r, input.cx, input.names, here);
                stack.extend(here.elements().map(|child| Step::Enter(child, stands)));
            }
        }
    }
    found
}

/// Whether the VSDX data on the own style of the shape element `el` holds an attribute that a deleted flag may be: `del` after white space.
fn says_deleted<'t>(r: &mut Reader, cx: &Cx<'_>, names: &Names<'t>, el: &'t El) -> bool {
    let Some(name) = names.attrs(el).peek(Ns::Draw, "style-name") else { return false };
    let style = cx.set.find(r, Family::Graphic, name, cx.file).and_then(|at| cx.set.get(at)).filter(|style| !style.common);
    let data = style.and_then(|style| style.dia.tier2.iter().find(|(key, _)| key == VSDX));
    data.is_some_and(|(_, text)| text.match_indices("del").any(|(at, _)| text.get(..at).is_some_and(|before| before.ends_with(char::is_whitespace))))
}

/// The walk enters the element of a group: one nested deeper than a read builds is refused as the read refuses it, and its entry in DiaCraft's document file is taken, which is for this group and no
/// other. → where the elements in it stand.
fn enter_group<'t>(el: &'t El, numbered: Numbered, stands: Stands<'t>, input: &mut LevelIn<'_, '_, '_, 't>) -> Result<Stands<'t>, OdgError> {
    if stands.depth >= MOST_GROUP_DEPTH {
        return Err(OdgError::TooComplex { what: "groups nested", max: MOST_GROUP_DEPTH as u64 });
    }
    let name = input.names.attrs(el).peek(Ns::Draw, "name").unwrap_or_default();
    drop(numbered.bound.take(&mut input.pcx.groups, name));
    Ok(Stands { group: Some(el), depth: stands.depth.saturating_add(1) })
}

/// Tells what the element `el` names: its automatic styles, and the file of the package that a `draw:image` shows.
fn tell_named<'t>(r: &mut Reader, el: &'t El, input: &mut LevelIn<'_, '_, '_, 't>) -> Result<(), OdgError> {
    let (set, file) = (input.cx.set, input.cx.file);
    for (family, name) in style_names::named_by(input.names, el) {
        set.find(r, family, name, file);
    }
    if let Some(package) = input.cx.package.filter(|_| input.names.is(el, Ns::Draw, "image"))
        && let Some(name) = input.names.attrs(el).peek(Ns::Xlink, "href").and_then(|href| resolve_href(package, href))
    {
        input.cx.shared.name_picture(r, name)?;
    }
    Ok(())
}

/// Notes the shape in the page's index as a read that builds it does, but for what only the shape says.
fn count(sc: &mut Scope<'_, '_>, Passed { numbered: shape, is_group, group }: Passed<'_>) {
    if shape.face.is_some() {
        let group = group.and_then(|el| sc.numbers.get(&(el as *const El as usize))).map_or(0, |group| group.ordinal);
        sc.index.note_face(shape.ordinal, group);
        return;
    }
    match group.filter(|_| shape.left_to_master) {
        Some(group) => of_master::note(sc, (shape.ordinal, shape.id), group),
        None => sc.index.note(shape.ordinal, shape.id),
    }
    if is_group {
        sc.index.note_group(shape.id);
    }
    if shape.copy {
        sc.index.note_copy(shape.id);
    }
}
