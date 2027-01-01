//! The phases of putting a model paragraph into the text beside the file's paragraphs.
//!
//! An inserted paragraph is a `text:p` put after the paragraph of the file before it (before the one after it when none is), and **a list item when
//! it follows or precedes one whose row is its own**: `text:list-item` holds it, and the style is the neighbour's. Where no neighbour has its row it
//! is put outside any list (after the list the paragraph before it is in, or before the one after it is in: the reader skips a `text:p` that is a
//! child of a `text:list`). One with a list's row there is the item of a `text:list` this makes, the paragraphs of a row at one place being the items
//! of one list. **The paragraphs put in at one place are written in the model's order**: one that would fall before a paragraph already written
//! outside a list is written after it, outside the list too. **Where there is no such place** (between two items of one list, or beside a paragraph
//! of an item that holds more) [`spot`] gives none, and the list is cut ([`super::lists::regions`]). A paragraph taken out takes its list item with it
//! when it is the item's only child.

use std::collections::HashMap;
use std::rc::Rc;

use super::super::runs::{Props, View};
use super::super::zero::{self, Zero};
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::Fam;
use crate::write::{WriteError, splice};

use super::lists::new_list::NewList;
use super::lists::rows::paragraph_part;
use super::lists::shape_lists::TextOf;
use super::unstated::Groups;
use super::{NearCache, ParaAt, PendingList, TextEdit, para_at};

/// Where a paragraph goes among those of the file as they stand.
pub(super) struct Spot {
    /// The paragraph of the file whose row it has, which it goes beside.
    neighbour: Option<usize>,
    /// The paragraph it is put beside.
    at: ParaAt,
    pub(super) place: usize,
    /// It is in no list of the file.
    pub(super) outside: bool,
}

/// Where the new paragraph goes, and what it is written with: its style, and the list it is an item of when that is a new one.
pub(super) struct Placed {
    pub(super) spot: Spot,
    pub(super) style: Option<String>,
    pub(super) list: Option<Rc<NewList>>,
}

/// The words of a paragraph that is put in, `new` in the model's text, and what they are written with.
struct Words<'a> {
    new: (usize, &'a View),
    near: Near,
    /// The style of the paragraph, and the paragraph of the file whose style it is, when it is one's: its runs are written over what that states.
    style: (&'a Option<String>, Option<&'a View>),
    /// What lands in the paragraph of the zero-width elements of others.
    zeros: Vec<Zero>,
    scope: u32,
}

/// A line that is put in a list that is cut, or beside it.
pub(super) struct LineIn<'a> {
    pub(super) new: usize,
    pub(super) line: &'a View,
    /// Its row as the style of its paragraph says it.
    pub(super) row: Option<Props>,
    /// The paragraph of the file whose style it takes.
    pub(super) named: Option<usize>,
    pub(super) near: Near,
    pub(super) zeros: Vec<Zero>,
}

/// The paragraphs of the file on the two sides of a paragraph that is put in: the one before it and the one after it.
pub(super) type Near = (Option<usize>, Option<usize>);

