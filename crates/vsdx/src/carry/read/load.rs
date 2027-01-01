//! The blobs an item names: the macro parts a file that allows none leaves out, and one record's load. And what is left of a shape's item that no longer matches.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::stamp::Stamp;
use diacraft_doc::{Document, MemberMark, Shape, is_macro_name};
use diacraft_opc::xml::El;
use diacraft_sheetxml::model::{BlobRecord, decode_shape, stamp_of_bytes};

use super::{Decoded, Drop, Item, NoBlobs, Parts, State, shape_at, shape_at_mut, shape_copies, stamped};
use crate::carry::{shell, stamp};
use crate::read::reader::Reader;

/// What loading one blob record gave.
pub(super) enum BlobLoad {
    Loaded(Arc<[u8]>),
    Missing,
    Twice,
    Unaffordable,
    MacroSkipped,
}

impl Reader<'_> {
    /// The bytes one blob record names, copied into the model once for each part: the record's relationship, the part's size, its stamp and the pool's charge.
    pub(super) fn load_one(&mut self, record: &BlobRecord, skip: &HashSet<u32>, named: &HashMap<&str, u32>, parts: &mut Parts<'_>) -> BlobLoad {
        crate::work::carry_part_read(1);
        self.notes.report.carry.parts_seen = self.notes.report.carry.parts_seen.saturating_add(1);
        if skip.contains(&record.id.0) {
            return BlobLoad::MacroSkipped;
        }
        if named.get(record.path.as_str()).copied().unwrap_or(0) > 1 {
            return BlobLoad::Twice;
        }
        let Some(row) = parts.by_id.get(record.path.as_str()) else {
            return BlobLoad::Missing;
        };
        // What the record says it is: the size first, which costs nothing; the stamp of the bytes is the codec's to check as it takes them.
        let Some(target) = row.target.as_deref().filter(|target| self.has_part(target) && self.len_of(target) as u64 == record.size) else {
            return BlobLoad::Missing;
        };
        let copy = match parts.copies.get(&record.path) {
            Some(copy) => copy.clone(),
            None => {
                // Charged first, as every byte the model keeps is.
                let made = self.blob_of(target, record.size);
                parts.copies.insert(record.path.clone(), made.clone());
                if made.is_none() {
                    return BlobLoad::Unaffordable;
                }
                made
            }
        };
        if let Some(copy) = copy
            && stamp_of_bytes(&copy) == record.stamp
        {
            BlobLoad::Loaded(copy)
        } else {
            BlobLoad::Missing
        }
    }

    /// Drops the item of shape `id`, which was changed after the item was written. Words another program had hidden have no place to go back to in a text that was changed: they are left
    /// out, and the person is told. **The mark of a table's cell stays when only its words changed** ([`stamp::FP_BUT_WORDS`]), and nothing else of the item does.
    pub(super) fn drop_shape_item(&mut self, doc: &mut Document, spot: (bool, usize, &[u32]), item: &Item<'_>, id: u32, state: &mut State) {
        if item.fragment.children_named("text").any(|text| text.child("hidden").is_some()) {
            self.notes.warn("diacraft_hidden_words_stale", || {
                format!("words that another program had hidden in shape {id} are left out: the shape was changed after DiaCraft saved them")
            });
        }
        self.drop_item(Drop::Stale);
        self.keep_cell_mark(doc, spot, item, state);
    }

    /// Puts the mark of `item` back on the shape at `spot` (in a master or a page, which one, and its place) when the item says the shape without its words and the shape still is that.
    fn keep_cell_mark(&mut self, doc: &mut Document, (in_master, at, place): (bool, usize, &[u32]), item: &Item<'_>, state: &mut State) {
        let Some(said) = item.wrapper.attr(stamp::FP_BUT_WORDS).and_then(Stamp::parse) else { return };
        let list = if in_master { doc.masters.get(at).map(|m| &m.shapes) } else { doc.pages.get(at).map(|p| &p.shapes) };
        let Some(shape) = list.and_then(|list| shape_at(list, place)) else { return };
        if stamped(state, |stamps| stamp::shape_stamp_but_words(shape, stamps)) != said {
            return;
        }
        let fragment = item.fragment;
        // An item that does not decode is dropped whole, as it already is.
        let Decoded::Made(decoded, _) = self.decode_in(|budget, notes| decode_shape(fragment, &NoBlobs, budget, notes)) else { return };
        let Some(mark) = cell_mark(&decoded) else { return };
        if !self.copy_charge(state, shape_copies(shape, &mark)) {
            return;
        }
        let root = if in_master {
            doc.masters.get_mut(at).map(|m| &mut Arc::make_mut(m).shapes)
        } else {
            doc.pages.get_mut(at).map(|p| &mut Arc::make_mut(p).shapes)
        };
        if let Some(shape) = root.and_then(|list| shape_at_mut(list, place)) {
            // A held value alone names no place that the shape could lack.
            let _ = shell::shape_put(shape, &mark, &[]);
        }
    }

    /// The four warnings of a blob list's losses.
    pub(super) fn warn_blob_losses(&mut self, missing: u64, twice: u64, unaffordable: u64, macro_skipped: u64) {
        if macro_skipped > 0 {
            self.notes.warn("diacraft_macro_refused", || {
                format!("{macro_skipped} parts of a macro project that DiaCraft's part carries are left out: the type of the file allows no macros")
            });
        }
        if missing > 0 {
            self.notes.warn("diacraft_part_missing", || {
                format!("{missing} parts that DiaCraft's part names are not in the file, or are not what the item says, and are left out")
            });
        }
        if twice > 0 {
            self.notes.warn("diacraft_part_twice", || {
                format!("{twice} parts that DiaCraft's part carries are named by more than one record of one item, and are left out")
            });
        }
        if unaffordable > 0 {
            self.notes.warn("diacraft_items_not_read", || {
                format!("{unaffordable} parts that DiaCraft's part carries are left out: the memory a read may hold is spent")
            });
        }
    }
}

/// A shape that holds nothing but the mark of a table's cell that `decoded` holds, when it holds one.
fn cell_mark(decoded: &Shape) -> Option<Shape> {
    let Some(mark @ MemberMark::Cell(_)) = MemberMark::of(&decoded.ext.get()?.odf) else { return None };
    let mut alone = Shape::default();
    alone.ext.make_mut().odf.held.push(mark.held());
    Some(alone)
}

/// The blob numbers of macro parts that no other part names, when the file's type allows no macros.
pub(super) fn macro_blobs(fragment: &El, macros: bool) -> HashSet<u32> {
    if macros {
        return HashSet::new();
    }
    let (mut of_macros, mut of_others): (HashSet<u32>, HashSet<u32>) = (HashSet::new(), HashSet::new());
    for part in fragment.children_named("part") {
        let Some(blob) = part.attr("blob").and_then(|v| v.parse::<u32>().ok()) else { continue };
        let name = crate::carry::get_text(part, "name").unwrap_or_default();
        let by_role = matches!(part.attr("role"), Some("macro-project" | "macro-signature" | "macro-data"));
        let macro_part = part.attr("format") != Some("vsdx") && (by_role || is_macro_name(&name));
        if macro_part {
            of_macros.insert(blob);
        } else {
            of_others.insert(blob);
        }
    }
    of_macros.difference(&of_others).copied().collect()
}
