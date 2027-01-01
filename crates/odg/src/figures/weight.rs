//! What a drawing holds in memory, by the allocations that it is made of, each once ([`Weight`]): the attributes, the elements and the held values that its extension slots have here, and its sheets in
//! [`sheets`].
//!
//! The figures count the letters of a name for each object that says it, and a node for each attribute. In memory the objects that a file gave the same attributes share one list of them, and the names
//! and most values are shared by all lists, so for a page of thousands of shapes the figures are several times what is held.

mod sheets;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Ext, ExtData, Held, HeldStyleValue, Kept, OdfPage, OdfRow, OdfShape, OdfStyle, OdfText, OdfTextStyle, Passthrough, RawAttrs, RawElement, RawNode,
    TextPart,
};

use crate::report::Skew;

/// The two counts that stand before what an `Arc` holds.
const COUNTS: usize = 2 * size_of::<usize>();

/// A count of allocations by their addresses.
#[derive(Default)]
pub(crate) struct Weight {
    bytes: u64,
    /// The allocations met so far that more than one place holds, by address.
    met: HashSet<usize>,
}

impl Weight {
    /// Whether `held` is met for the first time.
    pub(crate) fn first<T: ?Sized>(&mut self, held: &Arc<T>) -> bool {
        Arc::strong_count(held) <= 1 || self.met.insert(Arc::as_ptr(held).cast::<u8>().addr())
    }

    /// What the allocations met so far take.
    pub(crate) fn bytes(&self) -> u64 {
        self.bytes
    }

    pub(super) fn add(&mut self, size: usize) {
        self.bytes = self.bytes.saturating_add(allocation(size));
    }

    /// The places of a list, those that nothing stands in too.
    pub(crate) fn places<T>(&mut self, list: &Vec<T>) {
        if list.capacity() > 0 {
            self.add(list.capacity().saturating_mul(size_of::<T>()));
        }
    }

    /// The places of a list that is held behind its counts.
    pub(crate) fn shared_places<T>(&mut self, list: &Arc<[T]>) {
        if self.first(list) {
            self.add(COUNTS.saturating_add(size_of_val(&**list)));
        }
    }

    pub(crate) fn map<K, V>(&mut self, map: &HashMap<K, V>) {
        if map.capacity() > 0 {
            self.add(table(map.capacity(), size_of::<(K, V)>()));
        }
    }

    pub(crate) fn set<K>(&mut self, set: &HashSet<K>) {
        if set.capacity() > 0 {
            self.add(table(set.capacity(), size_of::<K>()));
        }
    }

    /// What is held behind its counts, with what `inside` weighs of it.
    pub(crate) fn held_once<T>(&mut self, held: &Arc<T>, inside: impl FnOnce(&mut Weight, &T)) {
        if self.first(held) {
            self.add(COUNTS.saturating_add(size_of::<T>()));
            inside(self, held);
        }
    }

    pub(crate) fn string(&mut self, text: &String) {
        if text.capacity() > 0 {
            self.add(text.capacity());
        }
    }

    pub(crate) fn skew(&mut self, skew: &Skew) {
        self.add(size_of::<Skew>());
        self.text(&skew.said);
    }

    pub(crate) fn text(&mut self, text: &Arc<str>) {
        if self.first(text) {
            self.add(text.len().saturating_add(COUNTS));
        }
    }

    pub(crate) fn texts<const N: usize>(&mut self, texts: [&Option<Arc<str>>; N]) {
        for text in texts.into_iter().flatten() {
            self.text(text);
        }
    }

    pub(super) fn raw(&mut self, attrs: &RawAttrs) {
        let Some(list) = attrs.shared_list() else { return };
        if self.first(list) {
            self.add(COUNTS.saturating_add(size_of_val(&**list)));
            self.places(list);
            for (name, value) in list.iter() {
                self.text(name);
                self.text(value);
            }
        }
    }

    pub(super) fn passthrough(&mut self, kept: &Passthrough) {
        let Some(list) = kept.shared_list() else { return };
        if self.first(list) {
            self.add(COUNTS.saturating_add(size_of_val(&**list)));
            self.places(list);
            self.nodes(list.iter().map(|placed| &placed.node).collect());
        }
    }

    /// The nodes of `stack` and all that is in them, by a stack of their own: an element holds elements as deep as a file may nest them.
    fn nodes(&mut self, mut stack: Vec<&RawNode>) {
        while let Some(node) = stack.pop() {
            match node {
                RawNode::Element(element) => {
                    self.element_itself(element);
                    stack.extend(element.children.iter());
                }
                RawNode::Text(text) | RawNode::Comment(text) => self.text(text),
                RawNode::Pi { target, data } => {
                    self.text(target);
                    self.text(data);
                }
            }
        }
    }

    /// What an element holds beside what its children hold.
    fn element_itself(&mut self, element: &RawElement) {
        self.text(&element.name);
        self.raw(&element.attrs);
        self.places(&element.children);
    }

    fn element(&mut self, element: &Arc<RawElement>) {
        if self.first(element) {
            self.add(COUNTS.saturating_add(size_of::<RawElement>()));
            self.element_itself(element);
            self.nodes(element.children.iter().collect());
        }
    }