/// Where the paragraph `new` goes that is put between the paragraphs `near` of the file, `last` being where the one before it was put there and whether that is outside any list. `None` when it has
/// no place that leaves the lists of the file as they are: between two items of one list with the row of neither, beside a paragraph of an item that holds more, or before the one put in last.
pub(super) fn spot(
    paras: &[ParaAt],
    edit: &TextEdit,
    new: &View,
    (prev, next): Near,
    last: Option<(usize, bool)>,
) -> Result<Option<Spot>, WriteError> {
    let sides = [(prev, true), (next, false)].into_iter().filter_map(|(k, after)| k.map(|k| (k, after)));
    let mut neighbour = sides.clone().find(|(k, _)| edit.old.get(*k).is_some_and(|old| old.pp_same(new)));
    if let (Some((k, after)), Some((last, outside))) = (neighbour, last)
        && beside(&para_at(paras, k)?, after) < last
    {
        if !outside {
            return Ok(None);
        }
        neighbour = None;
    }
    let spot = match neighbour {
        Some((k, after)) => {
            let at = para_at(paras, k)?;
            if at.unit().is_none() {
                return Ok(None);
            }
            Spot { neighbour: Some(k), at, place: beside(&at, after), outside: at.item.is_none() }
        }
        None => {
            // Between two items of one list there is no place outside it.
            if let (Some(p), Some(n)) = (prev, next)
                && let (before, after) = (para_at(paras, p)?.list, para_at(paras, n)?.list)
                && before.is_some()
                && before == after
            {
                return Ok(None);
            }
            let (k, after) = sides.clone().next().ok_or(WriteError::Mismatch("a paragraph is inserted where no paragraph of the file is"))?;
            let at = para_at(paras, k)?;
            let (lead, end) = at.top();
            // One that follows a paragraph put in outside any list goes no earlier than that one.
            let floor = last.filter(|(_, outside)| *outside).map_or(0, |(last, _)| last);
            Spot { neighbour: None, at, place: if after { end } else { at.before(lead) }.max(floor), outside: true }
        }
    };
    Ok(Some(spot).filter(|spot| last.is_none_or(|(last, _)| spot.place >= last)))
}

/// Where a paragraph goes that is put after the unit of `at`, or before it.
fn beside(at: &ParaAt, after: bool) -> usize {
    let (lead, end) = at.unit().unwrap_or((at.lead, at.end));
    match at.item {
        _ if after => end,
        None => at.before(lead),
        Some(_) => lead,
    }
}

/// The place, the style and the list the paragraph `new` has, put between the paragraphs `near` of the file.
pub(super) fn placed_paragraph(
    ed: &mut Editor<'_, '_>,
    text: TextOf<'_>,
    new: &View,
    near: Near,
    cache: &mut NearCache,
) -> Result<Placed, WriteError> {
    let spot = spot(text.paras, text.edit, new, near, cache.last)?.ok_or(WriteError::Mismatch("a paragraph put in a list that was to be cut"))?;
    if let Some(k) = spot.neighbour {
        // The neighbour's own style and its own place in a list, whatever its row is: they are what its row says.
        let style = neighbour_style(ed, k, &spot.at, cache)?;
        return Ok(Placed { spot, style, list: None });
    }
    let Some(row) = new.pp.as_deref().filter(|row| row.bullet) else {
        return Ok(Placed { spot, style: ed.paragraph_style(&new.pp)?, list: None });
    };
    let list = ed.list_for(text, row, &mut cache.lists)?;
    Ok(Placed { spot, style: ed.style_for(Fam::Paragraph, &paragraph_part(row, list.place))?, list: Some(list) })
}

/// Notes where the paragraph numbered `new_ix` in the model's text goes: the next one put in at this place goes no earlier than here.
pub(super) fn place_inserted(cache: &mut NearCache, new_ix: usize, placed: &Placed) -> Result<(), WriteError> {
    cache.last = Some((placed.spot.place, placed.spot.outside));
    note_inserted(cache, new_ix, &placed.style)
}

/// Notes the style of the paragraph numbered `new_ix` in the model's text, for the check of the bytes made.
fn note_inserted(cache: &mut NearCache, new_ix: usize, style: &Option<String>) -> Result<(), WriteError> {
    cache
        .inserted
        .try_reserve(1)
        .map_err(|_| WriteError::Limit { what: "memory for the paragraphs of a shape", max: cache.inserted.len() as u64 })?;
    cache.inserted.push((new_ix, style.clone()));
    Ok(())
}

/// The style that the file's paragraph `k`, which is at `at`, names, for a paragraph put beside it: it is named once more.
fn neighbour_style(ed: &mut Editor<'_, '_>, k: usize, at: &ParaAt, cache: &mut NearCache) -> Result<Option<String>, WriteError> {
    let name = neighbour_name(ed, k, at, cache)?;
    if let (Some(name), Some(book)) = (&name, ed.book.as_mut())
        && let Some(i) = book.find_def(name, Fam::Paragraph)
    {
        book.add_reference(i);
    }
    Ok(name)
}

