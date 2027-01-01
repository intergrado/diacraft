//! **What a page that the save writes as a whole holds of the element that it was read from**: a page that an undo brings back after a save took it out of the file has the
//! attributes and the children that DiaCraft draws nothing of, and each name in them leads to what it led to ([`Editor::name_that_leads`]). What the part cannot hold is left out, and the save says so.

use std::collections::HashSet;

use diacraft_doc::{Kept, Page, RawAttrs, RawElement, RawNode};

use crate::SaveNote;
use crate::ns::{DRAW as DRAW_URI, OFFICE as OFFICE_URI, SVG as SVG_URI};
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::elements::layers::OwnSet;
use crate::write::markup::emit::Pfx;
use crate::write::markup::kept::is_qname;
use crate::write::markup::scan::{Fam, ScanPage};

/// The names of the attributes by which a part finds an element.
const IDS: [&str; 2] = ["xml:id", "draw:id"];

/// The markup of a page beside its shapes.
#[derive(Default)]
pub(crate) struct KeptPage {
    /// The attributes of its start tag, but for its name and its master page's.
    pub attrs: String,
    /// The namespaces that the start tag declares for them.
    pub declared: Vec<(String, String)>,
    /// The children before its shapes: its title, its description, its layer set and its forms.
    pub before: String,
    /// The comments that the drawing holds as markup alone, which stand before those that it shows, and how many they are.
    pub comments: String,
    pub unread: u32,
    /// The children after its shapes: its transitions, its notes and what other programs wrote.
    pub after: String,
    /// Whether a layer set of its own is among them.
    pub own_layers: bool,
}

/// Where a child of a page or of a master page stands: before its shapes, among them or after them.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::write) enum Stands {
    Before,
    Among,
    After,
}

impl Stands {
    /// Where the element called `local` of the namespace `uri` stands by the schema of ODF.
    pub(in crate::write) fn of(uri: Option<&str>, local: &str) -> Stands {
        match (uri, local) {
            (Some(SVG_URI), "title" | "desc") | (Some(DRAW_URI), "layer-set") | (Some(OFFICE_URI), "forms") => Stands::Before,
            (Some(crate::ns::STYLE), _) => Stands::Before,
            (_, "annotation") => Stands::Among,
            _ => Stands::After,
        }
    }
}

impl Editor<'_, '_> {
    /// The markup that is written with the page `model`, whose element is put at `page`. `page` is told of the namespaces that the start tag declares.
    pub(super) fn kept_page(&mut self, model: &Page, page: &mut ScanPage, pfx: &Pfx) -> Result<KeptPage, WriteError> {
        let mut out = KeptPage::default();
        let Some(kept) = kept_of(model) else { return Ok(out) };
        self.work.charge_steps(kept.raw.len().saturating_add(kept.kept.len()))?;
        let taken = self.taken_ids(kept)?;
        let mut ids_left = 0;
        self.page_attributes(kept, (page, pfx), &taken, &mut out, &mut ids_left)?;
        page.declared = out.declared.iter().map(|(prefix, _)| prefix.clone()).collect();
        page.ns = Some(out.declared.clone());
        let own_set = OwnSet::of(model, self.work)?;
        for el in kept.kept.iter().filter_map(|placed| element_of(&placed.node)) {
            let is_the_set = OwnSet::is(el) && !out.own_layers;
            let el = own_set.as_ref().filter(|_| is_the_set).map_or(el, |set| &set.element);
            out.own_layers |= is_the_set;
            let freed = (!taken.is_empty()).then(|| without_ids(el, &taken, &mut ids_left));
            let Some((text, uri)) = self.kept_element(freed.as_ref().unwrap_or(el), page, pfx)? else {
                self.notes.push(SaveNote::DocumentDataUnwritten { definitions: 0, layers: 0, styles: 0, containers: 1 });
                continue;
            };
            match Stands::of(uri.as_deref(), diacraft_doc::local_name(&el.name)) {
                Stands::Before => out.before.push_str(&text),
                Stands::Among => {
                    out.comments.push_str(&text);
                    out.unread = out.unread.saturating_add(1);
                }
                Stands::After => out.after.push_str(&text),
            }
        }
        if ids_left > 0 {
            self.notes.push(SaveNote::DocumentDataUnwritten { definitions: 0, layers: 0, styles: 0, containers: ids_left });
        }
        Ok(out)
    }

    /// The attributes of the start tag: the drawing-page style by the name that the part has for it, then the others as they were.
    fn page_attributes(
        &mut self,
        kept: &Kept,
        (page, pfx): (&ScanPage, &Pfx),
        taken: &HashSet<&str>,
        out: &mut KeptPage,
        ids_left: &mut usize,
    ) -> Result<(), WriteError> {
        let is_style = |name: &str, ed: &Self| {
            let prefix = name.strip_suffix(":style-name").filter(|prefix| is_qname(prefix));
            prefix.is_some_and(|prefix| ed.need(page, prefix, pfx, (true, None)).uri().as_deref() == Some(DRAW_URI))
        };
        if let Some((_, style)) = kept.raw.iter().find(|(name, _)| is_style(name, self))
            && let Some(leads) = self.page_style_that_leads(style)?
        {
            self.work.charge_attribute(self.limits)?;
            out.attrs.push_str(&pfx.attr(crate::read::values::names::Ns::Draw, "style-name", &leads));
        }
        let free = RawAttrs::from_pairs(kept.raw.iter().filter(|(name, value)| !(IDS.contains(name) && taken.contains(value))));
        *ids_left = ids_left.saturating_add(kept.raw.len().saturating_sub(free.len()));
        let tag = self.kept_on_tag(&free, page, pfx, &[(DRAW_URI, "name"), (DRAW_URI, "style-name"), (DRAW_URI, "master-page-name")])?;
        out.attrs.push_str(&tag.attrs);
        out.declared = tag.declared;
        Ok(())
    }

