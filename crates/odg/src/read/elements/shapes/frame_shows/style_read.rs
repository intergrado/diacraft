//! The phases of a shape's style: the links, the graphic cells, the text cells and their tab stops.

use std::collections::HashSet;
use std::rc::Rc;

use diacraft_doc::{Cell, CellAddr, Held, HeldGroup, Passthrough, Shape, Sheet};

use super::super::super::text::TextOut;
use super::shape_state::ShapeRead;
use super::{automatic_keys, view_from};
use crate::error::OdgError;
use crate::ext::fingerprint::{is_fingerprinted_cell, is_shadow_cell};
use crate::ext::names;
use crate::ext::native::gradient::ROTATES;
use crate::read::kept::held;
use crate::read::styling::props::{self, Base, Out, SaidCells, Serves, View};
use crate::read::styling::sheets;
use crate::read::styling::stop_trans;
use crate::read::styling::styles::{Family, Kind, P, Resolved, StyleSet};
use crate::read::styling::typed::Typed;
use crate::read::values::cells;
use crate::read::values::names::{Attrs, Ns};
use crate::read::{Reader, cost};

/// The styles a shape links to: its line, fill and text.
pub(super) struct StyleLinks {
    pub(super) line: Option<usize>,
    pub(super) fill: Option<usize>,
    pub(super) text_link: Option<usize>,
}

/// The text cells and what they give the shape: its local cells, the text link's, its size and its layers.
type TextCells = (Out, Out, Option<f64>, Vec<(Rc<Resolved>, Serves)>);

/// The links: the first common style of the graphic chain, or the root, for the line, the fill and the text. The style that `draw:text-style-name` names gives no link.
pub(super) fn common_links(r: &mut Reader, cx: &mut super::super::Cx<'_>, graphic: Option<usize>) -> StyleLinks {
    let set = cx.set;
    let link = graphic.and_then(|g| cx.res.link(r, set, g));
    StyleLinks { line: link, fill: link, text_link: link }
}

/// The three links DiaCraft wrote, when each names a common style.
/// The names were looked up once, when the style was read (`StyleSet::resolve`); none is hashed again for each pair.
pub(super) fn written_links(r: &mut Reader, set: &StyleSet, graphic: Option<usize>, tier2: bool, links: &mut StyleLinks) {
    if let Some(linked) = graphic.and_then(|g| set.get(g)).filter(|s| tier2 && !s.common).and_then(|s| s.dia.linked) {
        match linked {
            Some([l, f, t]) => {
                links.line = Some(l);
                links.fill = Some(f);
                links.text_link = Some(t);
            }
            None => {
                r.warn("diacraft_links_unknown", || "a shape's DiaCraft links name a style the drawing does not have; its parent is used".to_owned())
            }
        }
    }
}

