//! The phases of merging DiaCraft's extension data into a shape's style.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{CellName, Section, SectionKey, Shape, Sheet};

use crate::ext::fingerprint::{Key, plain_format_fp, plain_of, text_fp};
use crate::ext::frame_as_master::FrameAsMaster;
use crate::ext::last_break;
use crate::ext::names::Gone;
use crate::ext::native::as_master::{Counterpart, SaidItem};
use crate::ext::native::frame_of_master::{self, FrameOfMaster};
use crate::ext::payload::{Riding, Tier2};
use crate::ext::said_cap::LineNow;
use crate::ext::section_twins;
use crate::ext::tier3::OutlineNow;
use crate::ext::units::{Of, Place};
use crate::read::values::names::Ns;
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::elements::geometry::flat::outline_in_file;
use crate::write::elements::own::{Said, Tier2Edit, is_group, let_go_of_units, names};
use crate::write::splice::attrs::TagEdit;
use crate::write::splice::styles::markers;
use crate::write::styling::{line_ends, shadow as shadow_ops};

use super::{HeldDia, MergedDia, add_edit, follow_fields, follow_model, give_id, shows_nothing};

/// The cells of the frame of a shape that its data says are its master's: in the file, and after the save.
pub(super) struct FrameItem {
    was: Option<FrameAsMaster>,
    now: Option<FrameOfMaster>,
}

/// What the style of an edited shape says after the edit, of what DiaCraft's data is made against.
#[derive(Clone, Copy)]
pub(super) struct Markup<'a> {
    /// The cells of the shadow, where the edit changes it.
    pub(super) shadow: Option<&'a Sheet>,
    pub(super) line: LineNow,
}

/// What the style carries before the edit, or `None` when there is nothing to write.
pub(super) fn before(
    ed: &mut Editor<'_, '_>,
    held: Option<usize>,
    t: &Tier2Edit,
    shadow: Option<&Sheet>,
) -> Result<Option<Arc<HeldDia>>, WriteError> {
    // A copy holds none of what its style carries: that is the data of the shape it is a copy of, and its `ID`. What it is given is its own: the edit's
    // additions and its own `ID`, in a style of its own (or none, when it adds nothing, so that it no longer repeats the other shape's `ID`).
    let was = if t.copy { Arc::new(HeldDia { pairs: ed.owned_dia(held)?, tier2: Tier2::default(), items: 0 }) } else { ed.held_dia(held)? };
    if was.pairs.is_empty()
        && t.delta.is_empty()
        && !t.stamp
        && t.onto.is_empty()
        && t.line_place.is_none()
        && !t.image_words
        && !t.no_words
        && !t.text_end
        && !crate::write::splice::shapes::extrude::brings_a_record(t)
        && shadow.is_none_or(|markup| !shadow_ops::needs_data(&t.model.sheet, markup))
    {
        return Ok(None);
    }
    Ok(Some(was))
}

/// What tier 3 found stale when the file was read is left out of what the style will carry: the model holds the markup's own reading of it.
pub(super) fn stale(ed: &mut Editor<'_, '_>, t1: &mut Tier2, t: &Tier2Edit) -> Result<(), WriteError> {
    crate::ext::tier3::drop_stale(t1, &t.stale);
    let m = &*t.model;
    // A link to a master that went stale is not written, and the shape's own copies of what it inherited are: they are in no markup.
    if t.stale.contains(&Key::Master) {
        ed.work.charge_steps(m.sheet.sections.len())?;
        crate::ext::tier3::keep_inherited(t1, m);
    }
    Ok(())
}

/// Opens the item that says which cells of the frame are the master's, so that they follow the model among those that the style carries ([`frame_of_master::open`]). A copy, whose data is another shape's, a
/// shape of a flat file and one with two ends have none after the save.
pub(super) fn frame_opened(ed: &mut Editor<'_, '_>, t1: &mut Tier2, t: &Tier2Edit) -> Result<FrameItem, WriteError> {
    let now = t
        .of_master
        .as_ref()
        .filter(|_| !ed.flat && !t.copy)
        .and_then(|master| FrameOfMaster::of(&t.model.sheet, master, &mut ed.work.master_outlines));
    let steps = std::mem::take(&mut ed.work.master_outlines.steps);
    ed.work.charge_steps(steps.saturating_add(t.stale.len()).saturating_add(t1.gone.len()))?;
    let was = frame_of_master::open(t1, now.as_ref(), &t.model.sheet, &t.stale);
    Ok(FrameItem { was, now })
}

