//! Makes shapes whose places the caller has follow the page's theme, in one pass and with no walk of the page.

use diacraft_doc::{Document, ShapeRef};

use super::{MAX_FOLLOWED_SHAPES, Planner, Selection, ancestor_master, follow, note_follow, selection_of, theme_style_id};
use crate::draw::Problem;

/// Makes the shapes at `refs` (places on `page` the caller already has) follow the page's theme, as [`super::follow_page_theme`] makes one shape: **one pass, one planner and one resolver for all of
/// them, and no walk of the page to find a shape by its `ID`** (the shapes are where `refs` say). A theme colour or Use Default asks for it (`formatting`): the formula of such a cell is
/// answered by the page's theme only for a shape that reads it.
///
/// **Bounded:** at most [`MAX_FOLLOWED_SHAPES`] shapes, refused in words before the first is looked at, and the plan is held to [`super::MAX_THEMED_SHAPES`] as a theme's is. Each shape costs the depth of its
/// path (its ancestors' masters) and one look at its own links, and a master is indexed once however many shapes are its instances (`Planner::inherited`). The shapes planned are counted
/// ([`super::follow_work()`]). Nothing is done where the page selects no theme or the drawing has no `Theme` style, and a place that is no shape is passed over.
pub(crate) fn follow_page_theme_refs(doc: &mut Document, page: u32, refs: &[ShapeRef]) -> Result<(), Problem> {
    follow_refs(doc, page, refs, false)
}

/// [`follow_page_theme_refs`] for groups that draw a figure of their own (`formatting::own_figure`): each follows the `Theme` style as a shape does, a part of a structure too, which every other
/// command of the theme leaves alone. A Quick Style asks for it.
pub(crate) fn follow_page_theme_figures(doc: &mut Document, page: u32, groups: &[ShapeRef]) -> Result<(), Problem> {
    follow_refs(doc, page, groups, true)
}

/// The pass of [`follow_page_theme_refs`]. `groups_draw` says whether every group among `refs` is a figure that follows the style, whatever it is a part of.
fn follow_refs(doc: &mut Document, page: u32, refs: &[ShapeRef], groups_draw: bool) -> Result<(), Problem> {
    let Some(selection) = selection_of(doc, page).filter(Selection::is_themed) else { return Ok(()) };
    let Some(style) = theme_style_id(doc).filter(|s| *s != 0) else { return Ok(()) };
    if refs.len() > MAX_FOLLOWED_SHAPES {
        return Err(Problem::failed(format!(
            "a color of the theme is put on at most {MAX_FOLLOWED_SHAPES} shapes at a time; {} were named: pick it for fewer, or apply the theme to the page (a theme gives its shapes its own colors without a pick)",
            refs.len()
        )));
    }
    let plan = {
        let mut planner = Planner::new(doc, page, selection.numbers(), Some(style));
        planner.groups_draw = groups_draw;
        for at in refs {
            let Some(shape) = doc.shape(at) else { continue };
            planner.seen = planner.seen.saturating_add(1);
            planner.shape(&at.path, shape, ancestor_master(doc, page, &at.path))?;
        }
        note_follow(0, planner.seen);
        planner.finish()
    };
    follow(doc, &plan, style)
}
