//! What a page's theme does with the shapes a command has just made (`docs/commands/themes.md`): they follow the theme, or, with
//! Apply Theme to New Shapes off, keep their own look. A command that knows the `ID`s of what it made calls [`new_shapes`]; one that builds shapes by rules of its own (an import, a chart,
//! a menu item) calls [`new_shapes_above`] last in its edit, with the [`shapes_floor`] it took before.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, MAX_SHAPE_DEPTH, Shape, Value};

use super::super::masters::{Masters, master_shape};
use super::{
    COLOUR_SCHEME, FOLLOW_PAGE, MAX_FOLLOWED_SHAPES, MAX_THEMED_SHAPES, follow_found, follow_page_theme_all, reads_theme_style, selection_of,
    theme_style_id, whole,
};
use crate::draw::{Problem, shape_mut};

/// What a command that has just made the shapes `ids` on `page` does with the page's theme, inside its own edit. With `follow`, the person's Apply Theme to New Shapes, they follow it
/// ([`follow_page_theme_all`]). Without it they keep their own look: no link is written, and a shape that stands for a shape of a master says it reads no colour
/// scheme, because the theme would reach it through its master.
pub fn new_shapes(doc: &mut Document, page: u32, ids: &[u32], follow: bool) -> Result<(), Problem> {
    if follow { follow_page_theme_all(doc, page, ids) } else { keep_own_look(doc, page, ids) }
}

/// The highest `ID` on `page`: every shape a command makes after it has a higher one. It is taken before the command's edit writes anything, for [`new_shapes_above`].
pub fn shapes_floor(doc: &Document, page: u32) -> u32 {
    crate::draw::page_stats(doc, page).map_or(0, |(highest, _)| highest)
}

/// [`new_shapes`] for **every top-level shape of `page` above the `ID` `floor`** ([`shapes_floor`]): what a command made whose builder names no shape of its own. A shape that holds a
/// colour scheme of its own is left out: the build that made it in place of another has said what it reads (`solutions/schedule/parts/look.rs`). A new member of a group follows its group, so
/// none is looked for. **No number of shapes refuses it** (but the theme's own bound, [`MAX_THEMED_SHAPES`]): with `follow` they are planned together, so that a master is linked once and
/// every instance follows through it; keeping their own look they are taken in lots of [`MAX_FOLLOWED_SHAPES`].
pub fn new_shapes_above(doc: &mut Document, page: u32, floor: u32, follow: bool) -> Result<(), Problem> {
    let Some(sheet) = doc.page(page) else { return Ok(()) };
    let ids: Vec<u32> = sheet.shapes.iter().filter(|s| !s.del && s.id > floor && s.sheet.cell(COLOUR_SCHEME).is_none()).map(|s| s.id).collect();
    if follow { follow_found(doc, page, &ids) } else { ids.chunks(MAX_FOLLOWED_SHAPES).try_for_each(|lot| keep_own_look(doc, page, lot)) }
}

/// A shape made again in place of itself (a change of kind or family) keeps what it read of the page's theme, `read` being whether it read the `Theme` style before: what the change took from it,
/// or gave it through its new master, is put back. One that read no theme is held to its own look also where its new master asks the page for itself ([`asks_for_itself`]).
pub fn keep_what_it_read(doc: &mut Document, page: u32, id: u32, read: bool) -> Result<(), Problem> {
    let Some(at) = crate::draw::page_index::find_shape(doc, page, id) else { return Ok(()) };
    let Some(shape) = doc.shape(&at) else { return Ok(()) };
    let kept = reads_theme_style(doc, shape) == read && (read || !asks_the_page(doc, shape));
    if kept { Ok(()) } else { new_shapes(doc, page, &[id], read) }
}

/// Whether `shape` or a shape inside it asks the page's theme for itself through the shape of a master it stands for ([`asks_for_itself`]), with no colour scheme of its own that says
/// otherwise. At most [`MAX_THEMED_SHAPES`] shapes are looked at.
fn asks_the_page(doc: &Document, shape: &Shape) -> bool {
    let mut masters = Masters::default();
    let mut work: Vec<(&Shape, Option<u32>, usize)> = vec![(shape, None, 0)];
    let mut seen = 0_usize;
    while let Some((shape, above, depth)) = work.pop() {
        seen = seen.saturating_add(1);
        if seen > MAX_THEMED_SHAPES {
            break;
        }
        if !shape.del
            && shape.sheet.cell(COLOUR_SCHEME).is_none()
            && let Some((stands, _)) = masters.stands_for(doc, shape, above)
            && master_shape(doc, &stands).is_some_and(asks_for_itself)
        {
            return true;
        }
        if depth < MAX_SHAPE_DEPTH {
            work.extend(shape.children.iter().map(|child| (&**child, shape.master.or(above), depth + 1)));
        }
    }
    false
}

