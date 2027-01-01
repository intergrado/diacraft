//! The phases of reading the children of a page or a group: the shape elements, those in hyperlinks among them, and the page's own markup.
//!
//! What is made of a shape at the top level of a page is the read's scope to say ([`crate::read::scope`]): it stays in the level's list, whole or with little of what it holds, or it is noted and let go
//! of, or it is not built.

use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::Passthrough;

use super::empty_groups;
use super::in_parts;
use super::links::{self, OpenLink};
use super::of_master;
use super::{Built, Cx, Kindof, Numbered, PageCx, Scope, ShapeInput, keep_element, kept_word, page_read, read_shape, shape_kind, skipped};
use crate::error::OdgError;
use crate::ext::docfile::Binding;
use crate::index::{GivenAlt, PageShapes, PageSource};
use crate::read::Reader;
use crate::read::document::comments;
use crate::read::document::layers;
use crate::read::parts::Weight;
use crate::read::scope::Scope as ReadScope;
use crate::read::values::names::{Names, Ns};
use crate::write::elements::groups::FaceMark;
use crate::write::save::bare_shape::bare;

/// What reading one level needs.
pub(super) struct LevelIn<'a, 'c, 's, 't> {
    pub(super) names: &'a mut Names<'t>,
    pub(super) cx: &'a mut Cx<'c>,
    pub(super) pcx: &'a mut PageCx,
    pub(super) sc: &'a mut Scope<'s, 't>,
    pub(super) is_page: bool,
    /// The hyperlinks the walk of the level is in, the outermost first.
    pub(super) links: Vec<OpenLink>,
}

/// What one level holds while it is read.
#[derive(Default)]
pub(super) struct LevelOut {
    pub(super) shapes: Vec<Built>,
    pub(super) passthrough: Passthrough,
    pub(super) face: Option<(Box<Built>, FaceMark)>,
    pub(super) layer_sets: usize,
    /// How many shapes were met, those that were let go of or skipped among them.
    pub(super) met: usize,
    /// Where the last of them is.
    pub(super) last: Last,
    /// What the shape that the list ends with holds, in a read in parts that has it there whole ([`in_parts`]).
    pub(super) whole: Option<Weight>,
}

/// Where the last shape that a level met is.
#[derive(Clone, Copy, Default)]
pub(super) enum Last {
    /// In the level's list.
    #[default]
    InTheList,
    /// It was a group that was noted, whose own markup is at this place among the page's notes.
    Noted(usize),
    /// It was let go of whole, or not built.
    Gone,
}

/// Reads the children of `parent`: each shape element read, the other children kept in the passthrough. What each child of a page cost is measured ([`Reader::child_done`]) and
/// told to the page's entry of the index, and a read that keeps no shapes lets go of what it made before the next is read.
pub(super) fn read_children<'t>(r: &mut Reader, parent: &'t El, input: &mut LevelIn<'_, '_, '_, 't>, out: &mut LevelOut) -> Result<(), OdgError> {
    for node in &parent.children {
        let Node::El(child) = node else { continue };
        let mark = input.names.enter(child);
        if input.is_page {
            read_counted_child(r, child, parent, input, out)?;
        } else {
            read_child(r, child, parent, input, out)?;
        }
        input.names.leave(mark);
    }
    if input.is_page { in_parts::page_ends(r, input.sc, out) } else { Ok(()) }
}

/// One child element of a page, with what it cost measured. Never inlined: what it costs is a large value, and the frame of [`read_children`] stands on the stack once for each group that a shape is nested
/// in, where no member comes here.
#[inline(never)]
fn read_counted_child<'t>(
    r: &mut Reader,
    child: &'t El,
    parent: &'t El,
    input: &mut LevelIn<'_, '_, '_, 't>,
    out: &mut LevelOut,
) -> Result<(), OdgError> {
    let start = r.child_start();
    read_child(r, child, parent, input, out)?;
    if !r.keeps_shapes() {
        let_go(input, out);
    }
    input.sc.index.read_mut().add(r.child_done(start));
    Ok(())
}

/// Lets go of what a child of a page made: its shapes and kept markup, its glued ends, its places in the index and its comment. The steps that follow the page's children are given a page that has none
/// of them.
fn let_go(input: &mut LevelIn<'_, '_, '_, '_>, out: &mut LevelOut) {
    out.shapes.clear();
    out.passthrough = Passthrough::new();
    let scope = &mut input.sc;
    scope.connects.clear();
    scope.glued.clear();
    scope.index = PageShapes::new(scope.index.source);
    input.pcx.annotations.taken.clear();
}

/// One child element of a level, or of a hyperlink in it (`parent` is the page's or the group's element all the same).
#[inline(always)]
pub(super) fn read_child<'t>(
    r: &mut Reader,
    child: &'t El,
    parent: &'t El,
    input: &mut LevelIn<'_, '_, '_, 't>,
    out: &mut LevelOut,
) -> Result<(), OdgError> {
    let modelled_before = out.met;
    match shape_kind(input.names, child) {
        Some(kind) => read_shape_child(r, child, parent, kind, input, out),
        None if input.sc.links.contains(&(child as *const El as usize)) => links::read_link(r, child, parent, input, out),
        // A hyperlink round no shape is markup of the page or of the group.
        None if links::is_link(input.names, child) => {
            r.keep(links::WORD);
            keep_element(r, input.names, &mut out.passthrough, modelled_before, child)
        }
        None if input.is_page => read_page_child(r, child, modelled_before, input, out),
        None => {
            r.keep(kept_word(input.names, child, false));
            keep_element(r, input.names, &mut out.passthrough, modelled_before, child)
        }
    }
}

