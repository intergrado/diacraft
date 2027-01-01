//! What a save does for the layers that were renamed or removed: the rows of each page matched with those it had, the edits of
//! the layer sets, the markup the pages read after them, and the `draw:layer` of the shapes of the file. A flat drawing is given none of it.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Page, Section, SectionKey, Shape, Sheet};

use super::super::read_layers;
use crate::index::{PageShapes, ShapeIndex};
use crate::read::document::layers::PRODUCER_LAYERS;
use crate::write::elements::layers::{
    DEFAULT_LAYER, LayerEdits, LayerMove, LayerWrites, NamedRow, NewLayer, PageRows, SetEdit, first_member, has_own_set, kept_layer_names, named,
    named_rows, row_names,
};
use crate::write::elements::own::one_cell_same;
use crate::write::{WriteError, WriteWork};

/// What a move of a layer's name holds besides its bytes.
const MOVE_BYTES: u64 = 128;

/// The rows of one page on the two sides, borrowed.
struct Sides<'a> {
    /// The page's place in the file when its own layer set is the one it reads.
    owner: Option<usize>,
    /// The rows it had where it read the drawing's held set: the model writer has no baseline.
    held: &'a [NamedRow<'a>],
    /// The section it had, read from the file.
    read: Option<&'a Section>,
    /// The section it has now.
    now: Option<&'a Section>,
}

impl<'a> Sides<'a> {
    /// The rows it had.
    fn before(&self) -> impl Iterator<Item = NamedRow<'a>> {
        self.held.iter().copied().chain(named(self.read))
    }
}