/// What the style carries follows the model, and what the edit adds follows them both.
pub(super) fn follow(ed: &mut Editor<'_, '_>, t1: &mut Tier2, t: &Tier2Edit, pairs_empty: bool, page_at: usize) -> Result<(), WriteError> {
    let (m, d) = (&*t.model, &t.delta);
    // What the style carries follows the model.
    let masters = t1.as_master.as_ref().map_or(0, |item| item.sections.len());
    ed.work.charge_steps(t1.cells.len().saturating_add(t1.sections.len()).saturating_add(m.sheet.sections.len()).saturating_add(masters))?;
    let item = item_again(ed, t1, t, page_at)?;
    if t1.as_master.is_some() && item.is_none() {
        let of_the_path = sections_of_the_path(ed, t)?;
        t1.carry_geometry(&m.sheet, of_the_path);
    }
    follow_model(t1, m);
    carry_held_words(t1, m);
    // What the edit adds.
    let (put, taken) = (d.cells.len().saturating_add(d.removed_cells.len()), d.sections.len().saturating_add(d.removed_sections.len()));
    ed.work.charge_steps(put.saturating_add(taken).saturating_add(t1.sections.len()).saturating_add(t1.gone.len().saturating_mul(2)))?;
    add_edit(t1, d);
    d.let_go_of_turns(&mut t1.gone);
    ed.work.charge_steps(d.units.len().saturating_add(t1.units.cells.len()))?;
    t1.units.set(&d.units, Of::Shape);
    let_go_of_units(&mut t1.units, &t.rebuilt, &m.sheet);
    if let Some(item) = item {
        put_item(ed, t1, t, item)?;
    }
    text_with_rows(ed, t1, t, page_at)?;
    // A 1-D element whose style carried none of DiaCraft's data was read with the page-level default of its label's angle where it is an ordinary connector, and the
    // reader gives that default to no style that carries data: data made for it now carries the angle the shape holds, so that the label stays as it was read.
    // (`units` alone is no such data.)
    if (t.copy || pairs_empty)
        && !(d.only_units() && t1.holds_nothing_but_id())
        && m.sheet.cells.has_end("BeginX")
        && let Some(angle) = m.sheet.cells.get("TxtAngle")
        && !t1.cells.contains_key("TxtAngle")
    {
        ed.work.charge_steps(1)?;
        t1.cells.insert(CellName::new("TxtAngle"), angle.clone());
    }
    // The cells of a connector's ends that the file's glue rebuilds are carried by nothing: the model's copy `follow_model` made of one the style held is let go.
    if !t.rebuilt.is_empty() {
        ed.work.charge_steps(t1.cells.len().saturating_add(t1.gone.len()))?;
        t1.cells.retain(|name, _| !t.rebuilt.contains(&name.as_str()));
        t1.gone.retain(|g| !matches!(g, Gone::Cell(n) if t.rebuilt.contains(&n.as_str())));
    }
    follow_fields(t1, m, d.fields);
    t1.line_place = t.line_place;
    t1.image_words = t.image_words;
    t1.no_words = t.no_words;
    t1.text_end = t.text_end;
    t1.block_of_markup = t.block.of_markup;
    names::said_by_the_element(t1, d.draw_name.as_deref());
    if d.attributes {
        ed.work.charge_steps(1)?;
        names::follow_attributes(t1, m);
    }
    rows_of_the_look(ed, t1, t, page_at)
}