    fn kept(&mut self, kept: &Kept) {
        self.raw(&kept.raw);
        self.passthrough(&kept.kept);
    }

    /// What an extension slot holds, with `odf` for the side of it that is ODF's.
    pub(super) fn slot<T: Default + Clone + PartialEq>(&mut self, slot: &Ext<T>, odf: impl FnOnce(&mut Weight, &T)) {
        let Some(data) = slot.get() else { return };
        // (The slot does not say how many objects share it.)
        if self.met.insert(std::ptr::from_ref(data).addr()) {
            self.add(COUNTS.saturating_add(size_of::<ExtData<T>>()));
            odf(self, &data.odf);
            self.places(&data.vsdx.0);
            for (name, kept) in &data.vsdx.0 {
                self.text(name);
                self.kept(kept);
            }
            self.kept(&data.native);
        }
    }

    /// A slot that holds markup alone.
    pub(super) fn kept_slot(&mut self, slot: &Ext<Kept>) {
        self.slot(slot, |weight, kept| weight.kept(kept));
    }

    fn held(&mut self, held: &Held) {
        self.raw(&held.attrs);
        self.passthrough(&held.kept);
    }

    fn held_style_values(&mut self, held: &Vec<HeldStyleValue>) {
        self.places(held);
        for value in held {
            self.raw(&value.attrs);
            self.passthrough(&value.kept);
        }
    }

    pub(super) fn odf_shape(&mut self, shape: &OdfShape) {
        self.kept(&shape.kept);
        self.texts([&shape.style_name]);
        self.places(&shape.held);
        shape.held.iter().for_each(|held| self.held(held));
        self.raw(&shape.units);
    }

    pub(super) fn odf_row(&mut self, row: &OdfRow) {
        self.kept(&row.kept);
        self.texts([&row.style_name]);
        row.held.iter().for_each(|held| self.held(held));
    }

    pub(super) fn odf_page(&mut self, page: &OdfPage) {
        self.kept(&page.kept);
        self.texts([&page.master_page, &page.layout]);
        for attrs in [&page.master_page_attrs, &page.layout_props, &page.units] {
            self.raw(attrs);
        }
        page.drawing_page_style.iter().for_each(|style| self.element(style));
    }

    pub(super) fn odf_style(&mut self, style: &OdfStyle) {
        self.kept(&style.kept);
        self.texts([&style.name, &style.display_name, &style.parent, &style.family]);
        self.raw(&style.unmapped);
        self.raw(&style.units);
        self.places(&style.held);
        style.held.iter().for_each(|held| self.held(held));
        self.held_style_values(&style.text_held);
    }

    fn text_style(&mut self, style: &OdfTextStyle) {
        self.texts([&style.name]);
        self.held_style_values(&style.held);
    }

    /// The parts of a text.
    pub(super) fn parts(&mut self, parts: &Vec<TextPart>) {
        self.places(parts);
        for part in parts {
            match part {
                TextPart::Raw(node) => self.nodes(vec![node]),
                TextPart::OdfRaw(node) | TextPart::NativeRaw(node) => {
                    self.add(size_of::<RawNode>());
                    self.nodes(vec![node]);
                }
                TextPart::Chars(text) | TextPart::Hidden(text) | TextPart::Fld { ix: _, text } => self.text(text),
                TextPart::Cp(_) | TextPart::Pp(_) | TextPart::Tp(_) => {}
            }
        }
    }

    pub(super) fn odf_text(&mut self, text: &OdfText) {
        self.kept(&text.kept);
        if let Some(links) = &text.links
            && self.first(links)
        {
            self.add(COUNTS.saturating_add(size_of_val(&**links)));
            self.places(&links.places);
        }
        self.places(&text.paragraphs);
        for paragraph in &text.paragraphs {
            self.text_style(&paragraph.style);
            self.places(&paragraph.runs);
            self.places(&paragraph.levels);
            let lists = paragraph.levels.iter().flat_map(|level| [&level.list, &level.item]);
            for element in lists.chain([&paragraph.element]).flatten() {
                self.element(element);
            }
            for run in &paragraph.runs {
                self.text_style(&run.style);
                run.element.iter().for_each(|element| self.element(element));
            }
        }
    }
}

/// The bytes of memory that an allocation of `size` bytes takes, by the law of the memory tests (`integration-tests/crates/odg/it/read/memory_counted.rs`): its words of eight bytes, an eighth more
/// for the classes of sizes of the allocator, and the most that one keeps for itself.
fn allocation(size: usize) -> u64 {
    (size.div_ceil(8) as u64).saturating_mul(9).saturating_add(24)
}

/// The bytes of the one allocation that a hash map or set with room for `capacity` entries of `size` bytes has: its places are a power of two of which an eighth stays free, each with a byte
/// beside it, and a group of sixteen more.
fn table(capacity: usize, size: usize) -> usize {
    let places = capacity.saturating_add(capacity / 7).checked_next_power_of_two().unwrap_or(usize::MAX).max(4);
    places.saturating_mul(size.saturating_add(1)).saturating_add(32)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/figures/weight/tests.rs"]
mod tests;
