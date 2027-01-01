//! The object frames of an `.odg` whose object the package being saved into holds already.
//!
//! A `.vsdx` drawing saved as `.odg` and opened again holds object frames, each beside the `ForeignData` of the shape as the `.vsdx` file said it, so a `Rel` is no sign that a package holds
//! the object. It does when the package being saved into really has a row of that `Id`, of the type `oleObject`, in the part of the shape's page, and the part that row names. Such a frame is
//! not written again, its markup and its entry are left out of what rides (as for a frame written in this save), and its embedding is not taken out with the ones the drawing let go.
//!
//! **A frame that names no row may be the file's too** (`unnamed.rs`): an undo gives back the drawing as it was before the save that wrote the object, and a save into the file leaves the drawing
//! as it is. The file then says for that frame what it says already ([`HeldFrames::said`]).

mod unnamed;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Format, MAX_SHAPE_DEPTH, Page, Part, PartRole, Rel, Shape, ShapeType};
use diacraft_opc::name::{fold, resolve};

use unnamed::InTheFile;

use super::objects::{MadeEmbedding, entry_of, object_element};
use crate::carry::Natively;
use crate::write::Plan;
use crate::write::trees::parts::RelRow;

/// The frames of a drawing whose object the package holds.
#[derive(Clone, Default)]
pub(in crate::write) struct HeldFrames {
    /// The shapes, by allocation.
    pub shapes: HashSet<usize>,
    /// The entries their markup names (the object's file as the `.odg` holds it), by allocation.
    pub parts: HashSet<usize>,
    /// The embeddings that hold their objects, by folded name.
    pub embeddings: HashSet<String>,
    /// What the file says of those that name no row themselves.
    pub said: Arc<Said>,
}

/// An object frame of the drawing that is looked for in a package.
struct Asked<'a> {
    page: &'a Page,
    /// The name of the page's part.
    part: &'a str,
    shape: &'a Shape,
    /// The `Id` of the row that it names.
    id: Option<&'a str>,
    /// The entry that its markup names, when the drawing holds it.
    entry: Option<&'a Arc<Part>>,
}

/// The embedding of a package that holds the object of a frame.
struct Found {
    name: String,
    /// What the file says of a frame that names no row itself.
    said: Option<Arc<ForeignData>>,
}

/// What the file says of frames of the drawing, by the allocation of the shape.
pub(in crate::write) type Said = HashMap<usize, Arc<ForeignData>>;