/// A shape element of the level: built, and at the top level of a page noted or skipped where the read is asked for no more of it. A member of a group is read as its group is.
#[inline(always)]
fn read_shape_child<'t>(
    r: &mut Reader,
    child: &'t El,
    parent: &'t El,
    kind: Kindof,
    input: &mut LevelIn<'_, '_, '_, 't>,
    out: &mut LevelOut,
) -> Result<(), OdgError> {
    let numbered = input.sc.numbers.get(&(child as *const El as usize)).copied().unwrap_or(Numbered {
        ordinal: 0,
        id: 0,
        copy: false,
        modelled: false,
        bound: Binding::No,
        face: None,
        left_to_master: false,
    });
    // A group with nothing in it that no entry places is no shape of the drawing, whatever the read is asked for.
    if empty_groups::is_left(&numbered) {
        empty_groups::leave(r, child, input.sc);
        return Ok(());
    }
    let asked = if input.is_page { r.scope.of(input.sc.index.source, numbered.ordinal) } else { ReadScope::Keep };
    match asked {
        ReadScope::Keep if input.is_page && r.scope.taking().is_some() => in_parts::build(r, child, parent, (kind, numbered), input, out),
        ReadScope::Keep => build_child(r, child, parent, (kind, numbered), input, out),
        _ => read_less(r, child, parent, (kind, numbered, asked), input, out),
    }
}

/// A shape element at the top level of a page of which the read is asked for no more than `asked`. Never inlined: the frame of the caller stands on the stack once for each group that a shape is
/// nested in, and no member of a group comes here.
#[inline(never)]
fn read_less<'t>(
    r: &mut Reader,
    child: &'t El,
    parent: &'t El,
    (kind, numbered, asked): (Kindof, Numbered, ReadScope),
    input: &mut LevelIn<'_, '_, '_, 't>,
    out: &mut LevelOut,
) -> Result<(), OdgError> {
    match asked {
        ReadScope::Keep => build_child(r, child, parent, (kind, numbered), input, out),
        ReadScope::Skip if !skipped::may_hold_a_marker(r, child, input) => {
            skipped::pass(r, child, input)?;
            links::pass(r, &mut input.links)?;
            out.met = out.met.saturating_add(1);
            out.last = Last::Gone;
            Ok(())
        }
        ReadScope::Skip | ReadScope::Note => note_child(r, child, parent, (kind, numbered), input, out),
        // The whole shape is let go of as a noted one is, and what is left of it stands in the list for it.
        ReadScope::Bare { places } => bare_child(r, child, parent, (kind, numbered), places, input, out),
    }
}

/// A shape that is built to be noted, and let go of.
#[inline(never)]
fn note_child<'t>(
    r: &mut Reader,
    child: &'t El,
    parent: &'t El,
    of: (Kindof, Numbered),
    input: &mut LevelIn<'_, '_, '_, 't>,
    out: &mut LevelOut,
) -> Result<(), OdgError> {
    let held = r.begins_noted();
    let (connects, glued) = (input.sc.connects.len(), input.sc.glued.len());
    build_child(r, child, parent, of, input, out)?;
    let rows = page_read::rows_since(r, input.sc, (connects, glued));
    if let Some(built) = out.shapes.pop() {
        let shape = page_read::as_on_the_page(r, input.sc, Arc::new(built.shape))?;
        out.last = input.sc.notes.take(shape, rows).map_or(Last::Gone, Last::Noted);
    }
    r.let_go_of_noted(held);
    Ok(())
}

/// A shape that is built to be let go of, and stands in the list as little of itself.
#[inline(never)]
fn bare_child<'t>(
    r: &mut Reader,
    child: &'t El,
    parent: &'t El,
    of: (Kindof, Numbered),
    places: bool,
    input: &mut LevelIn<'_, '_, '_, 't>,
    out: &mut LevelOut,
) -> Result<(), OdgError> {
    let held = r.begins_noted();
    build_child(r, child, parent, of, input, out)?;
    if let Some(built) = out.shapes.last_mut() {
        built.shape = bare(&built.shape, places);
    }
    r.let_go_of_noted(held);
    Ok(())
}

/// Builds a shape of the level, or the figure of the group the level is of. A group's members are read within the call of [`read_shape`], so this holds little: what is done with the shape is
/// [`hold_built`]'s.
#[inline(always)]
pub(super) fn build_child<'t>(
    r: &mut Reader,
    child: &'t El,
    parent: &'t El,
    (kind, numbered): (Kindof, Numbered),
    input: &mut LevelIn<'_, '_, '_, 't>,
    out: &mut LevelOut,
) -> Result<(), OdgError> {
    let Numbered { ordinal, id, copy, bound, .. } = numbered;
    let built = read_shape(
        r,
        ShapeInput {
            names: &mut *input.names,
            cx: &mut *input.cx,
            el: child,
            kind,
            pcx: &mut *input.pcx,
            sc: &mut *input.sc,
            numbered: (ordinal, id, copy, bound),
        },
    )?;
    hold_built(r, parent, (kind, numbered), built, input, out)
}

