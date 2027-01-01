//! The links and local cells that the styles of a shape give it.

use std::rc::Rc;

use diacraft_doc::Links;

use super::turns::Turns;
use super::{pattern_on, style_read};
use crate::error::OdgError;
use crate::read::elements::shapes::{Cx, ShapeStyle};
use crate::read::styling::props::Out;
use crate::read::{ITEMS_PER_CELL, Reader};

/// The links and local cells of a shape whose `draw:style-name` is `graphic`, with its DiaCraft data when `tier2` (a copy has none), for an element whose words go as far as `turns` says, worked out
/// once for each such set. `words` is the paragraph style that gives the shape's words something: the one `draw:text-style-name` names gives a
/// paragraph nothing, but on a dimension line.
pub(super) fn shape_style(
    r: &mut Reader,
    cx: &mut Cx<'_>,
    graphic: Option<usize>,
    words: Option<usize>,
    tier2: bool,
    turns: Turns,
) -> Result<Rc<ShapeStyle>, OdgError> {
    if let Some(done) = cx.styles.get(&(graphic, words, tier2, turns)) {
        return Ok(Rc::clone(done));
    }
    let set = cx.set;
    let base = cx.sheets.base();
    let sheet_of = |at: Option<usize>| at.and_then(|i| set.get(i)).and_then(|s| s.sheet).unwrap_or(0);
    // The links: the first common style of the graphic chain, or the root.
    let mut style_links = style_read::common_links(r, cx, graphic);
    // The three links DiaCraft wrote, when each names a common style.
    // The names were looked up once, when the style was read (`StyleSet::resolve`); none is hashed again for each pair.
    style_read::written_links(r, set, graphic, tier2, &mut style_links);
    let links = Links { line: Some(sheet_of(style_links.line)), fill: Some(sheet_of(style_links.fill)), text: Some(sheet_of(style_links.text_link)) };
    let mut local = Out::default();
    // Line and fill cells: what the automatic styles set and the links do not give.
    if let Some(g) = graphic {
        style_read::line_fill_cells(r, cx, &base, g, &style_links, &mut local)?;
    }
    // Text cells: what the text chain gives and the text link cannot reach.
    let (full_text, against, full_size, text_layers) = style_read::text_cells(r, cx, &base, graphic, words, style_links.text_link)?;
    // Tab stops equal to those the text link gives are not local, as any other cell.
    style_read::tab_stops(r, full_text, &against, &mut local);
    // Whether the words run down is for the shape's own style to say, and words that run down turn its margins and alignments.
    turns.apply(r, cx, graphic, &mut local)?;
    let text_size = full_size.unwrap_or(base.size);
    let patterns = (pattern_on(cx, links, &local, "FillPattern"), pattern_on(cx, links, &local, "LinePattern"));
    let made = Rc::new(ShapeStyle { links, local, text_layers, text_size, patterns });
    r.take_items(made.local.cells())?;
    // The style is kept for every shape of the part that names it.
    r.holds_for_later(made.local.cells().saturating_add(2).saturating_mul(ITEMS_PER_CELL));
    cx.styles.insert((graphic, words, tier2, turns), Rc::clone(&made));
    Ok(made)
}