/// The line and fill cells: what the automatic styles set and the links do not give.
pub(super) fn line_fill_cells(
    r: &mut Reader,
    cx: &mut super::super::Cx<'_>,
    base: &Base,
    graphic: usize,
    links: &StyleLinks,
    local: &mut Out,
) -> Result<(), OdgError> {
    let set = cx.set;
    let resolved = cx.res.resolved(r, set, graphic)?;
    let mut own_keys = HashSet::new();
    automatic_keys(set, &resolved, &mut own_keys);
    let own = |k: Kind, p: P| k == Kind::Graphic && !props::is_text_block(p) && own_keys.contains(&(k, p));
    let full_view = view_from(r, cx, &[Some(graphic)])?;
    let mut full = Out::default();
    props::line_fill(r, &full_view, &own, base, &mut full);
    let line_view = view_from(r, cx, &[links.line])?;
    let mut against_line = Out::default();
    props::line_fill(r, &line_view, &own, base, &mut against_line);
    let against_fill = if links.fill == links.line {
        None
    } else {
        let fill_view = view_from(r, cx, &[links.fill])?;
        let mut out = Out::default();
        props::line_fill(r, &fill_view, &own, base, &mut out);
        Some(out)
    };
    let fill_against = against_fill.as_ref().unwrap_or(&against_line);
    let carries_data = set.get(graphic).is_some_and(|style| !style.dia.tier2.is_empty());
    let said_shadow = carries_data.then(|| shadow_of(&full.direct));
    let said_itself: Vec<&'static str> = full.direct.iter().map(|(name, _)| *name).filter(|name| is_fingerprinted_cell(name)).collect();
    // A gradient that says no switch, which is one of DiaCraft's own.
    let turns = full.stops.is_some() && !full.direct.iter().any(|(name, _)| *name == ROTATES);
    let (fill_cells, line_cells): (Vec<_>, Vec<_>) =
        full.direct.into_iter().partition(|(name, _)| diacraft_doc::cell_info(None, name).class.family() == Some(diacraft_doc::Family::Fill));
    let mut kept = sheets::differing(r, Out { direct: line_cells, ..Out::default() }, &against_line);
    let fill_kept =
        sheets::differing(r, Out { direct: fill_cells, stops: full.stops, stops_through: full.stops_through, ..Out::default() }, fill_against);
    kept.direct.extend(fill_kept.direct);
    kept.stops = fill_kept.stops;
    // Over a style whose gradient is another program's, which says 0, the shape says the default of its own.
    if turns && fill_against.direct.iter().any(|(name, _)| *name == ROTATES) {
        kept.direct.push((ROTATES, cells::plain(1.0)));
    }
    local.direct.extend(kept.direct);
    local.stops = kept.stops;
    local.stops_through = fill_kept.stops_through;
    let above = cx.res.parent_of(graphic);
    let mut styles = stop_trans::Styles { set, res: &mut *cx.res, defaults: &cx.sheets.defaults };
    styles.put(r, &full_view, &own, above, local)?;
    local.other_ends = full.other_ends;
    if carries_data {
        local.said = said_by_markup(r, &full_view, base, &own_keys);
        local.said.own.extend(said_itself);
        local.said.shadow = said_shadow;
    }
    Ok(())
}

