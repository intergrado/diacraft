//! **What the markup of a shape names, in the part that a save writes it in.** A save into a file takes out the automatic styles that nothing in the drawing names, and Undo can bring back a shape
//! whose styles are gone from the file by then, or whose style's name another style has taken. So each automatic style that such markup names is looked for when the markup is written. It is named
//! as it is while it says what the file said of it. If not, it is written again as the file said it, under its own name where that is free and else under a new one, which the markup then names.
//!
//! The model path writes every style that markup names with the document's own data (`document.rs`), and looks for none here.
//!
//! **Cost**: one look at each element and attribute of the markup, a second where a name changes, and one or two at each style that it names, once for a save however many shapes name it.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{KeptStyle, OdfDoc, Page, RawAttrs, RawElement, Shape};

use super::kept_styles::KeptStyles;
use super::moved_shapes::{OfPart, family_of, other, read_from, with_head};
use super::style_refs::{NewName, References};
use super::{bounded_element, element_total};
use crate::read::kept::odfdoc::OTHER;
use crate::write::WriteError;
use crate::write::elements::shapes::{Editor, MOST_KEPT_PER_SHAPE};
use crate::write::markup::emit::Pfx;
use crate::write::markup::kept::{Bindings, declare_into};
use crate::write::markup::scan::{Fam, PartKind};
use crate::write::styling::styles::Written;

/// How many styles deep a style that names another is followed: a list style names a text style, and a data style names others. What is deeper keeps its names.
const MOST_DEEP: usize = 16;

/// The automatic styles that the markup written names, as the part has them.
#[derive(Default)]
pub(in crate::write) struct KeptNames<'w> {
    /// What the drawing keeps of the styles of each part, made when markup of it is first written.
    parts: HashMap<PartKind, Kept<'w>>,
    /// The part that the shape being written was read from: `None` for the one being written.
    from: Option<PartKind>,
    /// Each style that was looked for, by the part, the kind and the name that the markup gives it.
    found: HashMap<(PartKind, &'static str, String), Found>,
    /// How many styles name each other down to the one being looked for.
    depth: usize,
    /// The levels of list styles that a line has left for a list of its own, each by the part, the name and the number: counted once for the note of the save.
    left_levels: HashSet<(PartKind, String, usize)>,
}

/// The styles that the drawing keeps of one part, and what the prefixes in them stand for.
struct Kept<'w> {
    styles: OfPart<'w>,
    bound: Arc<Bindings>,
}

/// What the part being written has of a style.
#[derive(Clone)]
enum Found {
    /// The drawing keeps no whole style of the name, so the name stays.
    Nothing,
    /// The styles at these places say what the file said.
    Held(Vec<usize>),
    /// It is written again under this name.
    Written(Arc<str>),
}