/// The style that the file's paragraph `k`, which is at `at`, names, read once.
fn neighbour_name(ed: &mut Editor<'_, '_>, k: usize, at: &ParaAt, cache: &mut NearCache) -> Result<Option<String>, WriteError> {
    if let Some(found) = cache.names.get(&k) {
        return Ok(found.clone());
    }
    let found = ed.style_name_of(at)?;
    cache.names.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the paragraphs of a shape", max: k as u64 })?;
    cache.names.insert(k, found.clone());
    Ok(found)
}

/// The neighbours' spans name the styles of the runs they hold: a run of the same row in the new paragraph is given the same, **where it is written over the same**: in a paragraph of the
/// neighbour's own style (`style`, which states `under`), or where neither style states anything of a run.
fn neighbour_styles(
    ed: &mut Editor<'_, '_>,
    paras: &[ParaAt],
    edit: &TextEdit,
    (prev, next): Near,
    (style, under): (&Option<String>, Groups),
    cache: &mut NearCache,
) -> Result<Vec<Rc<HashMap<String, String>>>, WriteError> {
    let mut maps: Vec<Rc<HashMap<String, String>>> = Vec::new();
    for k in [prev, next].into_iter().flatten() {
        if let (Ok(near), Some(old)) = (para_at(paras, k), edit.old.get(k)) {
            let name = neighbour_name(ed, k, &near, cache)?;
            if name == *style || (under.is_empty() && ed.under_paragraph(name.as_deref())?.is_empty()) {
                maps.push(ed.reuse_of(k, &near, old, cache)?);
            }
        }
    }
    Ok(maps)
}

/// The words of a paragraph that is put in, as markup under the prefix `t`, and before them the soft page breaks that stood between paragraphs and land on its start: they are written before the
/// paragraph, at the start of its list item when it has one (R10 item 5).
fn words_of(ed: &mut Editor<'_, '_>, text: TextOf<'_>, words: Words<'_>, t: &str, cache: &mut NearCache) -> Result<(String, String), WriteError> {
    let Words { new: (new_ix, new), near, style: (style, of_the_file), mut zeros, scope } = words;
    // A style the save made for the paragraph states nothing of its runs; one of the file's may.
    let under = if of_the_file.is_some() { ed.under_paragraph(style.as_deref())? } else { Groups::NONE };
    let maps = neighbour_styles(ed, text.paras, text.edit, near, (style, under), cache)?;
    let refs: Vec<&HashMap<String, String>> = maps.iter().map(|m| &**m).collect();
    let whole = ed.whole_runs(new, (text.edit.at.as_ref(), under, of_the_file, &zeros), &refs, None)?;
    let runs = whole.as_deref().unwrap_or(&new.runs);
    let lead = ed.take_between(&mut zeros, scope)?;
    let body = if zeros.is_empty() {
        if cache.checking {
            cache.expect.try_reserve(1).map_err(|_| WriteError::Limit { what: zero::MEMORY_WORDS, max: 0 })?;
            cache.expect.push(zero::Expect::Exact { index: new_ix, items: Vec::new() });
        }
        ed.content_of((&new.chars, runs), t, "", &refs, (&HashMap::new(), None))?
    } else {
        let (body, items) = ed.content_with_zeros((&new.chars, runs), &mut zeros, (t, ""), (&refs, None), scope)?;
        cache.expect.try_reserve(1).map_err(|_| WriteError::Limit { what: zero::MEMORY_WORDS, max: 0 })?;
        cache.expect.push(zero::Expect::Exact { index: new_ix, items });
        body
    };
    ed.release_runs(whole);
    ed.work.charge_copy(new.chars.len(), ed.limits)?;
    ed.work.charge_attribute(ed.limits)?;
    Ok((lead, body))
}

