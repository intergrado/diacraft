//! The rows of a page or master part to pictures and objects: the row that the last shape naming it takes with it, and the row of a picture an undo needs again.

mod naming;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::package::{Care, is_lead};
use diacraft_doc::{ForeignData, MAX_SHAPE_DEPTH, Media, Shape, ShapeList};
use diacraft_opc::name::{fold, resolve};

use super::page_rows::Leads;
use crate::ns::IMAGE;
use crate::write::from_model::picture_shown::shown;
use crate::write::trees::parts::{RelRow, relative_target};
use crate::write::{Plan, R, WriteError};
use naming::named;

/// What the shapes of a list ask of the row with one `Id`.
#[derive(Default)]
struct Wanted<'a> {
    /// The pictures they show by it, in the order of the shapes, each allocation once.
    pictures: Vec<&'a Arc<Media>>,
    seen: HashSet<usize>,
    /// Whether one of them showed its picture by this `Id` before.
    showed: bool,
}

impl Plan<'_> {
    /// Before `out` replaces the bytes of the page or master part `part`: each row to a picture, an object or a control, or to one outside the package, that the part named and `out` does not name
    /// goes. What it led to is looked at with the other parts that may be loose (`Plan::objects_gone`), which keeps one that something else reaches or the drawing holds or shows. A row that the
    /// part named by a relationship attribute was named; one whose `Id` any attribute of `out` has for its value may be named still, and stays.
    pub(in crate::write) fn drop_unnamed_rows(&mut self, part: &str, out: &[u8]) -> R<()> {
        // An `Id` names the first row that has it, as the reader takes it: another row of the `Id` is named by nothing.
        let mut seen: HashSet<String> = HashSet::new();
        let firsts = self.rels_mut(part)?.rows().into_iter().filter(|r| seen.insert(r.id.clone()));
        let leads: Vec<RelRow> = firsts.filter(|r| is_lead(&r.ty) && (r.external || resolve(part, &r.target).is_some())).collect();
        if leads.is_empty() {
            return Ok(());
        }
        let after = named(part, out, &leads, Care::MayBe)?;
        let mut gone: Vec<&RelRow> = leads.iter().filter(|r| !after.contains(r.id.as_str())).collect();
        if gone.is_empty() {
            return Ok(());
        }
        let Some(held) = self.bytes_of(part) else { return Ok(()) };
        let before = named(part, held, &leads, Care::Named)?;
        gone.retain(|r| before.contains(r.id.as_str()));
        if gone.is_empty() {
            return Ok(());
        }
        let own = self.the_files_own(part);
        gone.retain(|r| !own.contains(&lead_key(part, (&r.id, &r.ty), &r.target, r.external)));
        self.new_rows.loose.extend(gone.iter().filter(|r| !r.external).filter_map(|r| resolve(part, &r.target)));
        self.rels_mut(part)?.remove_first(&gone.iter().map(|r| r.id.as_str()).collect());
        Ok(())
    }

    /// The rows of the part `part` that the drawing holds and has no note of a shape naming when it was read ([`lead_key`]): in doubt they stay. A row to a picture that a shape shows is not held.
    fn the_files_own(&mut self, part: &str) -> HashSet<(String, String, String)> {
        let source = self.called(part).to_owned();
        let (doc, places) = (self.doc, self.held_rows());
        let held = places.get(&fold(&source)).into_iter().flatten().filter_map(|at| doc.vsdx.as_deref()?.rels.get(*at));
        let own = held.filter(|row| !doc.named_leads.holds(&source, &row.id));
        own.map(|row| lead_key(&row.source, (&row.id, &row.kind), &row.target, row.external)).collect()
    }

    /// The name that the drawing has for the part `part` of the file: the part of the page or the master with the `ID` of the one that is in it.
    fn called<'s>(&'s self, part: &'s str) -> &'s str {
        let is_it = |name: &Option<Arc<str>>| name.as_deref().is_some_and(|name| fold(name) == fold(part));
        let page = self.base.pages.iter().find(|page| is_it(&page.part_name)).and_then(|page| self.doc.page(page.id)?.part_name.as_deref());
        let master =
            || self.base.masters.iter().find(|master| is_it(&master.part_name)).and_then(|master| self.doc.master(master.id)?.part_name.as_deref());
        page.or_else(master).unwrap_or(part)
    }

    /// The rows that the shapes of `now` name and the part `part` has no longer, or whose row does not reach the picture the shape shows: a picture without one gets
    /// a row of its own, under its shape's `Id` when the part has no row with it, else under a free `Id`, and a shape whose row takes another `Id` is given it in
    /// the shapes returned. A shape that showed the same picture by the same `Id` in `base` keeps the row that the file has; a row that reaches something else
    /// stays. → whether a row was made, and the shapes when one names another `Id`.
    pub(in crate::write) fn restore_picture_rows(&mut self, part: &str, base: &ShapeList, now: &ShapeList) -> R<(bool, Option<ShapeList>)> {
        let wanted = wanted_pictures(base, now);
        if wanted.is_empty() {
            return Ok((false, None));
        }
        // Of two rows with one `Id` the first stands, as the reader takes it: the rows are met from the last.
        let rows: HashMap<String, RelRow> = self.rels_mut(part)?.rows().into_iter().rev().map(|r| (r.id.clone(), r)).collect();
        let mut made = false;
        let mut restored: HashSet<String> = HashSet::new();
        // A row the part has no longer takes the shape's `Id` first, so that a free number chosen later takes none of those `Id`s.
        for (id, Wanted { pictures, .. }) in &wanted {
            if rows.contains_key(*id) {
                continue;
            }
            let Some(first) = pictures.first() else { continue };
            let Some(lead) = Leads::picture(self, first)? else { continue };
            self.rels_mut(part)?.add(id, IMAGE, &relative_target(part, &lead.target));
            made = true;
            restored.insert((*id).to_owned());
        }
        // Each picture whose row does not reach it gets a row of its own under a free number; the shape written names it.
        let doc = self.doc;
        let mut given: HashMap<(String, usize), String> = HashMap::new();
        for (id, Wanted { pictures, showed, .. }) in &wanted {
            let existing = rows.get(*id);
            if existing.is_none() {
                if !restored.contains(*id) {
                    continue;
                }
            } else if *showed {
                continue;
            }
            for (at, media) in pictures.iter().enumerate() {
                if existing.is_none() && at == 0 {
                    continue;
                }
                if let Some(row) = existing {
                    let reaches = resolve(part, &row.target)
                        .and_then(|target| self.bytes_of(&target))
                        .is_some_and(|held| held == &media.bytes[..] || held == &shown(doc, media).bytes[..]);
                    if reaches {
                        continue;
                    }
                }
                let Some(lead) = Leads::picture(self, media)? else { continue };
                let new_id = self.rels_mut(part)?.next_id();
                if new_id.is_empty() {
                    return Err(WriteError::Limit("no relationship id was left for a picture"));
                }
                self.rels_mut(part)?.add(&new_id, IMAGE, &relative_target(part, &lead.target));
                given.insert(((*id).to_owned(), Arc::as_ptr(media).addr()), new_id);
                made = true;
            }
        }
        if given.is_empty() {
            return Ok((made, None));
        }
        Ok((made, relettered(now, &given, 0)?))
    }
}