impl<'w> Editor<'_, 'w> {
    /// Notes the part that `shape`, which is written next, was read from. Gives what was noted before, for [`Editor::reads_on`].
    pub(in crate::write) fn reads_from(&mut self, shape: &Shape) -> Option<PartKind> {
        std::mem::replace(&mut self.kept_names.from, read_from(shape))
    }

    /// Notes the part that the markup of `page` was read from, for what is written of the page itself. Gives what was noted before, for [`Editor::reads_on`].
    pub(in crate::write) fn reads_page_from(&mut self, page: Option<&Page>) -> Option<PartKind> {
        let of = |page: &Page| page.ext.get().map(|ext| if ext.odf.kept.raw.is_empty() { PartKind::Styles } else { PartKind::Content });
        std::mem::replace(&mut self.kept_names.from, page.and_then(of))
    }

    /// The shape is written: what is written next is of the part noted before it.
    pub(in crate::write) fn reads_on(&mut self, before: Option<PartKind>) {
        self.kept_names.from = before;
    }

    /// The part that the markup being written is of, where the save looks for the styles that it names.
    fn part_of_names(&mut self) -> Result<Option<PartKind>, WriteError> {
        let is_written_whole = self.work.model_path || self.book.as_ref().is_none_or(|book| book.auto.is_none());
        let doc = self.doc;
        let Some(odf) = doc.ext.get().map(|data| &data.odf).filter(|odf| !is_written_whole && !odf.styles.is_empty()) else { return Ok(None) };
        let from = self.kept_names.from.unwrap_or(self.part);
        self.keep_part(odf, from)?;
        if self.flat {
            self.keep_part(odf, other(from))?;
        }
        Ok(Some(from))
    }

    fn keep_part(&mut self, odf: &'w OdfDoc, part: PartKind) -> Result<(), WriteError> {
        if self.kept_names.parts.contains_key(&part) {
            return Ok(());
        }
        self.work.charge_steps(odf.styles.len())?;
        let mut bound = Bindings::new();
        for attrs in KeptStyles::roots(part, odf) {
            declare_into(&mut bound, attrs.iter());
        }
        self.kept_names.parts.insert(part, Kept { styles: OfPart::of(odf, part), bound: Arc::new(bound) });
        Ok(())
    }

    /// The kept element `el` with the names that the part has for the automatic styles it names: `None` where they are its own. `holder` is the kind of the style that `el` is.
    pub(in crate::write) fn with_names_that_lead(&mut self, el: &RawElement, holder: &'static str) -> Result<Option<RawElement>, WriteError> {
        let Some(from) = self.part_of_names()? else { return Ok(None) };
        let mut names: BTreeSet<(&'static str, String)> = BTreeSet::new();
        let mut note = |kind: &'static str, name: &str| -> NewName {
            names.insert((kind, name.to_owned()));
            None
        };
        self.walk_names(from, (el, holder), &mut note)?;
        let mut renamed: HashMap<(&'static str, String), Arc<str>> = HashMap::new();
        for (kind, name) in names {
            if let Some(new) = self.name_that_leads(kind, &name)? {
                renamed.insert((kind, name), new);
            }
        }
        if renamed.is_empty() {
            return Ok(None);
        }
        self.walk_names(from, (el, holder), &mut |kind, name| renamed.get(&(kind, name.to_owned())).cloned())
    }

    /// Gives `each` the names of styles in `el`, which is of the part `from`. The element with the names that it gives back, if any.
    fn walk_names(
        &mut self,
        from: PartKind,
        (el, holder): (&RawElement, &'static str),
        each: &mut dyn FnMut(&'static str, &str) -> NewName,
    ) -> Result<Option<RawElement>, WriteError> {
        let Some(kept) = self.kept_names.parts.get(&from) else { return Ok(None) };
        References { bound: &kept.styles.bound, each, limits: self.limits, work: self.work }.style(el, holder)
    }

    /// The name that the part has for the automatic style of `kind` that the markup being written calls `name`: `None` for the same. The style is there from then on: it is named once more, or is
    /// written again. (Of styles that name each other in a round, the first one met is taken to keep its name.)
    pub(in crate::write) fn name_that_leads(&mut self, kind: &'static str, name: &str) -> Result<NewName, WriteError> {
        let Some(from) = self.part_of_names()?.filter(|_| self.kept_names.depth < MOST_DEEP) else { return Ok(None) };
        self.work.charge_steps(1)?;
        let key = (from, kind, name.to_owned());
        let found = match self.kept_names.found.get(&key) {
            Some(found) => found.clone(),
            None => {
                self.work.charge_copy(name.len(), self.limits)?;
                self.kept_names.found.insert(key.clone(), Found::Nothing);
                self.kept_names.depth = self.kept_names.depth.saturating_add(1);
                let found = self.find_or_write(from, kind, name);
                self.kept_names.depth = self.kept_names.depth.saturating_sub(1);
                let found = found?;
                self.kept_names.found.insert(key, found.clone());
                found
            }
        };
        match found {
            Found::Nothing => Ok(None),
            Found::Held(places) => {
                if let Some(book) = self.book.as_mut() {
                    places.into_iter().for_each(|at| book.add_reference(at));
                }
                Ok(None)
            }
            Found::Written(new) => Ok(Some(new).filter(|new| **new != *name)),
        }
    }

    /// Whether the drawing keeps the automatic style of `kind` that the markup being written calls `name` whole, as the file had it.
    pub(in crate::write) fn keeps_whole(&mut self, kind: &'static str, name: &str) -> Result<bool, WriteError> {
        Ok(self.part_of_names()?.is_some_and(|from| !self.kept_whole(from, kind, name).is_empty()))
    }

    /// The automatic list style that the markup being written calls `name`, as the file had it.
    pub(in crate::write) fn kept_list_style(&mut self, name: &str) -> Result<Option<&'w RawElement>, WriteError> {
        let Some(from) = self.part_of_names()? else { return Ok(None) };
        Ok(self.kept_whole(from, "list-style", name).first().map(|style| &*style.element))
    }

    /// Notes that a line has left the level `depth` of that list style. Gives whether it is the first.
    pub(in crate::write) fn leaves_list_level(&mut self, name: &str, depth: usize) -> bool {
        let from = self.kept_names.from.unwrap_or(self.part);
        self.kept_names.left_levels.insert((from, name.to_owned(), depth))
    }

    /// The automatic styles that the tag of `el` names and that the drawing keeps whole: those that [`Editor::with_names_that_lead`] finds or writes for it.
    pub(in crate::write) fn names_kept(&mut self, el: &RawElement) -> Result<BTreeSet<String>, WriteError> {
        if !el.attrs.iter().any(|(name, _)| name.ends_with("style-name")) {
            return Ok(BTreeSet::new());
        }
        let Some(from) = self.part_of_names()? else { return Ok(BTreeSet::new()) };
        let tag = RawElement { name: Arc::clone(&el.name), attrs: el.attrs.clone(), children: Vec::new() };
        let mut names: BTreeSet<(&'static str, String)> = BTreeSet::new();
        let mut note = |kind: &'static str, name: &str| -> NewName {
            names.insert((kind, name.to_owned()));
            None
        };
        self.walk_names(from, (&tag, OTHER), &mut note)?;
        Ok(names.into_iter().filter(|(kind, name)| !self.kept_whole(from, kind, name).is_empty()).map(|(_, name)| name).collect())
    }

    /// The styles of `kind` called `name` that the drawing keeps whole of the part `from`, or of the other part of a flat drawing, which has one container for both. (What it keeps of a style that a
    /// shape or its text names is only what no cell says. A style for dates and numbers is none of them: no save takes one out.)
    fn kept_whole(&self, from: PartKind, kind: &'static str, name: &str) -> Vec<&'w KeptStyle> {
        let is_whole = |style: &&'w KeptStyle| match kind {
            "graphic" | "paragraph" | "text" => style.family.starts_with("unused"),
            _ => matches!(style.element.name.rsplit(':').next(), Some("style" | "list-style")),
        };
        let of =
            |part: PartKind| self.kept_names.parts.get(&part).map(|kept| kept.styles.get((kind, name)).iter().copied().filter(is_whole).collect());
        let own: Vec<&'w KeptStyle> = of(from).unwrap_or_default();
        if own.is_empty() && self.flat { of(other(from)).unwrap_or_default() } else { own }
    }

    fn find_or_write(&mut self, from: PartKind, kind: &'static str, name: &str) -> Result<Found, WriteError> {
        let family = family_of(kind);
        let mut styles: Vec<(RawElement, Option<usize>)> = Vec::new();
        for style in self.kept_whole(from, kind, name) {
            if !bounded_element(&style.element, MOST_KEPT_PER_SHAPE) {
                self.texts.style_attributes_left = self.texts.style_attributes_left.saturating_add(1);
                return Ok(Found::Nothing);
            }
            let element = self.as_the_part_has_it(&style.element, kind)?;
            let place = self.style_that_says(family, name, &element)?;
            styles.push((element, place));
        }
        let held: Vec<usize> = styles.iter().filter_map(|(_, place)| *place).collect();
        if held.len() == styles.len() {
            return Ok(if held.is_empty() { Found::Nothing } else { Found::Held(held) });
        }
        self.write_again(from, (family, name), styles, &held)
    }

    /// The kept style `el` with the names that the part has for the styles it names, and without a parent that the drawing does not have.
    fn as_the_part_has_it(&mut self, el: &RawElement, kind: &'static str) -> Result<RawElement, WriteError> {
        let mut made = match self.with_names_that_lead(el, kind)? {
            Some(made) => made,
            None => {
                self.work.charge_copy(element_total(el, MOST_KEPT_PER_SHAPE).unwrap_or(MOST_KEPT_PER_SHAPE), self.limits)?;
                el.clone()
            }
        };
        if made.attrs.iter().any(|(key, value)| is_parent(key) && !self.commons.contains(value)) {
            made.attrs = RawAttrs::from_pairs(made.attrs.iter().filter(|(key, _)| !is_parent(key)));
        }
        Ok(made)
    }

    /// Writes `styles`, which are of `family` and which the file called `name`: those that the part has not, at the places `held`, where the name is free, and else all of them under a new name.
    fn write_again(
        &mut self,
        from: PartKind,
        (family, name): (Fam, &str),
        styles: Vec<(RawElement, Option<usize>)>,
        held: &[usize],
    ) -> Result<Found, WriteError> {
        const NO_BOOK: WriteError = WriteError::Mismatch("a style without the styles of the part");
        let is_common = self.commons.contains(name);
        let book = self.book.as_mut().ok_or(NO_BOOK)?;
        let is_free = !is_common && !book.names.is_made(name) && !book.is_missing(name) && book.places(name, family).all(|at| held.contains(&at));
        let written = if is_free { name.to_owned() } else { book.names.next(family) };
        book.names.make(&written);
        let scope = book.auto.as_ref().map(|auto| auto.scope).ok_or(NO_BOOK)?;
        let bound = self.kept_names.parts.get(&from).map(|kept| Arc::clone(&kept.bound)).unwrap_or_default();
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        for (element, place) in styles {
            if let Some(at) = place.filter(|_| is_free) {
                self.book.as_mut().ok_or(NO_BOOK)?.add_reference(at);
                continue;
            }
            let element = if is_free { element } else { with_head(&element, &[], Some(&written)) };
            let Some(text) = self.style_element(&element, [&*bound], &pfx)? else {
                self.texts.style_attributes_left = self.texts.style_attributes_left.saturating_add(1);
                return Ok(Found::Nothing);
            };
            self.work.charge_style_copy(text.len(), self.limits)?;
            self.put_style(text)?;
            self.book.as_mut().ok_or(NO_BOOK)?.written.push(Written { name: written.clone(), family, attrs: Vec::new(), prop: 0 });
        }
        Ok(Found::Written(Arc::from(written)))
    }
}

/// Whether the attribute `key` of a style names its parent.
fn is_parent(key: &str) -> bool {
    key.split_once(':').is_some_and(|(prefix, local)| prefix != "xmlns" && local == "parent-style-name")
}