/// Puts a shape that was built in the level's list, or on the group whose figure it is, and tells the page's index of it.
#[inline(never)]
fn hold_built<'t>(
    r: &mut Reader,
    parent: &'t El,
    (kind, numbered): (Kindof, Numbered),
    mut built: Box<Built>,
    input: &mut LevelIn<'_, '_, '_, 't>,
    out: &mut LevelOut,
) -> Result<(), OdgError> {
    let Numbered { ordinal, id, copy, face: figure, left_to_master, .. } = numbered;
    // A group's face is the group's, and no shape of the level.
    if let Some(mark) = figure {
        let (group, of) = input.sc.numbers.get(&(parent as *const El as usize)).map_or((0, 0), |g| (g.ordinal, g.id));
        input.sc.index.note_face(ordinal, group);
        if let Some((text, format)) = built.natives.as_ref().and_then(|natives| Some((natives.text?, natives.format))) {
            input.sc.index.note_face_words(of, (text, format));
        }
        out.face = Some((built, mark));
        return Ok(());
    }
    links::hold(r, &mut input.links, &mut built)?;
    // Its place among all the shapes of the page is its place in the drawing order where the file says none, whichever of them stay.
    if input.is_page {
        built.z.get_or_insert(i64::try_from(out.met).unwrap_or(i64::MAX));
    }
    out.met = out.met.saturating_add(1);
    out.last = Last::InTheList;
    // A deleted-member marker on an element (item 7): no shape of the index, of the high-water mark or of any count.
    if built.shape.del {
        input.sc.index.note_marker(ordinal);
        r.holds_shape();
        out.shapes.push(*built);
        return Ok(());
    }
    if left_to_master {
        of_master::note(input.sc, (ordinal, id), parent);
    } else {
        input.sc.index.note(ordinal, id);
        r.report.stats.shapes = r.report.stats.shapes.saturating_add(1);
    }
    if kind == Kindof::Group {
        input.sc.index.note_group(id);
    } else if built.shape.children.iter().any(|member| member.del) {
        // The element holds no member, so the markers are all there is of the group's.
        input.sc.index.note_once_group(id);
    }
    if copy {
        input.sc.index.note_copy(id);
    }
    if built.tier2 {
        input.sc.index.note_tier2(id);
        input.sc.index.note_shape_colour_formulas(id, &built.shape.sheet, |n| r.take_items(n))?;
        input.sc.index.note_run_colour_rows(id, &built.shape.sheet, |n| r.take_items(n))?;
    }
    if built.unrouted {
        input.sc.index.note_unrouted(id, built.skew.take());
    }
    if let Some(route) = built.file_route.take() {
        input.sc.index.note_file_route(id, *route);
    }
    let link = (built.shape.master, built.shape.master_shape);
    let words = built.master_words && link != (None, None);
    match built.given_alt.take() {
        Some((link, rows)) => input.sc.index.note_given_alt(GivenAlt { id, link, rows, words }),
        None if words => input.sc.index.note_given_alt(GivenAlt { id, link, rows: Vec::new(), words }),
        None => {}
    }
    if input.is_page {
        built.index_stale(&mut input.sc.index);
    }
    if let Some(natives) = built.natives.take() {
        input.sc.index.note_natives(id, natives);
    }
    r.holds_shape();
    out.shapes.push(*built);
    Ok(())
}

/// A child of a page that is no shape element.
fn read_page_child<'t>(
    r: &mut Reader,
    child: &'t El,
    modelled_before: usize,
    input: &mut LevelIn<'_, '_, '_, 't>,
    out: &mut LevelOut,
) -> Result<(), OdgError> {
    match input.names.element(child) {
        // A page's own layer set is read for its `Layer` rows, and held whole beside them, as the page's other markup is.
        (Ns::Draw, "layer-set") => {
            // Only the first is read, and it is held beside its rows unless they say all of it.
            out.layer_sets += 1;
            if out.layer_sets > 1 || !layers::rows_say_all(input.names, child) {
                keep_element(r, input.names, &mut out.passthrough, modelled_before, child)?;
            }
        }
        // A page's comment is the document's, and no markup is kept beside it, unless the model cannot hold it exactly.
        (ns, "annotation") if comments::is_annotation(ns, "annotation") && matches!(input.sc.index.source, PageSource::Page(_)) => {
            if !comments::take(r, input.names, child, &mut input.pcx.annotations)? {
                r.keep("annotation");
                keep_element(r, input.names, &mut out.passthrough, modelled_before, child)?;
            }
        }
        _ => {
            r.keep("page_child");
            keep_element(r, input.names, &mut out.passthrough, modelled_before, child)?;
        }
    }
    Ok(())
}