/// A `text:p` of the style `style` that holds `body`, under the prefix `t`, with the declarations `declare`.
fn paragraph(t: &str, declare: &str, style: Option<&str>, body: &str) -> String {
    let attr = style.map(|name| format!(" {t}:style-name=\"{}\"", splice::escape_value(name, b'"'))).unwrap_or_default();
    if body.is_empty() { format!("<{t}:p{declare}{attr}/>") } else { format!("<{t}:p{declare}{attr}>{body}</{t}:p>") }
}

/// Writes the paragraph where it goes: beside the neighbour whose row it has, as an item of a list when that is one, or outside any list, where one with a list's row waits for the others of the list
/// that the save makes there (`pending`).
pub(super) fn write_inserted(
    ed: &mut Editor<'_, '_>,
    text: TextOf<'_>,
    (placed, (new_ix, new, zeros), near): (Placed, (usize, &View, Vec<Zero>), Near),
    cache: &mut NearCache,
    pending: &mut Option<PendingList>,
) -> Result<(), WriteError> {
    let Placed { spot, style, list } = placed;
    let place_scope = if spot.outside { spot.at.shape_scope } else { spot.at.around_scope };
    let pfx = Pfx::of(&mut ed.scopes, place_scope, ed.work);
    let (t, declare) = (&pfx.text, pfx.declare.as_str());
    let words = Words { new: (new_ix, new), near, style: (&style, spot.neighbour.and_then(|k| text.edit.old.get(k))), zeros, scope: spot.at.scope };
    let (lead, body) = words_of(ed, text, words, t, cache)?;
    if let Some(list) = list {
        // An item of a list this save makes: the start tag of the list carries the declarations, and the item and its paragraph none.
        let item = format!("<{t}:list-item>{lead}{}</{t}:list-item>", paragraph(t, "", style.as_deref(), &body));
        let key = new.pp.as_deref().map_or("", |row| row.key.as_str());
        ed.count_markup(item.len())?;
        match pending {
            Some(waiting) if waiting.place == spot.place && waiting.key == key => {
                waiting
                    .items
                    .try_reserve(1)
                    .map_err(|_| WriteError::Limit { what: "memory for the paragraphs of a shape", max: waiting.items.len() as u64 })?;
                waiting.items.push(item);
            }
            _ => {
                ed.flush_list(pending)?;
                let key = key.to_owned();
                *pending = Some(PendingList { place: spot.place, key, list, text: t.clone(), declare: declare.to_owned(), items: vec![item] });
            }
        }
        return Ok(());
    }
    let element = if spot.outside {
        format!("{lead}{}", paragraph(t, declare, style.as_deref(), &body))
    } else {
        format!("<{t}:list-item{declare}>{lead}{}</{t}:list-item>", paragraph(t, "", style.as_deref(), &body))
    };
    ed.count_markup(element.len())?;
    ed.flush_list(pending)?;
    ed.splicer.insert(spot.place, element);
    Ok(())
}

/// The markup of a line that is put in a list that is cut, or beside it, under the prefixes `pfx`.
pub(super) fn line_put_in(
    ed: &mut Editor<'_, '_>,
    text: TextOf<'_>,
    line: LineIn<'_>,
    pfx: &Pfx,
    cache: &mut NearCache,
) -> Result<String, WriteError> {
    let LineIn { new, line, row, named, near, zeros } = line;
    let style = match (named, &row) {
        (Some(k), _) => neighbour_style(ed, k, &para_at(text.paras, k)?, cache)?,
        (None, Some(row)) => ed.style_for(Fam::Paragraph, row)?,
        (None, None) => None,
    };
    note_inserted(cache, new, &style)?;
    let scope = near.0.or(near.1).map(|k| para_at(text.paras, k)).transpose()?.map_or(0, |at| at.scope);
    let words = Words { new: (new, line), near, style: (&style, named.and_then(|k| text.edit.old.get(k))), zeros, scope };
    let (lead, body) = words_of(ed, text, words, &pfx.text, cache)?;
    let line = format!("{lead}{}", paragraph(&pfx.text, &pfx.declare, style.as_deref(), &body));
    ed.count_markup(line.len())?;
    Ok(line)
}