/// **A section of words that the model holds is not gone.** The file may say that the shape has none, so that its master's is read. A read gives such a shape the master's cells for its own where its link
/// to the style of the theme would hide them (`diacraft_doc::LeftLinks`), and data that is written again carries them.
fn carry_held_words(t1: &mut Tier2, m: &Shape) {
    if m.sheet.links.text.is_none_or(|style| style == 0) || (m.master.is_none() && m.master_shape.is_none()) {
        return;
    }
    let of_words = m.sheet.sections.iter().filter(|section| matches!(section.name.as_str(), "Character" | "Paragraph" | "Tabs"));
    let held: HashMap<SectionKey, &Arc<Section>> = of_words.map(|section| (SectionKey::new(section.name.as_str(), section.ix), section)).collect();
    let mut put = Vec::new();
    t1.gone.retain(|gone| {
        let section = if let Gone::Section(key) = gone { held.get(key) } else { None };
        put.extend(section.map(|section| Arc::clone(section)));
        section.is_none()
    });
    section_twins::put_over(&mut t1.sections, put);
}

/// What the item of the shape says of its outline once it is made again (item 8), `t1` being what the file's data says of the shape. `None` where every outline is carried
/// whole: the shape stands for no master's or has none of its outlines, the file is a flat one, which holds no masters, or no reader could judge the item by the outline that this save writes.
fn item_again(ed: &mut Editor<'_, '_>, t1: &Tier2, t: &Tier2Edit, page_at: usize) -> Result<Option<SaidItem>, WriteError> {
    let Some(master) = t.of_master.as_ref().filter(|_| !ed.flat && !t.model.sheet.cells.has_end("BeginX") && is_judged(t1, t)) else {
        return Ok(None);
    };
    let Some(page) = ed.doc.pages.get(page_at).map(|page| page.id) else { return Ok(None) };
    ed.work.charge_steps(master.sheet.sections.len())?;
    let mut outlines = std::mem::take(&mut ed.work.master_outlines);
    let said = Counterpart::found(master, page, &ed.work.left_sections, &mut outlines).said_again(&t.model, t1);
    let steps = std::mem::take(&mut outlines.steps);
    ed.work.master_outlines = outlines;
    ed.work.charge_steps(steps)?;
    Ok(said)
}

/// Whether the fingerprint that the item is judged by is known once the save has written the shape, or the element has no outline to have one of.
fn is_judged(t1: &Tier2, t: &Tier2Edit) -> bool {
    match Editor::outline_now(t) {
        // (A read looks for the outline where the data of the shape rests on it: with none found then, there is none.)
        OutlineNow::File => t.natives.as_ref().is_some_and(|natives| natives.outline.is_some() || crate::ext::tier3::needs(t1).outline),
        OutlineNow::Path(_) | OutlineNow::Whole(_) => true,
        OutlineNow::Unknown => false,
    }
}

/// Puts the item into what the style carries, in place of the outlines it says. No list of units names a length of an outline beside it: the master's have the master's, and those carried whole say
/// their own.
fn put_item(ed: &mut Editor<'_, '_>, t1: &mut Tier2, t: &Tier2Edit, item: SaidItem) -> Result<(), WriteError> {
    ed.work.charge_steps(t1.sections.len().saturating_add(t1.gone.len()).saturating_add(t1.units.cells.len()))?;
    let mut gone = std::mem::take(&mut t1.gone);
    item.put(t1, &t.model, &mut gone);
    t1.gone = gone;
    t1.units.cells.retain(|(place, _)| !matches!(place, Place::Row { section, .. } if is_outline(section)));
    Ok(())
}

/// How many sections a read makes of the path of the shape's element where they do not stand one for each of the shape's (an outline of more subpaths than sections); 0 where they do, and where the
/// edit says itself which of them the shape has not. An outline that the shape leaves to its master is drawn by the master's rows.
fn sections_of_the_path(ed: &mut Editor<'_, '_>, t: &Tier2Edit) -> Result<usize, WriteError> {
    if t.delta.removed_sections.iter().any(|key| is_outline(key.name.as_str())) {
        return Ok(0);
    }
    let mut drawn = Sheet::clone(&t.model.sheet);
    let held: HashSet<Option<u32>> = drawn.sections.iter().filter(|s| is_outline(s.name.as_str())).map(|s| s.ix).collect();
    let theirs = t.of_master.iter().flat_map(|master| master.sheet.sections.iter());
    drawn.sections.extend(theirs.filter(|s| is_outline(s.name.as_str()) && !held.contains(&s.ix)).cloned());
    let rows = drawn.sections.iter().filter(|s| is_outline(s.name.as_str())).map(|s| s.rows.len()).fold(drawn.cells.len(), usize::saturating_add);
    ed.work.charge_steps(rows)?;
    Ok(outline_in_file(&drawn, None).map_or(0, |path| if path.reader_form || path.aligned { 0 } else { path.subpaths }))
}