/// `now` with each shape whose picture is given another `Id` naming it; `None` when no shape changed.
fn relettered(now: &ShapeList, ids: &HashMap<(String, usize), String>, depth: usize) -> R<Option<ShapeList>> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(WriteError::Limit("a group is nested deeper than a drawing may hold"));
    }
    let mut out: Vec<Arc<Shape>> = Vec::with_capacity(now.len());
    let mut changed = false;
    for shape in now.iter() {
        let mut own: Option<Shape> = None;
        if let Some(foreign) = &shape.foreign
            && let (Some(rel_id), Some(media)) = (foreign.rel_id.as_deref(), foreign.picture.as_ref())
            && let Some(id) = ids.get(&(rel_id.to_owned(), Arc::as_ptr(media).addr()))
            && id != rel_id
        {
            let mut data = ForeignData::clone(foreign);
            data.rel_id = Some(Arc::from(id.as_str()));
            let mut copy = Shape::clone(shape);
            copy.foreign = Some(Arc::new(data));
            own = Some(copy);
        }
        if !shape.children.is_empty()
            && let Some(members) = relettered(&shape.children, ids, depth.saturating_add(1))?
        {
            own.get_or_insert_with(|| Shape::clone(shape)).children = members;
        }
        match own {
            Some(own) => {
                changed = true;
                out.push(Arc::new(own));
            }
            None => out.push(Arc::clone(shape)),
        }
    }
    Ok(changed.then(|| ShapeList::from_vec(out)))
}

/// The pictures the shapes of `now` show, by the `Id` of the row each names.
fn wanted_pictures<'a>(base: &'a ShapeList, now: &'a ShapeList) -> BTreeMap<&'a str, Wanted<'a>> {
    let before: HashMap<u32, (&str, &Arc<Media>)> = base.walk().filter_map(|(shape, _)| Some((shape.id, shown_by(shape)?))).collect();
    let mut wanted: BTreeMap<&str, Wanted<'_>> = BTreeMap::new();
    for (shape, _) in now.walk() {
        let Some((id, media)) = shown_by(shape) else { continue };
        let entry = wanted.entry(id).or_default();
        entry.showed |= before.get(&shape.id).is_some_and(|&(was_id, was)| was_id == id && was.bytes == media.bytes);
        if entry.seen.insert(Arc::as_ptr(media).addr()) {
            entry.pictures.push(media);
        }
    }
    wanted
}

/// The `Id` and the picture of a shape that shows a picture through a row: not an embedded object.
fn shown_by(shape: &Shape) -> Option<(&str, &Arc<Media>)> {
    let foreign = shape.foreign.as_ref().filter(|f| !matches!(f.attr("ForeignType"), Some("Object" | "Ink")))?;
    Some((foreign.rel_id.as_deref()?, foreign.picture.as_ref()?))
}

/// What tells the row `id`, of the type `ty`, of the part `source` from the others: its `Id`, its type and where it leads, as a package compares them.
fn lead_key(source: &str, (id, ty): (&str, &str), target: &str, external: bool) -> (String, String, String) {
    let leads_to = if external { target.to_owned() } else { resolve(source, target).map(|name| fold(&name)).unwrap_or_default() };
    (id.to_ascii_lowercase(), ty.to_owned(), leads_to)
}