    /// The name that the part has for the drawing-page style that the markup being written calls `name`: `None` for one that the drawing keeps and that cannot be written, which the save counts.
    pub(in crate::write) fn page_style_that_leads(&mut self, name: &str) -> Result<Option<String>, WriteError> {
        const KIND: &str = "drawing-page";
        if let Some(new) = self.name_that_leads(KIND, name)? {
            return Ok(Some(new.to_string()));
        }
        // (A name that was taken for a style that could not be written leads nowhere.)
        self.work.charge_steps(self.book.as_ref().map_or(0, |book| book.written.len()))?;
        let leads = self.book.as_ref().is_none_or(|book| book.find_def(name, Fam::DrawingPage).is_some() || book.is_written(name, Fam::DrawingPage));
        Ok((leads || !self.keeps_whole(KIND, name)?).then(|| name.to_owned()))
    }

    /// The ids of `kept` that an element of the part has now: one was given to another element while the page was not in the file. One look at each byte of the part, where the markup has an id.
    fn taken_ids<'k>(&mut self, kept: &'k Kept) -> Result<HashSet<&'k str>, WriteError> {
        let mut wanted: HashSet<&'k str> = HashSet::new();
        for_each_id(Some(kept), &mut |id| {
            wanted.insert(id);
        });
        if wanted.is_empty() {
            return Ok(wanted);
        }
        self.work.charge_copy(self.bytes.len(), self.limits)?;
        let mut taken = HashSet::new();
        for piece in self.bytes.split(|byte| *byte == b' ' || *byte == b'\n' || *byte == b'\t' || *byte == b'\r') {
            let Some(value) = IDS.iter().find_map(|id| piece.strip_prefix(id.as_bytes())).and_then(|rest| rest.strip_prefix(b"=")) else { continue };
            let Some((quote, value)) = value.split_first() else { continue };
            let end = value.iter().position(|byte| byte == quote).unwrap_or(value.len());
            if let Some(id) = value.get(..end).and_then(|id| std::str::from_utf8(id).ok()).and_then(|id| wanted.get(id)) {
                taken.insert(*id);
            }
        }
        Ok(taken)
    }
}

/// The markup that the drawing keeps of the element of `page`, which is written with the page: `None` for a page that was read from a master page and is a page of the drawing now, whose markup is a
/// master page's.
pub(in crate::write) fn kept_of(page: &Page) -> Option<&Kept> {
    let odf = &page.ext.get()?.odf;
    let was_a_master_page = odf.kept.raw.is_empty() && !odf.master_page_attrs.is_empty();
    let holds = !(odf.kept.raw.is_empty() && odf.kept.kept.is_empty());
    (holds && (page.background || !was_a_master_page)).then_some(&odf.kept)
}

/// The largest number of an id `id<number>` in the markup that is written with `page`, and 0 for none: the ids that the save gives are above it.
pub(in crate::write) fn highest_id(page: &Page) -> u64 {
    let number = |value: &str| value.strip_prefix("id").and_then(|digits| digits.parse::<u64>().ok()).unwrap_or(0);
    let mut highest = 0;
    for_each_id(kept_of(page), &mut |id| highest = highest.max(number(id)));
    highest
}

/// Gives `each` the ids that `kept` gives its elements.
fn for_each_id<'k>(kept: Option<&'k Kept>, each: &mut dyn FnMut(&'k str)) {
    let Some(kept) = kept else { return };
    let mut left: Vec<&'k RawElement> = kept.kept.iter().filter_map(|placed| element_of(&placed.node)).collect();
    IDS.iter().filter_map(|id| kept.raw.get(id)).for_each(&mut *each);
    while let Some(el) = left.pop() {
        IDS.iter().filter_map(|id| el.attrs.get(id)).for_each(&mut *each);
        left.extend(el.children.iter().filter_map(element_of));
    }
}

fn element_of(node: &RawNode) -> Option<&RawElement> {
    match node {
        RawNode::Element(el) => Some(el),
        _ => None,
    }
}

/// `el` without the ids in `taken`, and how many those are.
fn without_ids(el: &RawElement, taken: &HashSet<&str>, left: &mut usize) -> RawElement {
    let stays = |(name, value): &(&str, &str)| !(IDS.contains(name) && taken.contains(value));
    let attrs = RawAttrs::from_pairs(el.attrs.iter().filter(stays));
    *left = left.saturating_add(el.attrs.len().saturating_sub(attrs.len()));
    let children = el.children.iter().map(|node| match node {
        RawNode::Element(child) => RawNode::Element(without_ids(child, taken, left)),
        other => other.clone(),
    });
    let children = children.collect();
    RawElement { name: std::sync::Arc::clone(&el.name), attrs, children }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/changes/structure/kept_page/tests.rs"]
mod tests;