/// Whether the sections of this name are those of an outline.
fn is_outline(name: &str) -> bool {
    name == "Geometry"
}

/// **The text a save edits rides with its rows** ([`Tier2::put_text_with_rows`]) once the style carries either of them: the reader numbers the rows of a text by the spans the save writes, and
/// the rows carried have the model's numbers. A text the edit leaves as it was stays as its style holds it, and one that shows nothing has no character for a row to format.
/// **One too long for the data leaves its rows to the markup**, which says each run's look, and the save says so; but one that holds what neither says
/// ([`Tier2Delta::rides`](crate::write::elements::own::Tier2Delta::rides)) is refused. A text that is hidden rides whatever its style carried: the markup has none of it, and one too long for the data is
/// refused, as that of a new shape is.
fn text_with_rows(ed: &mut Editor<'_, '_>, t1: &mut Tier2, t: &Tier2Edit, page_at: usize) -> Result<(), WriteError> {
    let m = &*t.model;
    let Some(text) = m.text.as_deref().filter(|text| (t.retext || t.delta.text || t.delta.hidden_text) && !shows_nothing(text)) else {
        return Ok(());
    };
    ed.work.charge_steps(text.parts.len().saturating_add(m.sheet.sections.len()).saturating_add(t1.sections.len()).saturating_add(t1.gone.len()))?;
    if t1.text.is_none() && !t1.carries_text_rows() && !t.delta.hidden_text && !t.delta.rides {
        return Ok(());
    }
    // (A text the style carried is carried again: its markup may say none of its look.)
    let riding = if t1.text.is_some() || t.delta.hidden_text { Riding::Beside } else { Riding::of(text) };
    if riding == Riding::Beside {
        ed.work.charge_copy(Tier2::text_bytes(text), ed.limits)?;
        t1.put_text_with_rows(text, &m.sheet);
    } else if t.delta.rides {
        return Err(WriteError::Unsupported(crate::write::paragraphs::runs::WORDS_NO_ROOM_TO_RIDE));
    } else {
        let mut gone = std::mem::take(&mut t1.gone);
        t1.leave_text_rows(Some(riding), &mut gone);
        t1.gone = gone;
        if riding == Riding::TooLong {
            ed.notes.push(crate::SaveNote::LongText { page: page_at, shape: t.id });
        }
    }
    Ok(())
}

/// What the copy of the shape holds for the markup alone ([`crate::write::StyleLook`]).
fn look_of(ed: &Editor<'_, '_>, t: &Tier2Edit, page_at: usize) -> Option<(crate::write::StyleLooks, (u32, u32))> {
    let at = (ed.doc.pages.get(page_at)?.id, t.id);
    ed.work.style_looks.contains_key(&at).then(|| (Arc::clone(&ed.work.style_looks), at))
}

/// The rows of a text that the copy holds for the markup alone are none of the shape's: the data says the rows the shape holds.
fn rows_of_the_look(ed: &mut Editor<'_, '_>, t1: &mut Tier2, t: &Tier2Edit, page_at: usize) -> Result<(), WriteError> {
    let Some((looks, at)) = look_of(ed, t, page_at) else { return Ok(()) };
    if let Some(look) = looks.get(&at) {
        ed.work.charge_steps(t1.sections.len().saturating_add(t1.gone.len()).saturating_add(t.model.sheet.sections.len()))?;
        let mut gone = std::mem::take(&mut t1.gone);
        crate::ext::native::style_look::leave_rows(t1, &mut gone, &t.model, Some(look));
        t1.gone = gone;
    }
    Ok(())
}