/// Whether a shape of a master asks the page's theme for itself, by the page's number (65534) in its own `ColorSchemeIndex`: how the words of a group that follows no style read the theme (a UML
/// classifier's name), and the name on an org chart card with them. Such a number is no theme of the master's own, so a new shape that is to keep its own look is given a 0 over it.
pub(in crate::theme) fn asks_for_itself(theirs: &Shape) -> bool {
    theirs.sheet.cell(COLOUR_SCHEME).and_then(|c| c.value.as_ref()).and_then(whole) == Some(FOLLOW_PAGE)
}

/// Keeps the page's theme off the new shapes `ids` and the shapes inside them: each that stands for a shape of a master, where neither it nor that shape holds a `ColorSchemeIndex`, holds
/// its own 0, which reads as no theme for colours, formats and fonts. A group that asks the theme for itself
/// ([`asks_for_itself`]) counts as holding none. A shape with no master reaches the theme by a link of
/// its own only, and is given none. A later theme, variant or colour set gives the waiting shapes of masters the page's numbers again and has them follow the style
/// (`Planner::shape`); a shape with no master takes a theme from [`super::apply`] only.
///
/// **Bounded** as following the theme is: at most [`MAX_FOLLOWED_SHAPES`] shapes named and [`MAX_THEMED_SHAPES`] looked at, and nothing is done on a page with no theme.
fn keep_own_look(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    if !selection_of(doc, page).is_some_and(|s| s.is_themed()) || theme_style_id(doc).is_none_or(|s| s == 0) {
        return Ok(());
    }
    if ids.len() > MAX_FOLLOWED_SHAPES {
        return Err(Problem::failed(format!(
            "a command puts at most {MAX_FOLLOWED_SHAPES} shapes on a themed page at a time; this one made {}",
            ids.len()
        )));
    }
    let mut places: Vec<Vec<u32>> = Vec::new();
    {
        let mut masters = Masters::default();
        let mut seen = 0_usize;
        for id in ids {
            let Some(at) = crate::draw::page_index::find_shape(doc, page, *id) else { continue };
            let Some(top) = doc.shape(&at) else { continue };
            let mut work: Vec<(Vec<u32>, &Shape, Option<u32>)> = vec![(at.path.clone(), top, None)];
            while let Some((path, shape, above)) = work.pop() {
                seen = seen.saturating_add(1);
                if seen > MAX_THEMED_SHAPES {
                    return Err(Problem::failed(format!("a command makes at most {MAX_THEMED_SHAPES} shapes on a themed page at a time")));
                }
                if !shape.del
                    && shape.sheet.cell(COLOUR_SCHEME).is_none()
                    && let Some((stands, _)) = masters.stands_for(doc, shape, above)
                    && master_shape(doc, &stands).is_some_and(|theirs| theirs.sheet.cell(COLOUR_SCHEME).is_none() || asks_for_itself(theirs))
                {
                    places.push(path.clone());
                }
                if path.len() < MAX_SHAPE_DEPTH {
                    for (k, child) in shape.children.iter().enumerate() {
                        let mut inside = path.clone();
                        inside.push(u32::try_from(k).unwrap_or(u32::MAX));
                        work.push((inside, child, shape.master.or(above)));
                    }
                }
            }
        }
    }
    for path in &places {
        let shape = shape_mut(doc, page, path).ok_or_else(|| Problem::failed("a shape of the page is not there"))?;
        Arc::make_mut(&mut shape.sheet)
            .set_cell(&CellAddr::direct(COLOUR_SCHEME), Cell::constant(Value::from_text("0")))
            .map_err(|e| Problem::failed(e.to_string()))?;
    }
    // A colour a master gives by a formula of `THEMEVAL` is the formula's default now (`new_colours.rs`).
    super::super::new_colours::settle(doc, page, ids)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/theme/apply/new_above/tests.rs"]
mod tests;