impl HeldFrames {
    /// The frames of `pages` (each with the name of its part) that lead, by `lead`, to an embedding the package holds.
    fn of(doc: &Document, pages: &[(&Page, &str)], mut lead: impl FnMut(&Asked<'_>) -> Option<Found>) -> HeldFrames {
        let (mut out, mut said) = (HeldFrames::default(), Said::new());
        let mut index: Option<HashMap<&str, &Arc<Part>>> = None;
        for &(page, part) in pages {
            for (shape, _) in page.shapes.walk().to_depth(MAX_SHAPE_DEPTH) {
                let Some(foreign) = shape.foreign.as_ref() else { continue };
                if shape.kind != ShapeType::Foreign || shape.ext.get().is_none() {
                    continue;
                }
                let Some(element) = object_element(shape) else { continue };
                let entry = element.attrs.get("xlink:href").and_then(|href| {
                    let index = index.get_or_insert_with(|| doc.parts.iter().filter(|p| p.format == Format::Odf).map(|p| (&*p.name, p)).collect());
                    entry_of(index, href)
                });
                let Some(found) = lead(&Asked { page, part, shape, id: foreign.rel_id.as_deref(), entry }) else { continue };
                let shape = Arc::as_ptr(shape).addr();
                out.shapes.insert(shape);
                out.embeddings.insert(fold(&found.name));
                out.parts.extend(entry.map(|p| Arc::as_ptr(p).addr()));
                said.extend(found.said.map(|says| (shape, says)));
            }
        }
        out.said = Arc::new(said);
        out
    }

    /// The frames whose object the model's own VSDX data holds: a row it keeps for the shape's page, to an embedding it holds. For a writer that makes the package from the model.
    pub(in crate::write) fn in_model(doc: &Document) -> HeldFrames {
        let embeddings: HashSet<String> =
            doc.parts.iter().filter(|p| p.format == Format::Vsdx && p.role == PartRole::Embedding).map(|p| fold(&p.name)).collect();
        let Some(held) = doc.vsdx.as_deref().filter(|_| !embeddings.is_empty()) else { return HeldFrames::default() };
        let rows: HashMap<(String, String), &Rel> = held
            .rels
            .iter()
            .filter(|r| !r.external && r.kind.ends_with("/oleObject"))
            .map(|r| ((fold(&r.source), r.id.to_ascii_lowercase()), r))
            .collect();
        let pages: Vec<(&Page, &str)> = doc.pages.iter().filter_map(|p| p.part_name.as_deref().map(|part| (&**p, part))).collect();
        HeldFrames::of(doc, &pages, |asked| {
            let row = rows.get(&(fold(asked.part), asked.id?.to_ascii_lowercase()))?;
            let name = resolve(&row.source, &row.target).filter(|target| embeddings.contains(&fold(target)))?;
            Some(Found { name, said: None })
        })
    }

    /// What the carrier leaves out for these frames.
    pub(super) fn natively(&self) -> Natively {
        Natively { parts: self.parts.clone(), shapes: self.shapes.clone(), ..Natively::default() }
    }
}

impl Plan<'_> {
    /// The frames of the drawing whose object the file being saved into holds, found once: the rows and the parts are the file's, as it was read.
    pub(in crate::write) fn held_frames(&mut self) -> HeldFrames {
        if let Some(held) = &self.new_rows.held {
            return held.clone();
        }
        let doc = self.doc;
        let pages: Vec<(&Page, String)> = doc.pages.iter().filter_map(|p| self.page_part.get(&p.id).map(|part| (&**p, part.clone()))).collect();
        let pages: Vec<(&Page, &str)> = pages.iter().map(|(page, part)| (*page, part.as_str())).collect();
        let mut file = InTheFile::new(self.base);
        let held = HeldFrames::of(doc, &pages, |asked| {
            let said = if asked.id.is_none() { Some(file.said_of(doc, asked.page.id, asked.shape)?) } else { None };
            let id = asked.id.or_else(|| said.and_then(|said| said.rel_id.as_deref()))?;
            let row = self.file_row(asked.part, id)?;
            if row.mode == diacraft_opc::TargetMode::External || !row.ty.ends_with("/oleObject") {
                return None;
            }
            let name = row.target.filter(|target| self.alive(target))?;
            // An entry that holds something else than the embedding does is another object, which is written.
            if said.is_some() && asked.entry.is_some_and(|entry| self.bytes_of(&name) != Some(&entry.bytes[..])) {
                return None;
            }
            Some(Found { name, said: said.cloned() })
        });
        self.new_rows.held = Some(held.clone());
        held
    }

    /// What the file says of the frames whose object it holds and that name no row themselves.
    pub(super) fn said_by_the_file(&mut self) -> Arc<Said> {
        match &self.new_rows.held {
            Some(held) => Arc::clone(&held.said),
            None => self.held_frames().said,
        }
    }

    /// What the carrier leaves out, by what this save wrote and by the frames whose object the file holds.
    pub(in crate::write) fn natively(&mut self) -> Natively {
        let held = self.held_frames();
        match &self.new_rows.objects.emb {
            Some(emb) => emb.natively(&self.new_rows.objects.written),
            None => held.natively(),
        }
    }

    /// The embeddings of the baseline that hold the objects of the frames left as they are, and that the drawing does not hold itself: the file holds them, so the next baseline does too.
    pub(in crate::write) fn held_embeddings(&mut self) -> Vec<MadeEmbedding> {
        let held = self.held_frames();
        if held.embeddings.is_empty() {
            return Vec::new();
        }
        let mine: HashSet<String> = self.doc.parts.iter().map(|p| fold(&p.name)).collect();
        let rows = |part: &Part| {
            part.rels
                .iter()
                .map(|r| RelRow { id: r.id.to_string(), ty: r.kind.to_string(), target: r.target.to_string(), external: r.external })
                .collect()
        };
        let kept = self.base.parts.iter().filter(|p| {
            let key = fold(&p.name);
            held.embeddings.contains(&key) && !mine.contains(&key)
        });
        kept.map(|p| MadeEmbedding { name: p.name.to_string(), bytes: Arc::clone(&p.bytes), rows: rows(p) }).collect()
    }
}