/// The cells that the copy holds for the markup alone are none of the shape's either ([`rows_of_the_look`]).
fn cells_of_the_look(ed: &mut Editor<'_, '_>, t1: &mut Tier2, t: &Tier2Edit, (page_at, shadow): (usize, Option<&Sheet>)) -> Result<(), WriteError> {
    let Some((looks, at)) = look_of(ed, t, page_at) else { return Ok(()) };
    if let Some(look) = looks.get(&at) {
        ed.work.charge_steps(look.cells.len().saturating_add(look.themed.len().saturating_add(1).saturating_mul(t1.gone.len())))?;
        let sheet = &t.model.sheet;
        let written = |name: &str| crate::write::styling::stylemap::static_cell(name).is_some() && sheet.cells.contains_key(name);
        let shown = ed.work.shown.gradients.get(&at);
        let gradient = crate::write::styling::gradient::followed(sheet, shown, crate::write::styling::fx::Stands::UPRIGHT).is_some();
        crate::ext::native::style_look::leave_cells(t1, look, sheet, crate::ext::native::style_look::Markup { shadow, gradient }, written);
    }
    Ok(())
}

/// The shadow's cells against the shadow the style says now, in place of what the edit and the style carried of them.
pub(super) fn shadow_cells(ed: &mut Editor<'_, '_>, t1: &mut Tier2, t: &Tier2Edit, shadow: Option<&Sheet>) -> Result<(), WriteError> {
    if let Some(markup) = shadow {
        ed.work.charge_steps(t1.cells.len().saturating_add(t1.gone.len()))?;
        shadow_ops::restate(t1, &t.model.sheet, markup, &t.delta.shadow_left_out);
    }
    Ok(())
}

/// The glue the data carries follows the model and the edit.
pub(super) fn glue(ed: &mut Editor<'_, '_>, t1: &mut Tier2, t: &Tier2Edit) -> Result<(), WriteError> {
    // The ends that lost their glue lose it in the data that carries it, too (a segment the file holds as a polyline).
    t1.connects.retain(|glue| !t.unglued[usize::from(!glue.begin)]);
    // The glue the data carries follows the model: an end that moved is said where it is drawn now (the reader keeps it only while the markup puts the end there), and the glue of an end
    // the model glues to another shape, or no more, goes.
    if let Some(now) = &t.glue_now {
        ed.work.charge_steps(t1.connects.len().saturating_mul(now.len()))?;
        t1.connects.retain_mut(|held| {
            let Some(n) = now.iter().find(|n| n.begin == held.begin && n.to_sheet == held.to_sheet && n.to_part == held.to_part) else {
                return false;
            };
            held.at = n.at;
            true
        });
    }
    // The ends glued anew to a connector the markup cannot say are carried, in place of what the data carried of the end.
    for glue in &t.onto {
        t1.connects.retain(|held| held.begin != glue.begin);
        t1.connects.push(glue.clone());
    }
    Ok(())
}