/// The cells of a shadow among `cells`, as a sheet that holds nothing else.
fn shadow_of(cells: &[(&'static str, Cell)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, cell) in cells.iter().filter(|(name, _)| is_shadow_cell(name)) {
        // (An empty sheet has room for the six.)
        let _ = sheet.set_cell(&CellAddr::direct(name), cell.clone());
    }
    sheet
}

/// What the whole chain of the automatic style says of the cells that have a fingerprint, whatever the links give as well, and which of those of the text block it says by the keys of the style itself. (The notes of the
/// conversion were made when the cells were: they are not made twice.)
fn said_by_markup(r: &mut Reader, view: &View<'_>, base: &Base, own_keys: &HashSet<(Kind, P)>) -> SaidCells {
    let noted = std::mem::take(&mut r.report.kept);
    let mut all = Out::default();
    props::line_fill(r, view, &|_, _| true, base, &mut all);
    props::text_block(r, view, &|_, _| true, &mut all);
    let mut itself = Out::default();
    props::text_block(r, view, &|kind, p| own_keys.contains(&(kind, p)), &mut itself);
    r.report.kept = noted;
    all.direct.retain(|(name, _)| is_fingerprinted_cell(name));
    // The line's transparency is read on steps of a half percent; the fingerprint is of what the attribute says.
    if let Some((Typed::Share(Some(share)), _)) = view.typed(r, Kind::Graphic, P::StrokeOpacity) {
        for (_, cell) in all.direct.iter_mut().filter(|(name, _)| *name == "LineColorTrans") {
            *cell = cells::plain(cells::round9((1.0 - share).clamp(0.0, 1.0)));
        }
    }
    SaidCells { cells: all.direct, own: itself.direct.into_iter().map(|(name, _)| name).collect(), other_ends: all.other_ends, shadow: None }
}

/// The text cells: what the text chain gives and the text link cannot reach.
pub(super) fn text_cells(
    r: &mut Reader,
    cx: &mut super::super::Cx<'_>,
    base: &Base,
    graphic: Option<usize>,
    paragraph: Option<usize>,
    text_link: Option<usize>,
) -> Result<TextCells, OdgError> {
    let set = cx.set;
    let text_view = view_from(r, cx, &[paragraph, graphic])?;
    let link_view = view_from(r, cx, &[text_link])?;
    let mut keys: Vec<(Kind, P)> = Vec::new();
    for (resolved, serves) in &text_view.layers {
        if *serves != Serves::All {
            continue;
        }
        for (key, _) in resolved.iter() {
            let text_side = key.0 != Kind::Graphic || props::is_text_block(key.1);
            if text_side && !keys.contains(key) {
                keys.push(*key);
            }
        }
    }
    let mut own_keys = HashSet::new();
    for (kind, p) in keys {
        let mine = text_view.hit(r, kind, p).map(|h| h.found.style);
        let theirs = link_view.hit(r, kind, p).map(|h| h.found.style);
        if mine.is_some() && mine != theirs {
            own_keys.insert((kind, p));
        }
    }
    let own = |k: Kind, p: P| own_keys.contains(&(k, p));
    let full_size = sheets::view_size(r, set, cx.res, &text_view, base.size);
    let link_size = sheets::view_size(r, set, cx.res, &link_view, base.size);
    let mut full_text = sheets::convert(r, &mut cx.texts, &text_view, &own, full_size, base, true)?;
    full_text.tabs = r.tabs_from_the_edge(&text_view, text_view.tabs().cloned())?;
    let mut against = sheets::convert(r, &mut cx.texts, &link_view, &own, link_size, base, true)?;
    against.tabs = r.tabs_from_the_edge(&link_view, link_view.tabs().cloned())?;
    let layers = text_view.layers;
    Ok((full_text, against, full_size, layers))
}

/// The paragraph style that gives a shape's words something beside its graphic style: the one `draw:text-style-name` names gives a paragraph nothing, but on a dimension line, where an automatic one
/// counts.
pub(super) fn words_style(r: &mut Reader, cx: &super::super::Cx<'_>, object: Option<&str>, attrs: &Attrs<'_>) -> Option<usize> {
    let at = cx.set.find(r, Family::Paragraph, attrs.peek(Ns::Draw, "text-style-name")?, cx.file)?;
    (object == Some("measure") && cx.set.get(at).is_some_and(|style| !style.common)).then_some(at)
}

/// The tab stops of the first paragraph's own style, where the style that the shape names says the same or says nothing at all: LibreOffice draws a paragraph's own stops, and none that the shape's
/// style alone says. Their places count from the paragraph's indent. The text link's stops need no cells.
pub(super) fn own_tab_stops(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>, t: &TextOut<'_>) -> Result<(), OdgError> {
    let Some(own) = t.odf.first().and_then(|paragraph| paragraph.style) else { return Ok(()) };
    let Some(name) = state.attrs.peek(Ns::Draw, "text-style-name") else { return Ok(()) };
    let graphic = state.graphic;
    let set = state.cx.set;
    let cx = &mut *state.cx;
    let Some(named) = set.find(r, Family::Paragraph, name, cx.file) else { return Ok(()) };
    let Some(stops) = view_from(r, cx, &[Some(own)])?.tabs().cloned() else { return Ok(()) };
    // Equal stops are one list, so no stop is read for a shape, however many the two styles hold.
    let says_nothing = set.get(named).is_some_and(|style| style.states_nothing());
    if !says_nothing && !sheets::same_tabs(view_from(r, cx, &[Some(named)])?.tabs(), Some(&stops)) {
        return Ok(());
    }
    let own_view = view_from(r, cx, &[Some(own), graphic])?;
    let stops = r.tabs_from_the_edge(&own_view, Some(stops))?;
    let link = graphic.and_then(|g| cx.res.link(r, set, g));
    let link_view = view_from(r, cx, &[link])?;
    let linked = r.tabs_from_the_edge(&link_view, link_view.tabs().cloned())?;
    state.sheet.sections.retain(|section| section.name.as_str() != "Tabs");
    if !sheets::same_tabs(linked.as_ref(), stops.as_ref()) {
        sheets::apply(r, &mut state.sheet, Out { tabs: stops, ..Out::default() })?;
    }
    Ok(())
}

/// Tab stops equal to those the text link gives are not local, as any other cell.
pub(super) fn tab_stops(r: &mut Reader, full_text: Out, against: &Out, local: &mut Out) {
    let text_out = sheets::differing(r, full_text, against);
    local.direct.extend(text_out.direct);
    local.paragraph = text_out.paragraph;
    local.character = text_out.character;
    local.tabs = text_out.tabs;
}

/// Whether the shape takes `LineCap` 1 as a local cell (4): its chain names no `svg:stroke-linecap`, and it is a line or a measure line
/// (`line`) or its stroke is a dash. LibreOffice draws flat ends there; any other shape keeps the root style's round corners. **So does a line that
/// DiaCraft drew before it said a cap** ([`is_round_unsaid`]). The chain is asked once for each style, and about its cap only where that can matter.
pub(super) fn flat_ends(r: &mut Reader, cx: &mut super::super::Cx<'_>, graphic: Option<usize>, line: bool) -> Result<bool, OdgError> {
    if let Some(known) = cx.shared.flat_ends.get(&(graphic, line)) {
        return Ok(*known);
    }
    let view = view_from(r, cx, &[graphic])?;
    let dashed = view.value(r, Kind::Graphic, P::Stroke) == Some("dash");
    let unsaid = (line || dashed) && view.value(r, Kind::Graphic, P::StrokeLinecap).is_none();
    let flat = unsaid && !is_round_unsaid(r, &view, graphic, dashed);
    r.take_items(1)?;
    cx.shared.flat_ends.insert((graphic, line), flat);
    Ok(flat)
}

/// Whether a line or a `dashed` outline whose styles name no cap is one that DiaCraft drew with round ends. Up to 0.3.0 it named no cap for them; since then it names the cap of everything it draws. The style
/// tells it, whoever wrote the file last:
///
/// * **A dash**, by its name: a dash of DiaCraft's own says in its name when it is the flat form.
/// * **A solid line**, by DiaCraft's data on the shape's own style: a master, or connection points that are its own. A line of another program has neither, whatever was changed on it in DiaCraft.
fn is_round_unsaid(r: &mut Reader, view: &View<'_>, graphic: Option<usize>, dashed: bool) -> bool {
    if dashed {
        return props::dash_of(r, view).and_then(|dash| dash.own).is_some_and(|(_, flat)| !flat);
    }
    let own = graphic.and_then(|at| view.set.get(at)).filter(|style| !style.common).map(|style| &style.dia);
    own.is_some_and(|dia| dia.drawn && (dia.glue_own || dia.tier2.iter().any(|(local, _)| local == names::MASTER)))
}

/// Holds that the file named no cap on a shape that was given the flat one: the model writer then writes none while `LineCap` is as read.
pub(super) fn hold_no_cap(r: &mut Reader, cx: &mut super::super::Cx<'_>, sheet: &Sheet, shape: &mut Shape) -> Result<(), OdgError> {
    let attrs = held::intern(r, cx.shared, &[("svg:stroke-linecap", "")])?;
    // The held value, and a second node of the sheet's cells, which the cap's cell can open in a sheet whose first one is full.
    r.take_items(cost::HELD + cost::SECTION_CELLS)?;
    let values = &mut shape.ext.make_mut().odf.held;
    values.reserve_exact(1);
    values.push(Held { group: HeldGroup::Line, stamp: held::Value::LineJoin.stamp(sheet), attrs, kept: Passthrough::new() });
    Ok(())
}