/// The rows of every page of the model matched with those it had, and what the save does to each layer set. The model writer's splice leaves the document's set to the writer
/// that made it (`model/layer_set.rs`).
pub(super) fn plan(
    (doc, base): (&Document, &Document),
    (held, fresh): (&ShapeIndex, &ShapeIndex),
    matched: &[Option<usize>],
    work: &mut WriteWork,
) -> Result<LayerEdits, WriteError> {
    let key = SectionKey::new("Layer", None);
    // The model writer has no baseline: a page that reads the document's set compares with the layers of the drawing's held set.
    let held_names = if work.model_path { held_set_names(doc) } else { Vec::new() };
    let held_rows: Vec<NamedRow<'_>> = (0u32..).zip(&held_names).map(|(ix, name)| (Some(ix), name.as_str())).collect();
    let model_path = work.model_path;
    let sides = |at: usize| {
        let now = doc.pages.get(at).and_then(|page| page.sheet.section(&key)).map(|section| &**section);
        // For the model writer a page with no `Layer` section never had a row: it says nothing of the held set.
        if model_path && now.is_none() {
            return None;
        }
        let h = matched.get(at).copied().flatten();
        // A page that is written with a layer set of its own reads that one, which says what the page's layers are now.
        if h.is_none() && doc.pages.get(at).is_some_and(|page| has_own_set(page)) {
            return None;
        }
        let owner = h.filter(|h| fresh.page(*h).is_some_and(|p| p.own_layers()));
        let (from_set, read): (&[NamedRow<'_>], _) =
            if model_path && owner.is_none() { (&held_rows, None) } else { (&[], h.and_then(|h| read_layers(base, held, h))) };
        Some(Sides { owner, held: from_set, read, now })
    };
    let mut edits = LayerEdits::default();
    // The pages that read the document's set, and those with a set of their own, each with its place in the file.
    let mut reading: Vec<usize> = Vec::new();
    let mut own: Vec<(usize, usize)> = Vec::new();
    // Whether a row of some page is not where it was: the rows are looked at one by one, with no copy of any, until one is not.
    let mut moved = false;
    for at in 0..doc.pages.len() {
        work.charge_steps(1)?;
        let Some(side) = sides(at) else { continue };
        match side.owner {
            Some(h) => own.push((at, h)),
            None => reading.push(at),
        }
        if !moved {
            moved = differ(side.before(), named(side.now), work)?;
        }
    }
    // No element is renamed or taken out while every row of every page is where it was: such a save holds nothing for the layers.
    if !moved {
        return Ok(edits);
    }
    for at in 0..doc.pages.len() {
        work.charge_steps(1)?;
        let Some(side) = sides(at) else { continue };
        let before: Vec<NamedRow<'_>> = side.before().collect();
        edits.rows.insert(at, PageRows::of(&before, &named_rows(side.now), work)?);
    }
    if !work.model_path {
        let markup = work.new_page_layers.clone();
        edits.set = set_edits(doc, &edits.rows, &reading, markup.as_deref(), work)?;
    }
    for (at, h) in own {
        let markup = work.file_layers.get(h).cloned().flatten();
        let set = set_edits(doc, &edits.rows, &[at], markup.as_deref(), work)?;
        edits.own.insert(h, set);
    }
    Ok(edits)
}

/// Whether the two lists of rows differ, a step for each pair looked at.
fn differ<'a>(
    mut was: impl Iterator<Item = NamedRow<'a>>,
    mut now: impl Iterator<Item = NamedRow<'a>>,
    work: &mut WriteWork,
) -> Result<bool, WriteError> {
    loop {
        work.charge_steps(1)?;
        match (was.next(), now.next()) {
            (None, None) => return Ok(false),
            (a, b) if a != b => return Ok(true),
            _ => {}
        }
    }
}

/// The edits of the set whose rows the markup gives as `markup`, which the pages of the model at `at` read.
fn set_edits(
    doc: &Document,
    rows: &HashMap<usize, PageRows>,
    at: &[usize],
    markup: Option<&Section>,
    work: &mut WriteWork,
) -> Result<Vec<SetEdit>, WriteError> {
    let Some(markup) = markup else { return Ok(Vec::new()) };
    let pages: Vec<&PageRows> = at.iter().filter_map(|at| rows.get(at)).collect();
    // No element is renamed or removed while every row of every page is where it was.
    if !pages.iter().any(|page| page.changed()) {
        return Ok(Vec::new());
    }
    let model: Vec<&Page> = at.iter().filter_map(|at| doc.pages.get(*at)).map(|page| &**page).collect();
    let kept = kept_layer_names(doc, &model, work)?;
    SetEdit::of_set(&row_names(markup), &pages, &kept, work)
}

/// Makes the markup that the pages of the file read (`WriteWork::file_layers` and `new_page_layers`) the markup they read after the edits of the layer sets.
pub(super) fn after_edits(edits: &LayerEdits, work: &mut WriteWork) -> Result<(), WriteError> {
    if !edits.any() {
        return Ok(());
    }
    for h in 0..work.file_layers.len() {
        let set = edits.own.get(&h).unwrap_or(&edits.set);
        let section = work.file_layers.get(h).cloned().flatten();
        let after = SetEdit::rows_after(set, section.as_ref(), work)?;
        if let Some(slot) = work.file_layers.get_mut(h) {
            *slot = after;
        }
    }
    let section = work.new_page_layers.clone();
    work.new_page_layers = SetEdit::rows_after(&edits.set, section.as_ref(), work)?;
    Ok(())
}

/// What the save writes for the layers of the page at `at` of the model, `h` in the file: the edits of its own set, the names its layers lost and the `draw:layer` of its shapes
/// of the file. `b` is the page as the baseline has it, `held` the index of the model's `ID`s and `base_index` that of the baseline's; `added` the layers the save adds to the set
/// the page reads.
pub(super) fn writes(
    edits: &LayerEdits,
    (at, h): (usize, usize),
    (d, b): (&Page, &Page),
    (held, base_index): (&PageShapes, &PageShapes),
    added: &[NewLayer],
    work: &mut WriteWork,
) -> Result<LayerWrites, WriteError> {
    let Some(rows) = edits.rows.get(&at) else { return Ok(LayerWrites::default()) };
    let mut writes = LayerWrites { set: edits.own.get(&h).cloned().unwrap_or_default(), moves: Vec::new(), gone: rows.gone(), rows_changed: false };
    // The shapes of the model writer are all new; and a page whose rows are as they were names its layers as it did.
    if work.model_path || rows.before.iter().map(|(ix, name, _)| (ix, name)).eq(rows.now.iter().map(|(ix, name)| (ix, name))) {
        return Ok(writes);
    }
    writes.rows_changed = true;
    let markup = work.file_layers.get(h).cloned().flatten();
    // The names the set that the page reads declares once the save is done.
    let declared: HashSet<&str> = markup.as_deref().into_iter().flat_map(row_names).chain(added.iter().map(|layer| layer.name.as_str())).collect();
    let was: HashMap<u32, &str> = rows.before.iter().filter_map(|(ix, name, _)| ix.map(|ix| (ix, name.as_str()))).collect();
    let is: HashMap<u32, &str> = rows.now.iter().filter_map(|(ix, name)| ix.map(|ix| (ix, name.as_str()))).collect();
    // The sheet of each shape the baseline has, by the ordinal of its element.
    let mut sheets: HashMap<u32, &Sheet> = HashMap::new();
    let mut walk: Vec<&Shape> = b.shapes.iter().map(|shape| &**shape).collect();
    while let Some(shape) = walk.pop() {
        work.charge_steps(1)?;
        walk.extend(shape.children.iter().map(|child| &**child));
        if let Some(ord) = base_index.ordinal(shape.id) {
            sheets.insert(ord, &shape.sheet);
        }
    }
    let figures: HashMap<u32, u32> = held.faces().iter().map(|(face, group)| (*group, *face)).collect();
    let mut walk: Vec<&Shape> = d.shapes.iter().map(|shape| &**shape).collect();
    while let Some(shape) = walk.pop() {
        work.charge_steps(1)?;
        walk.extend(shape.children.iter().map(|child| &**child));
        let Some(ord) = held.ordinal(shape.id) else { continue };
        let Some(sheet) = sheets.get(&ord) else { continue };
        let as_read = one_cell_same(sheet, &shape.sheet, "LayerMember");
        let read_first = first_member(sheet).filter(|_| as_read).and_then(|ix| was.get(&ix).copied());
        let now = match first_member(&shape.sheet).and_then(|ix| is.get(&ix).copied()) {
            None => DEFAULT_LAYER,
            Some(name) if declared.contains(name) => name,
            // A name that no set declares: the shape is on `layout`, and its changed list rides with its change. An unchanged list has nowhere to ride, so it is left.
            Some(_) if !as_read => DEFAULT_LAYER,
            Some(_) => continue,
        };
        if writes.gone.is_empty() && read_first.is_none_or(|first| first == now) {
            continue;
        }
        // A group's own figure is on the layers of the group.
        for ord in [Some(ord), figures.get(&ord).copied()].into_iter().flatten() {
            let bytes = read_first.map_or(0, str::len).saturating_add(now.len());
            work.hold(MOVE_BYTES.saturating_add(bytes as u64), "memory for the layers of a page")?;
            writes.moves.push(LayerMove { ord, read_first: read_first.map(str::to_owned), now: now.to_owned() });
        }
    }
    Ok(writes)
}

/// The names of the layers of the drawing's held layer set, LibreOffice's five left out, in order.
fn held_set_names(doc: &Document) -> Vec<String> {
    doc.ext
        .get()
        .map(|data| data.odf.layers.as_slice())
        .unwrap_or_default()
        .iter()
        .filter(|layer| layer.name.ends_with(":layer"))
        .filter_map(|layer| layer.attrs.iter().find(|(name, _)| name.ends_with(":name")).map(|(_, value)| value.to_owned()))
        .filter(|name| !PRODUCER_LAYERS.contains(&name.as_str()))
        .collect()
}
