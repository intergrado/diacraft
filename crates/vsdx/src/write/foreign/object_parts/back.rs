//! What a shape that comes back needs again: the row of its page or master, and the parts the row leads to.
//!
//! An undo after a save brings back a shape whose document the save took out of the file. The drawing holds the relationship and the parts still, so the save writes them again: the row under the
//! `Id` the shape names, the part with its name, its bytes and its type, and each held part that only it leads to. **A row counts by itself**: a document that stayed for another shape is in the
//! file, and an address outside the package has no part. Of a page or master that is in the file, nothing is given back that no shape names; one that comes back itself has every row it had.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::package::{Care, each_named_id, is_lead};
use diacraft_doc::{Format, Media, Part, RawAttrs, Rel, ShapeList};
use diacraft_opc::name::{fold, resolve};

use super::taken_ids::same_lead;
use crate::let_go::macro_names;
use crate::write::foreign::page_rows::{Carried, Lead, Leads};
use crate::write::trees::parts::{RelRow, relative_target};
use crate::write::{Plan, R, WriteError};

/// The most steps the walk of the shapes of one page or master takes.
const MAX_STEPS: u64 = 60_000_000;

/// What is found once in a save for the objects that come back, when one is first asked for.
#[derive(Default)]
pub(in crate::write) struct Back {
    /// The leads the drawing holds.
    leads: Option<Arc<LeadPlaces>>,
    /// The places of all the rows the drawing holds, by the part each is of, folded.
    rows: Option<Arc<HashMap<String, Vec<usize>>>>,
    /// The parts of the package that the drawing holds, but those of a macro project: the place of each by its folded name.
    parts: Option<Arc<HashMap<String, usize>>>,
    /// The places of the held parts that are known to be in the file: each is compared with the file's once, however many rows lead to it.
    whole: HashSet<usize>,
    /// Whether a lead of the drawing led to a held part that the file lacked, when that was first asked.
    lacking: Option<bool>,
    /// The pictures that shapes show, by the folded name of the part each came from.
    pictures: Option<Arc<HashMap<String, Arc<Media>>>>,
}

/// The place of each lead that a drawing holds, by its part, folded, and then by its `Id` in lower case. The first of an `Id` stands, as the reader takes it.
type LeadPlaces = HashMap<String, HashMap<String, usize>>;

