//! One copy of masters into a document, kept from the first master of it to the last.

mod companions;
mod renewed;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::standin::Original;
use diacraft_doc::{Document, ForeignData, Master, Media, ShapeList, SharedVec, Style};
use diacraft_vsdx::MasterNames;

use crate::draw::data_graphic::style_master;
use crate::draw::{FileTies, Pictures};
use crate::picture_standin;
use crate::stencil::store::taken_names::{TakenNames, is_copy_name};

use super::meter::Meter;
use super::named::StyleSheets;
use super::rows::Rows;
use super::same_shapes::{same_shapes, same_sheet};
use super::shown::pictures_shown;
use super::styles::Styles;
use super::{Brought, Identity, MAX_BRING_NODES, MAX_PASTE_NODES, Plan, Refusal, apply, find_same_master, plan, same_guid};
pub(super) use renewed::unique_id;

/// One copy of masters into a document: the meter that bounds it, and the styles and pictures it has brought, so that what many of its masters use is read once.
/// After a refusal the copy is over.
pub(crate) struct Copying {
    pub(super) meter: Meter,
    pub(super) styles: Styles,
    /// Whether it is a paste from another drawing, whose caller carries the pictures and the masters named by `USE()`.
    pub(super) carried: bool,
    /// Whether the masters keep the names they have, as those of a copy of a whole stencil do; any other master added takes a free name.
    keeps_names: bool,
    /// The names the drawing's masters hold, read at the first master added and kept with those added after.
    taken: Option<TakenNames>,
    /// The names of the source's masters that their copies hold another of, in capitals, each with the name a `USE()` is to write.
    used: HashMap<String, Arc<str>>,
    /// The places in the target of every master this copy added, for a paste.
    every: Vec<usize>,
    /// Whether the meter starts again for each master, as for masters a person picked one by one.
    each_anew: bool,
    /// The pictures of the target, read when a master first shows one.
    pictures: Option<Pictures>,
    /// The relationships of the file the masters come from.
    rows: Rows,
    /// What the copy may still draw of the PNGs that stand for SVG and WebP pictures.
    stand_ins: Option<picture_standin::Budget>,
    /// The drawing's masters that a name has been matched against already, so that each is compared with the stencil's once.
    compared: HashSet<u32>,
    /// What the comparisons of this copy have visited, all together held to the meter's budget: they are no part of the copy.
    compare_used: usize,
    /// The old `UniqueID` of each master of this copy that was made new, by its key.
    renewed: HashMap<String, Arc<str>>,
    /// The places in the target of the masters this bring added, whose formulas are rewritten when it ends.
    added: Vec<usize>,
    /// The source's master names, made once for the copy, and the master list they were made from.
    source_names: MasterNames,
    source_masters: Option<SharedVec<Arc<Master>>>,
    /// The source's style sheets, made once for the copy, and the style list they were made from.
    source_styles: StyleSheets,
    source_style_list: Option<SharedVec<Arc<Style>>>,
}

impl Copying {
    pub(super) fn new(budget: usize, carried: bool) -> Copying {
        Copying {
            meter: Meter { used: 0, budget },
            styles: Styles::default(),
            carried,
            keeps_names: false,
            taken: None,
            used: HashMap::new(),
            every: Vec::new(),
            each_anew: false,
            pictures: None,
            rows: Rows::default(),
            stand_ins: None,
            compared: HashSet::new(),
            compare_used: 0,
            renewed: HashMap::new(),
            added: Vec::new(),
            source_names: MasterNames::default(),
            source_masters: None,
            source_styles: StyleSheets::default(),
            source_style_list: None,
        }
    }

    /// The masters of a whole stencil, copied into a stencil of their own as they are: all of them together held to [`MAX_BRING_NODES`].
    pub(crate) fn of_masters() -> Copying {
        Copying { keeps_names: true, ..Copying::new(MAX_BRING_NODES, false) }
    }

    /// The masters a person picked to copy, one command for all of them: the styles they share are read once, and each master is held to [`MAX_BRING_NODES`]
    /// as one copied alone is.
    pub(crate) fn of_picked() -> Copying {
        Copying { each_anew: true, ..Copying::new(MAX_BRING_NODES, false) }
    }

    /// Masters of shapes copied from another drawing, all of them together held to [`MAX_PASTE_NODES`]: a master that shows pictures comes with them, since the caller has
    /// taken out every relationship and given each picture a media of this drawing's own, and the masters it names by `USE()` are the caller's to bring.
    pub(crate) fn of_pasted() -> Copying {
        Copying::new(MAX_PASTE_NODES, true)
    }

    /// [`super::bring_master`] as one of the masters of this copy.
    pub(crate) fn bring(&mut self, doc: &mut Document, from: &Document, position: usize, identity: Identity) -> Result<Brought, Refusal> {
        self.next_master();
        let named = self.bring_companions(doc, from, position)?;
        let asked = self.bring_one(doc, from, position, identity)?;
        self.note_names(doc, from, position, asked.id);
        self.finish_bring(doc);
        Ok(with_companions(asked, named))
    }