/// What the data says of an extrusion and its `ID`, restamped for the items and outputs of this save.
pub(super) fn extrude_and_restamp(
    ed: &mut Editor<'_, '_>,
    t1: &mut Tier2,
    t: &Tier2Edit,
    was: &HeldDia,
    markup: Markup<'_>,
) -> Result<Vec<&'static str>, WriteError> {
    // What the data says of an extrusion is whole once it says anything of one, and its record is as this save leaves the extrusion.
    ed.work.charge_steps(crate::extrusion::CELLS.len().saturating_add(t.stale.len()))?;
    let restated = crate::write::splice::shapes::extrude::restate(t1, t);
    ed.work.charge_steps(t1.gone.len())?;
    t1.gone.sort_by_cached_key(Gone::token);
    t1.gone.dedup();
    give_id(t1, t.id);
    // A shape something names carries its `ID` whatever else it holds.
    if t.stamp || !t1.holds_nothing_but_id() {
        ed.work.charge_steps(t1.sections.len().saturating_add(t.model.sheet.sections.len()))?;
        t1.carry_words_rule(&t.model.sheet);
    }
    if t.stamp {
        t1.id = Some(t.id);
    }
    // The fingerprints of tier 3 follow the items and the outputs: the file's own where the save leaves an output as it is (a missing one is stamped), made again
    // where the save writes the output from the model, taken out where what it writes is not known.
    let outline = Editor::outline_now(t);
    let natives = names::natives_under(t.natives.clone(), t.delta.draw_name.as_deref());
    crate::ext::tier3::restamp(t1, &was.tier2, natives.as_ref(), outline);
    crate::ext::said_cap::keep(t1, &was.tier2, &t.model);
    crate::ext::said_cap::follow(t1, markup.line);
    if let crate::write::elements::own::OutlineWrite::Route(path) = t.outline {
        crate::ext::tier3::stamp_route(t1, path);
    }
    // A data item made by this save has no fingerprint of an outline the read did not make: it is not judged until the next save stamps it.
    if was.tier2.vsdx.is_none() {
        t1.fps.remove(&crate::ext::fingerprint::Key::Vsdx.attr());
    }
    judge_words_of_empty_markup(t1, t);
    // The characters of the markup are the text's without the line break that DiaCraft's data says.
    if let Some(shown) = last_break::shown(t.model.text.as_deref()).filter(|_| t1.text_end) {
        t1.fps.insert(Key::Text.attr(), text_fp(&shown).text());
    }
    if let Some(shadow) = markup.shadow {
        ed.work.charge_steps(t1.gone.len())?;
        shadow_ops::stamp(t1, shadow);
    }
    Ok(restated)
}

/// A text that the markup held none of, or holds none of after this save (a hidden one), is judged by what the markup holds then: none, or the words
/// written from empty, whose formatting the file's fingerprint did not count. A group's words are its face's.
fn judge_words_of_empty_markup(t1: &mut Tier2, t: &Tier2Edit) {
    let empty = t.delta.hidden_text || t.natives.as_ref().is_some_and(|natives| natives.text == Some(text_fp("")));
    let Some(text) = t1.text.as_ref().filter(|_| empty && !is_group(&t.model)) else { return };
    let written = if t.retext && !t.delta.hidden_text { plain_of(text) } else { String::new() };
    t1.fps.insert(Key::Text.attr(), text_fp(&written).text());
    if t.retext {
        t1.fps.remove(&Key::Format.attr());
    }
}