impl Plan<'_> {
    /// Gives the page or master part `part` each row to an object that its shapes `now` name and that it lacks, with the parts the row leads to. `own` is the part the drawing calls the page or
    /// master by, `around` what the elements round its shapes declare, and `base` its shapes as the file has them: a row that a shape of the file names already is the file's to say. → whether a row
    /// was given.
    pub(in crate::write) fn restore_object_rows(
        &mut self,
        part: &str,
        own: Option<&str>,
        around: &[&RawAttrs],
        (base, now): (&ShapeList, &ShapeList),
    ) -> R<bool> {
        let leads = self.held_leads();
        if leads.is_empty() {
            return Ok(false);
        }
        let mut room = MAX_STEPS;
        let mut were: HashSet<(u32, String)> = HashSet::new();
        each_named_id(base, around, Care::Named, &mut room, &mut |shape, id| {
            were.insert((shape.id, id.to_ascii_lowercase()));
        });
        // The leads that the shapes name, each once, in the order met, and whether the shape is in the file with that `Id`.
        let mut wanted: Vec<(usize, bool)> = Vec::new();
        let mut seen: HashSet<usize> = HashSet::new();
        each_named_id(now, around, Care::Named, &mut room, &mut |shape, id| {
            let Some(source) = own.or(shape.rel_source()) else { return };
            let id = id.to_ascii_lowercase();
            if let Some(&at) = leads.get(&fold(source)).and_then(|ids| ids.get(&id))
                && seen.insert(at)
            {
                wanted.push((at, were.contains(&(shape.id, id))));
            }
        });
        if wanted.is_empty() {
            return Ok(false);
        }
        let there: HashMap<String, RelRow> = self.rels_mut(part)?.rows().into_iter().rev().map(|row| (row.id.to_ascii_lowercase(), row)).collect();
        let doc = self.doc;
        let mut rows = Vec::new();
        for (at, was) in wanted {
            let Some(held) = doc.vsdx.as_deref().and_then(|held| held.rels.get(at)) else { continue };
            let Some(asked) = row_in(part, held, None) else { continue };
            if there.get(&held.id.to_ascii_lowercase()).is_some_and(|row| was || same_lead(part, row, &asked)) {
                continue;
            }
            let Some(lead) = self.lead_of(held)? else { continue };
            rows.extend(row_in(part, held, Some(&lead)));
        }
        if rows.is_empty() {
            return Ok(false);
        }
        self.give_rows_to(part, rows)?;
        self.edited = true;
        Ok(true)
    }

    /// Whether the file lacks a held part that a lead of the drawing leads to: a page whose shapes are the file's may lack its row then, when the drawing let the part go and holds it again.
    pub(in crate::write) fn lacks_an_object(&mut self) -> bool {
        if let Some(lacking) = self.new_rows.back.lacking {
            return lacking;
        }
        let (doc, parts) = (self.doc, self.held_parts());
        let leads = doc.vsdx.iter().flat_map(|held| held.rels.iter()).filter(|row| is_lead(&row.kind) && !row.external);
        let mut targets = leads.filter_map(|row| resolve(&row.source, &row.target)).map(|name| fold(&name));
        let lacking = targets.any(|name| parts.contains_key(&name) && !self.alive(&name));
        self.new_rows.back.lacking = Some(lacking);
        lacking
    }

    /// Where the lead `id` that the drawing holds of the part `source` leads, with what it leads to written into the file when the file lacks it.
    pub(in crate::write) fn lead_held(&mut self, source: &str, id: &str) -> R<Option<Lead>> {
        let leads = self.held_leads();
        let Some(&at) = leads.get(&fold(source)).and_then(|ids| ids.get(&id.to_ascii_lowercase())) else { return Ok(None) };
        let doc = self.doc;
        match doc.vsdx.as_deref().and_then(|held| held.rels.get(at)) {
            Some(row) => self.lead_of(row),
            None => Ok(None),
        }
    }

    /// Whether the drawing holds a lead of the part `source`.
    pub(in crate::write) fn holds_leads_of(&mut self, source: &str) -> bool {
        self.held_leads().contains_key(&fold(source))
    }

    /// Whether the drawing holds a row of the part `own`, of any kind.
    pub(in crate::write) fn holds_rows_of(&mut self, own: Option<&str>) -> bool {
        own.is_some_and(|own| self.held_rows().contains_key(&fold(own)))
    }

    /// The `Id`s, in lower case, of the rows that the drawing holds of the part `own`, of any kind.
    pub(in crate::write) fn held_ids_of(&mut self, own: Option<&str>) -> HashSet<String> {
        let Some(own) = own else { return HashSet::new() };
        let (doc, places) = (self.doc, self.held_rows());
        let held = places.get(&fold(own)).into_iter().flatten().filter_map(|at| doc.vsdx.as_deref()?.rels.get(*at));
        held.map(|row| row.id.to_ascii_lowercase()).collect()
    }

    /// Adds to the rows of a page or master that comes back the others that the drawing holds of its part `own`, which no shape names: another program's, which the delete of the page took along.
    pub(in crate::write) fn carry_the_rest(&mut self, own: Option<&str>, carried: &mut Carried) -> R<()> {
        let Some(own) = own else { return Ok(()) };
        let (doc, places) = (self.doc, self.held_rows());
        let mut taken: HashSet<String> = carried.rows.iter().map(|(id, _)| id.to_ascii_lowercase()).collect();
        for row in places.get(&fold(own)).into_iter().flatten().filter_map(|at| doc.vsdx.as_deref()?.rels.get(*at)) {
            if taken.insert(row.id.to_ascii_lowercase())
                && let Some(lead) = self.lead_of(row)?
            {
                carried.rows.push((row.id.to_string(), lead));
            }
        }
        Ok(())
    }

    /// The pictures the shapes of the pages and the masters show, by the folded name of the part each came from.
    pub(super) fn pictures_shown(&mut self) -> Arc<HashMap<String, Arc<Media>>> {
        let doc = self.doc;
        let found = self.new_rows.back.pictures.get_or_insert_with(|| {
            let mut found = HashMap::new();
            let lists = doc.pages.iter().map(|p| &p.shapes).chain(doc.masters.iter().map(|m| &m.shapes));
            // The last list first, and list by list in each: the first picture met this way under a part name is the one kept.
            for (shape, _) in lists.rev().flat_map(|shapes| shapes.walk().list_by_list()) {
                if let Some(media) = shape.foreign.as_ref().and_then(|f| f.picture.as_ref()) {
                    found.entry(fold(&media.part)).or_insert_with(|| Arc::clone(media));
                }
            }
            Arc::new(found)
        });
        Arc::clone(found)
    }

    /// The places of the rows the drawing holds, by the part each is of, folded.
    pub(in crate::write::foreign) fn held_rows(&mut self) -> Arc<HashMap<String, Vec<usize>>> {
        let doc = self.doc;
        let found = self.new_rows.back.rows.get_or_insert_with(|| {
            let mut rows: HashMap<String, Vec<usize>> = HashMap::new();
            for (at, row) in doc.vsdx.iter().flat_map(|held| held.rels.iter()).enumerate() {
                rows.entry(fold(&row.source)).or_default().push(at);
            }
            Arc::new(rows)
        });
        Arc::clone(found)
    }

    fn held_leads(&mut self) -> Arc<LeadPlaces> {
        let doc = self.doc;
        let found = self.new_rows.back.leads.get_or_insert_with(|| {
            let mut leads = LeadPlaces::new();
            for (at, row) in doc.vsdx.iter().flat_map(|held| held.rels.iter()).enumerate().filter(|(_, row)| is_lead(&row.kind)) {
                leads.entry(fold(&row.source)).or_default().entry(row.id.to_ascii_lowercase()).or_insert(at);
            }
            Arc::new(leads)
        });
        Arc::clone(found)
    }

    fn held_parts(&mut self) -> Arc<HashMap<String, usize>> {
        let doc = self.doc;
        let found = self.new_rows.back.parts.get_or_insert_with(|| {
            let macros = macro_names(doc);
            let parts = doc.parts.iter().enumerate().filter(|(_, part)| part.format == Format::Vsdx).map(|(at, part)| (fold(&part.name), at));
            Arc::new(parts.filter(|(name, _)| !macros.contains(name)).collect())
        });
        Arc::clone(found)
    }

    /// Where a row that the drawing holds leads: outside, to a held part, which is written when the file lacks it, to the part of a picture that a shape shows, or to another part the file has.
    /// `None` for a row that leads to nothing there is.
    pub(super) fn lead_of(&mut self, row: &Rel) -> R<Option<Lead>> {
        let lead = |target: String, external: bool| Some(Lead { ty: row.kind.to_string(), target, external });
        if row.external {
            return Ok(lead(row.target.to_string(), true));
        }
        let Some(target) = resolve(&row.source, &row.target) else { return Ok(None) };
        let key = fold(&target);
        if let Some(&at) = self.held_parts().get(&key) {
            self.write_back(at)?;
            return Ok(lead(target, false));
        }
        if let Some(media) = self.pictures_shown().get(&key) {
            return Ok(Leads::picture(self, media)?.and_then(|picture| lead(picture.target, false)));
        }
        Ok(if self.alive(&target) { lead(target, false) } else { None })
    }

    /// Writes the held part at the place `at` when the file lacks it, and each held part that it leads to, through others too, and that the file lacks.
    fn write_back(&mut self, at: usize) -> R<()> {
        let (doc, parts) = (self.doc, self.held_parts());
        // By their places, so that they are written in the order the drawing holds them and a save is the same bytes each time.
        let mut back: BTreeSet<usize> = BTreeSet::new();
        let mut open = vec![at];
        while let Some(at) = open.pop() {
            let Some(part) = doc.parts.get(at).filter(|_| !self.new_rows.back.whole.contains(&at)) else { continue };
            self.new_rows.back.whole.insert(at);
            if self.is_in_the_file(part)? {
                continue;
            }
            back.insert(at);
            let targets = part.rels.iter().filter(|row| !row.external).filter_map(|row| resolve(&part.name, &row.target));
            open.extend(targets.filter_map(|target| parts.get(&fold(&target)).copied()));
        }
        if back.is_empty() {
            return Ok(());
        }
        let names: HashSet<String> = back.iter().filter_map(|at| doc.parts.get(*at)).map(|part| fold(&part.name)).collect();
        let pictures = self.pictures_shown();
        for part in back.iter().filter_map(|at| doc.parts.get(*at)) {
            self.write_held_part(part, &pictures, &names)?;
        }
        Ok(())
    }

    /// Whether the file has the held part `part`. A file that has another part of the name is refused: the shape would show a document that is not its own.
    fn is_in_the_file(&self, part: &Part) -> R<bool> {
        match self.bytes_of(&part.name) {
            None => Ok(false),
            Some(bytes) if bytes == &part.bytes[..] => Ok(true),
            Some(_) => Err(WriteError::Unsupported(
                "an embedded object that came back while the file has another object of its name (save the drawing as a .diacraft drawing, which holds both)",
            )),
        }
    }

    /// Writes one held part from the model's bytes, with the rows that lead somewhere: to a picture the drawing shows, whatever part holds it now, and to a part that is here or comes `back` too.
    fn write_held_part(&mut self, part: &Part, pictures: &HashMap<String, Arc<Media>>, back: &HashSet<String>) -> R<()> {
        self.reserved.insert(fold(&part.name));
        self.set_shared_part(&part.name, Arc::clone(&part.bytes), Some(&part.media_type));
        self.carried_blobs.push((part.name.to_string(), Arc::clone(&part.bytes)));
        for row in part.rels.iter() {
            let mut target = row.target.to_string();
            if !row.external {
                let Some(name) = resolve(&part.name, &row.target) else { continue };
                if let Some(media) = pictures.get(&fold(&name)) {
                    let Some(lead) = Leads::picture(self, media)? else { continue };
                    if fold(&lead.target) != fold(&name) {
                        target = relative_target(&part.name, &lead.target);
                    }
                } else if !self.alive(&name) && !back.contains(&fold(&name)) {
                    continue;
                }
            }
            self.rels_mut(&part.name)?.add_row(&RelRow { id: row.id.to_string(), ty: row.kind.to_string(), target, external: row.external });
        }
        Ok(())
    }
}

/// The row `held` as the part `part` has it, leading where `lead` says, or where it leads in the drawing when that is not told. The target is written as the drawing holds it when the row is of
/// this part and leads there. `None` for a target that names no part.
pub(super) fn row_in(part: &str, held: &Rel, lead: Option<&Lead>) -> Option<RelRow> {
    let mut row = RelRow { id: held.id.to_string(), ty: held.kind.to_string(), target: held.target.to_string(), external: held.external };
    if !held.external {
        let named = resolve(&held.source, &held.target)?;
        let target = lead.map_or(named.as_str(), |lead| lead.target.as_str());
        if fold(&held.source) != fold(part) || fold(target) != fold(&named) {
            row.target = relative_target(part, target);
        }
    }
    Some(row)
}