    /// Brings master `position` of `from` alone: the master of `doc` that is the same, or a copy of it.
    fn bring_one(&mut self, doc: &mut Document, from: &Document, position: usize, identity: Identity) -> Result<Brought, Refusal> {
        let source = from.masters.get(position).ok_or(Refusal::NoSuchMaster)?;
        if let Some(id) = find_same_master(doc, source, identity) {
            return Ok(Brought { id, ..Brought::default() });
        }
        let plan = plan(doc, from, source, self)?;
        if let Some(id) = self.same_as_planned(doc, source, identity, &plan) {
            return Ok(Brought { id, notes: plan.notes, ..Brought::default() });
        }
        self.write(doc, from, plan)
    }

    /// [`Copying::bring`] for a copy a person asks for, and for a pattern a paste must not match: the master is **always added**, and one the target holds already is not matched. The copy keeps its
    /// `BaseID`, and its `UniqueID` is renewed when the target holds one that starts as it does ([`super::unique_id_for`]), as a copy is.
    pub(crate) fn add(&mut self, doc: &mut Document, from: &Document, position: usize) -> Result<Brought, Refusal> {
        self.next_master();
        let named = self.bring_companions(doc, from, position)?;
        let source = from.masters.get(position).ok_or(Refusal::NoSuchMaster)?;
        let plan = plan(doc, from, source, self)?;
        let asked = self.write(doc, from, plan)?;
        self.note_names(doc, from, position, asked.id);
        self.finish_bring(doc);
        Ok(with_companions(asked, named))
    }

    /// The pictures `foreigns`, the foreign data of the shapes of `source`, show, each once; `others` is how many other references to its file the master keeps.
    ///
    /// # Errors
    /// What the master holds that a copy does not bring, and a picture larger than a picture may be.
    pub(super) fn shown(
        &mut self,
        from: &Document,
        source: &Master,
        foreigns: &[Arc<ForeignData>],
        others: usize,
    ) -> Result<Vec<Arc<Media>>, Refusal> {
        if !foreigns.is_empty() {
            self.rows.read(from);
        }
        pictures_shown(&self.rows, source.part_name.as_deref(), foreigns, others)
    }

    /// `shapes`, which show the pictures `shown`, showing pictures of `doc`'s own instead, each picture held once however many masters show it. A picture the document lacks is
    /// charged to what a drawing may hold of pictures, and shares its bytes with the source. The list comes back as it is where it shows none.
    pub(super) fn with_pictures(&mut self, doc: &Document, from: &Document, shapes: ShapeList, shown: &[Arc<Media>]) -> Result<ShapeList, Refusal> {
        if shown.is_empty() {
            return Ok(shapes);
        }
        let pictures = match self.pictures.take() {
            Some(pictures) => pictures,
            None => Pictures::of(doc).map_err(|why| Refusal::Picture(why.message))?,
        };
        let pictures = self.pictures.insert(pictures);
        pictures.bringing(&from.stand_ins);
        let shapes = shapes.iter().map(|shape| pictures.shape(shape, FileTies::TakenOut, 0)).collect::<Result<Vec<_>, _>>();
        Ok(ShapeList::from_vec(shapes.map_err(|why| Refusal::Picture(why.message))?))
    }

    /// Adds the master of `plan` to `doc`, with the PNGs that stand for its pictures.
    fn write(&mut self, doc: &mut Document, from: &Document, mut plan: Plan) -> Result<Brought, Refusal> {
        let shown = std::mem::take(&mut plan.shown);
        self.free_name(doc, &mut plan.master);
        let brought = apply(doc, plan, &mut self.renewed)?;
        if brought.added
            && let Some(at) = doc.masters.len().checked_sub(1)
        {
            self.added.push(at);
        }
        // The style master of a data graphic may hold the name of what arrived.
        style_master::keep_names_apart(doc, brought.id).map_err(|_| Refusal::Limit("cells"))?;
        if shown.iter().any(|media| Original::of_media(media).is_some()) {
            self.draw_stand_ins(doc, from, &shown, brought.id);
        }
        Ok(brought)
    }

    /// The PNG that stands for each SVG or WebP picture of `shown`, which master `id` of `doc` shows: the source's where it has one, else one drawn within
    /// what one paste may draw for all the masters of the copy.
    fn draw_stand_ins(&mut self, doc: &mut Document, from: &Document, shown: &[Arc<Media>], id: u32) {
        let Some(pictures) = &self.pictures else { return };
        for media in shown {
            if let Some(own) = pictures.known(media) {
                doc.stand_ins.take_from(&own, &from.stand_ins, media);
            }
        }
        let budget = self.stand_ins.get_or_insert_with(|| picture_standin::Budget::new(picture_standin::OPEN));
        picture_standin::fill_master(doc, id, budget);
    }

    fn next_master(&mut self) {
        if self.each_anew {
            self.meter.used = 0;
        }
        self.added.clear();
        // The masters of a paste are one source's, so the names they take are one list; a drop's are each its own source's.
        if !self.carried {
            self.used.clear();
        }
    }