/// **A cell whose markup the edit of another cell writes is judged by what is written**, one that the data carries and one that it says is gone: the fingerprint of the file's markup, which an item that did not
/// change keeps, is of a fill or a line end that the file has no more, and the next read would take the item for stale by it.
fn restate(ed: &mut Editor<'_, '_>, t1: &mut Tier2, restated: &[(&'static str, Said)]) -> Result<(), WriteError> {
    if restated.is_empty() {
        return Ok(());
    }
    ed.work.charge_steps(restated.len().saturating_add(t1.gone.len()))?;
    let gone: HashSet<&str> = t1.gone.iter().filter_map(|gone| if let Gone::Cell(name) = gone { Some(name.as_str()) } else { None }).collect();
    for (cell, said) in restated.iter().filter(|(cell, _)| t1.cells.contains_key(*cell) || gone.contains(cell)) {
        let key = Key::Cell((*cell).to_owned()).attr();
        let number = match said {
            Said::Number(number) => diacraft_doc::Value::from_number(*number).map(diacraft_doc::Cell::constant),
            Said::Nothing => None,
            Said::Unjudged => {
                t1.fps.remove(&key);
                continue;
            }
        };
        t1.fps.insert(key, crate::ext::fingerprint::cell_fp(cell, number.as_ref()).text());
    }
    Ok(())
}

/// Those of `sizes` whose line end has another program's marker. The style at `held` can name a marker of DiaCraft's own under a style that names another program's: the save writes its width again for the
/// weight, so that it says the size that it did, and the fingerprint of the size stays.
fn sizes_of_other_markers(
    ed: &mut Editor<'_, '_>,
    held: Option<usize>,
    sizes: &[(&'static str, Said)],
) -> Result<Vec<(&'static str, Said)>, WriteError> {
    let mut others = Vec::new();
    for (size, said) in sizes {
        let is_own = match (held, line_ends::marker_of(size)) {
            (Some(i), Some(marker)) => names_own_marker(ed, i, marker)?,
            _ => false,
        };
        if !is_own {
            others.push((*size, *said));
        }
    }
    Ok(others)
}

/// Whether the automatic style at `i` itself names a marker of DiaCraft's own by its attribute `marker`.
fn names_own_marker(ed: &mut Editor<'_, '_>, i: usize, marker: &str) -> Result<bool, WriteError> {
    let def = ed.def_of(i)?;
    let Some(props) = def.props.first().copied().flatten() else { return Ok(false) };
    let tag = TagEdit::untracked(ed.bytes, props.open, props.scope, ed.work)?;
    let at = tag.find(&mut ed.scopes, Ns::Draw, marker, ed.work);
    Ok(at.is_some_and(|at| markers::key_of(&tag.text(at)).is_some()))
}

/// The fingerprints that follow the text rows, the inherited cells and the extrusion of this save.
pub(super) fn fingerprints(
    ed: &mut Editor<'_, '_>,
    t1: &mut Tier2,
    t: &Tier2Edit,
    restated: &[&'static str],
    (page_at, held, shadow): (usize, Option<usize>, Option<&Sheet>),
) -> Result<(), WriteError> {
    let d = &t.delta;
    // **The words the save writes are not those the file's fingerprint of their formatting counted**. Kept, it judged the rows of the text stale at the next read: a formula of
    // a run was lost without a word, or the save was refused as not read back. So it is taken out, and made again from what a read of the file this save makes gives, so that a
    // change another program makes later is still seen: the first pass leaves it out (the rows are then taken as they are) and asks for a second, which writes what that read says
    // (`write_counted`), as the model writer does for a new shape's text. **So are rows the file held no fingerprint for, and rows that ride for the first time**: without one, a
    // look another program gives the words afterwards is read under the rows. One second pass serves every shape of the save that asks, and a save that writes no words asks for none.
    // **A shape that gets another style above its own** has the same letters, and a reader leaves other cells out of their rows: what it makes of them is read, too.
    let anew = t.retext || d.new_parent;
    if anew && t1.carries_text_rows() {
        let format = Key::Format.attr();
        t1.fps.remove(&format);
        match ed.work.formats.get(&(page_at, t.id)) {
            Some(made) => {
                t1.fps.insert(format, made.text());
            }
            None => ed.work.words_unstamped = true,
        }
    }
    if let Some(found) = t.natives.as_ref().filter(|_| !t.retext) {
        // The save leaves the characters and their styles as the file has them, whatever it carries of the text now: what the read found of them is what the next read finds.
        let rides = (t1.text.is_some(), !d.new_parent && (t1.text.is_some() || t1.carries_text_rows()));
        for (key, fp, held) in [(Key::Text, found.text, rides.0), (Key::Format, found.format, rides.1)] {
            if let Some(fp) = fp.filter(|_| held) {
                t1.fps.insert(key.attr(), fp.text());
            }
        }
    }
    // The rows of a shape with no words stand beside an empty paragraph: a look that another program gives the first word there is then seen, where the read was asked nothing of the text.
    if !t.retext && t.model.text.is_none() && t1.carries_text_rows() {
        t1.fps.entry(Key::Format.attr()).or_insert_with(|| plain_format_fp(0).text());
    }
    // A switch that is gone with no fingerprint is the word of a gradient, and the read would leave it out beside a plain fill (`tier3::stale_gradient`).
    let switch = crate::write::styling::gradient::SWITCH;
    if d.plain_fill && t1.gone.iter().any(|gone| matches!(gone, Gone::Cell(cell) if cell == switch)) {
        let off = crate::ext::fingerprint::cell_fp(switch, Some(&diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("0"))));
        t1.fps.insert(Key::Cell(switch.to_owned()).attr(), off.text());
    }
    restate(ed, t1, &d.restated)?;
    let sizes = sizes_of_other_markers(ed, held, &d.sizes_at_the_weight)?;
    restate(ed, t1, &sizes)?;
    // A style cell with a formula, its own or an inherited one, is judged by the value the save writes, so that a value another program changes afterwards stands. One that the markup says otherwise, as the size of a line end that draws no
    // arrow, is judged as it was just noted.
    ed.work.charge_steps(d.formulas_written.len().saturating_mul(d.restated.len().saturating_add(1)))?;
    for name in d.formulas_written.iter().filter(|name| d.restated.iter().all(|(noted, _)| *noted != name.as_str())) {
        if let Some(shown) = t1.cells.get(name).and_then(|c| c.value.clone()) {
            let written = crate::ext::fingerprint::cell_fp(name.as_str(), Some(&diacraft_doc::Cell::constant(shown)));
            t1.fps.insert(Key::Cell(name.as_str().to_owned()).attr(), written.text());
        }
    }
    // The attribute of a cell that is carried now for the first time is the file's own, whatever the styles above it say.
    ed.work.charge_steps(d.left_as_said.len())?;
    for name in &d.left_as_said {
        let Some(cell) = t1.cells.get(*name) else { continue };
        let said = t.natives.as_ref().and_then(|natives| natives.cells.get(*name)).map(|said| said.stamp(None));
        let said = said.unwrap_or_else(|| {
            if crate::write::styling::held::has_another_marker(&t.model, name) {
                return crate::ext::fingerprint::other_marker_fp(name);
            }
            crate::ext::fingerprint::cell_fp(name, cell.value.clone().map(diacraft_doc::Cell::constant).as_ref())
        });
        t1.fps.entry(Key::Cell((*name).to_owned()).attr()).or_insert_with(|| said.text());
    }
    crate::write::splice::shapes::extrude::stamp_restated(t1, restated, t.natives.as_ref());
    // The fingerprints of an extrusion this save writes, each for a cell the data carries.
    ed.work.charge_steps(t.extruded.len())?;
    for (cell, fp) in &t.extruded {
        let key = Key::Cell((*cell).to_owned()).attr();
        match fp.filter(|_| t1.cells.contains_key(*cell)) {
            Some(fp) => {
                t1.fps.insert(key, fp.text());
            }
            None => {
                t1.fps.remove(&key);
            }
        }
    }
    cells_of_the_look(ed, t1, t, (page_at, shadow))
}

/// The extension encoded, or `None` when it is what the style carried.
pub(super) fn encoded(
    ed: &mut Editor<'_, '_>,
    mut t1: Tier2,
    t: &Tier2Edit,
    (was, frame): (&HeldDia, &FrameItem),
) -> Result<Option<MergedDia>, WriteError> {
    let mut said = None;
    if let Some(now) = &frame.now {
        now.put(said.insert(t1.clone()), &t.model.sheet, t.outer_turn, frame.was.as_ref());
    }
    let mut attrs = match crate::ext::payload::encode(said.as_ref().unwrap_or(&t1)) {
        Ok(Some(attrs)) => attrs,
        Ok(None) => return Err(WriteError::Unsupported(crate::write::splice::WORDS_XML_CHAR)),
        Err(words) => return Err(WriteError::Unsupported(words)),
    };
    ed.work.charge_steps(was.pairs.len().saturating_add(attrs.len()))?;
    let mut before = was.pairs.clone();
    before.sort();
    attrs.sort();
    // (Sorted to be compared; written in the order the extension makes them.)
    if before == attrs {
        return Ok(None);
    }
    let Some(written) = crate::ext::payload::encode(said.as_ref().unwrap_or(&t1)).ok().flatten() else { return Ok(None) };
    let d = &t.delta;
    // What the check of the file made compares is what a read gives, where that is not what is written (a member of a turned or flipped group, `Tier2Delta::read_as`).
    if !d.read_as.is_empty() {
        add_edit(&mut t1, &crate::write::elements::own::Tier2Delta { cells: d.read_as.clone(), ..Default::default() });
        t1.measured = d.read_as.keys().filter(|name| crate::ext::member_positions::AXES.contains(&name.as_str())).cloned().collect();
    }
    Ok(Some((written, t1)))
}