    /// Rewrites the formulas of the masters this bring added that name a `UniqueID` it made new or a master it gave another name, and of no other. A paste rewrites the names when
    /// it ends ([`Copying::rename_uses`]).
    fn finish_bring(&mut self, doc: &mut Document) {
        let names = (!self.carried && !self.used.is_empty()).then_some(&self.used);
        let added = std::mem::take(&mut self.added);
        self.every.extend_from_slice(&added);
        if self.renewed.is_empty() && names.is_none() {
            return;
        }
        for at in added {
            if let Some(master) = doc.masters.get_mut(at) {
                renewed::rewrite(master, &self.renewed);
                if let Some(names) = names {
                    renewed::rewrite(master, names);
                }
            }
        }
    }

    /// The `USE()` formulas of the masters a paste added, and of the `shapes` it brings, name the masters the paste gave another name by the name they have. → the shapes.
    pub(crate) fn rename_uses(&mut self, doc: &mut Document, shapes: Vec<Arc<diacraft_doc::Shape>>) -> Vec<Arc<diacraft_doc::Shape>> {
        if self.used.is_empty() {
            return shapes;
        }
        for at in std::mem::take(&mut self.every) {
            if let Some(master) = doc.masters.get_mut(at) {
                renewed::rewrite(master, &self.used);
            }
        }
        let list = ShapeList::from_vec(shapes);
        renewed::rewrite_shapes(&list, &self.used, 1).unwrap_or(list).iter().cloned().collect()
    }

    /// Gives the master about to be added to `doc` its free name, unless the copy keeps names.
    fn free_name(&mut self, doc: &Document, master: &mut Master) {
        if self.keeps_names {
            return;
        }
        if !self.taken.as_ref().is_some_and(|taken| taken.follows(doc)) {
            self.taken = None;
        }
        self.taken.get_or_insert_with(|| TakenNames::for_arrivals(doc)).take(master);
    }

    /// The `ID` of the master of `doc` that is exactly the one of `plan`, where the ids of `source` do not tell. A master that was given another name is the same under it.
    fn same_as_planned(&mut self, doc: &Document, source: &Master, identity: Identity, plan: &Plan) -> Option<u32> {
        // A master that its ids do not tell (it has none, or each is on another master of its file too) is the one of the target that is exactly what
        // would be added, among those that share an id with it, or that have none as it has none and are called the same.
        let unidentified = !(identity.unique_is_unique || identity.base_is_unique);
        if !unidentified || !plan.styles.is_empty() || !plan.colours.is_empty() || !plan.faces.is_empty() {
            return None;
        }
        // Its formulas name the masters that came before it by the names they took.
        let mut wanted = Arc::new(plan.master.clone());
        renewed::rewrite(&mut wanted, &self.used);
        let (unique, base) = (source.unique_id.as_deref(), source.raw.get("BaseID"));
        let pictures = &mut self.pictures;
        let ways: &[bool] = if self.keeps_names { &[false] } else { &[false, true] };
        ways.iter()
            .find_map(|&numbered| {
                doc.masters.iter().find(|m| {
                    let shares = matches!((unique, m.unique_id.as_deref()), (Some(a), Some(b)) if same_guid(a, b))
                        || matches!((base, m.raw.get("BaseID")), (Some(a), Some(b)) if same_guid(a, b))
                        || (unique.is_none()
                            && base.is_none()
                            && m.unique_id.is_none()
                            && m.raw.get("BaseID").is_none()
                            && same_name(&m.name_u, &source.name_u, numbered));
                    shares && same_content(m, &wanted, pictures, numbered)
                })
            })
            .map(|m| m.id)
    }
}

/// `asked`, with what the masters that came before it added and noted.
fn with_companions(mut asked: Brought, mut named: Brought) -> Brought {
    asked.styles_added += named.styles_added;
    asked.colours_added += named.colours_added;
    asked.faces_added += named.faces_added;
    asked.with = named.with;
    named.notes.append(&mut asked.notes);
    asked.notes = named.notes;
    asked
}

/// Whether `held` is the name `wanted`, or with `numbered` a free name a copy of it takes.
fn same_name(held: &Option<Arc<str>>, wanted: &Option<Arc<str>>, numbered: bool) -> bool {
    if numbered { is_copy_name(held.as_deref(), wanted.as_deref()) } else { held == wanted }
}

fn same_content(a: &Master, b: &Master, pictures: &mut Option<Pictures>, numbered: bool) -> bool {
    same_name(&a.name, &b.name, numbered)
        && same_name(&a.name_u, &b.name_u, numbered)
        && a.pattern_flags == b.pattern_flags
        && a.icon == b.icon
        && same_sheet(&a.sheet, &b.sheet)
        && a.connects == b.connects
        && a.raw == b.raw
        && a.passthrough == b.passthrough
        && same_shapes(&a.shapes, &b.shapes, pictures)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/store/bring/copying/tests.rs"]
mod tests;
