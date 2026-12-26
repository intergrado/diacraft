//! The objects of a copy from another drawing as this one takes them: a document that it holds already with the same picture is its own, and each other one leads to the picture that stands for it.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Format, MAX_SHAPE_DEPTH, Media, Part, PartRole, Rel, Shape, ShapeList};
use diacraft_opc::name::{fold, resolve};

use super::super::{Entry, PasteRoute, clean};
use super::{Crossing, HeldObjects, free_name};
use crate::draw::{Problem, pictures};

/// The type of the relationship from a document to the picture that stands for it.
const IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
/// The folder of the pictures of a package.
const PICTURES: &str = "/visio/media/"; // brand-ok: a part name the format defines

/// The notes of a paste that brought the document of an object, or several, from another drawing: the person sees a picture, and the drawing holds all of the document from now on.
pub const BROUGHT_WHOLE_DOCUMENTS: [&str; 2] = [
    "the copied object brought its whole document along, not only its picture",
    "the copied objects brought their whole documents along, not only their pictures",
];

/// The pictures that stand for the documents that come, under names that a package keeps.
struct Previews {
    /// The pictures of the drawing that have such a name.
    held: Vec<Arc<Media>>,
    /// The names of the drawing's pictures and parts, folded.
    names: HashSet<String>,
    /// The picture given for each picture of the copy, by its allocation.
    given: HashMap<usize, Arc<Media>>,
    /// The part of the picture of each document, by the document's name.
    of: HashMap<Arc<str>, Arc<str>>,
}

impl Previews {
    fn of(doc: &Document) -> Result<Previews, Problem> {
        let held = pictures::distinct(doc)?;
        let parts = doc.parts.iter().filter(|part| part.format == Format::Vsdx).map(|part| fold(&part.name));
        let names = held.iter().map(|media| fold(&media.part)).chain(parts).collect();
        let held = held.into_iter().filter(|media| media.part.starts_with('/')).collect();
        Ok(Previews { held, names, given: HashMap::new(), of: HashMap::new() })
    }

    /// `media` under a name that a package keeps: it is so already, or the drawing holds the same picture under one, or it is given one.
    fn named(&mut self, media: &Arc<Media>) -> Arc<Media> {
        if media.part.starts_with('/') {
            return Arc::clone(media);
        }
        let at = Arc::as_ptr(media) as usize;
        if let Some(given) = self.given.get(&at) {
            return Arc::clone(given);
        }
        let same = self.held.iter().find(|held| held.content_type == media.content_type && held.bytes == media.bytes).map(Arc::clone);
        let given = same.unwrap_or_else(|| {
            let extension = pictures::extension_of(media);
            let mut names = (1_usize..).map(|n| format!("{PICTURES}image{n}.{extension}"));
            let part = names.find(|name| !self.names.contains(&fold(name))).unwrap_or_default();
            self.names.insert(fold(&part));
            let made = Arc::new(Media { part: Arc::from(part), content_type: Arc::clone(&media.content_type), bytes: Arc::clone(&media.bytes) });
            self.held.push(Arc::clone(&made));
            made
        });
        self.given.insert(at, Arc::clone(&given));
        given
    }

    /// Whether the document `held` of the drawing leads to `picture`, the part of the one that stands for the same document in the copy, or to one of the same bytes. A shape shows the picture that its
    /// document leads to once the file is opened again. A copy with no picture takes any.
    fn stands_for(&self, held: &Part, picture: Option<&Arc<str>>) -> bool {
        let Some(wanted) = picture.map(|name| fold(name)) else { return true };
        let bytes_of = |name: &str| self.held.iter().find(|media| fold(&media.part) == name).map(|media| &media.bytes);
        let image = held.rels.iter().find(|row| !row.external && row.kind.ends_with("/image"));
        let own = image.and_then(|row| resolve(&row.source, &row.target)).map(|name| fold(&name));
        own.is_some_and(|own| own == wanted || bytes_of(&own).is_some_and(|bytes| bytes_of(&wanted) == Some(bytes)))
    }

    /// `shape` and its members, each that names one of `documents` by its `Id` showing its picture under a name that a package keeps; `None` when nothing of it changes.
    fn shape(&mut self, shape: &Arc<Shape>, documents: &HashMap<Arc<str>, Arc<str>>, depth: usize) -> Result<Option<Arc<Shape>>, Problem> {
        if depth >= MAX_SHAPE_DEPTH {
            return Err(Problem::failed("shapes are nested too deeply"));
        }
        let mut changed: Option<Shape> = None;
        if let Some(data) = &shape.foreign
            && let Some(document) = data.rel_id.as_ref().and_then(|id| documents.get(id))
            && let Some(media) = &data.picture
        {
            let given = self.named(media);
            self.of.entry(Arc::clone(document)).or_insert_with(|| Arc::clone(&given.part));
            if !Arc::ptr_eq(&given, media) {
                let data = ForeignData { picture: Some(given), ..ForeignData::clone(data) };
                changed.get_or_insert_with(|| (**shape).clone()).foreign = Some(Arc::new(data));
            }
        }
        let members: Vec<Option<Arc<Shape>>> =
            shape.children.iter().map(|member| self.shape(member, documents, depth.saturating_add(1))).collect::<Result<_, _>>()?;
        if members.iter().any(Option::is_some) {
            let members = shape.children.iter().zip(members).map(|(was, now)| now.unwrap_or_else(|| Arc::clone(was)));
            changed.get_or_insert_with(|| (**shape).clone()).children = ShapeList::from_vec(members.collect());
        }
        Ok(changed.map(Arc::new))
    }
}

impl HeldObjects {
    /// What a paste of these objects, which came from another drawing, says of their documents, once for all of them; `None` when none has one.
    pub(in crate::draw::copy::clipboard) fn whole_documents_note(&self) -> Option<String> {
        let documents: HashSet<&str> = self.rows.iter().filter(|row| !row.external).map(|row| &*row.target).collect();
        let [one, several] = BROUGHT_WHOLE_DOCUMENTS;
        match documents.len() {
            0 => None,
            1 => Some(one.to_owned()),
            _ => Some(several.to_owned()),
        }
    }

    /// These objects, which came with `entries` from another drawing, as `doc` takes them. The shapes show the drawing's pictures already. The shapes that a master is made of take the pictures alone.
    pub(in crate::draw::copy::clipboard) fn arriving(
        &self,
        doc: &Document,
        entries: &mut [Entry],
        route: PasteRoute,
    ) -> Result<HeldObjects, Problem> {
        if self.rows.is_empty() {
            return Ok(HeldObjects::default());
        }
        if route == PasteRoute::Master {
            for entry in entries {
                entry.shape = clean::page_shape(&entry.shape, None, &Crossing::default())?;
            }
            return Ok(HeldObjects::default());
        }
        let documents: HashMap<Arc<str>, Arc<str>> =
            self.rows.iter().filter(|row| !row.external).map(|row| (Arc::clone(&row.id), Arc::clone(&row.target))).collect();
        let mut previews = Previews::of(doc)?;
        for entry in entries {
            if let Some(shape) = previews.shape(&entry.shape, &documents, 0)? {
                entry.shape = shape;
            }
        }
        let own = |part: &Part| {
            let picture = previews.of.get(&part.name);
            let alike = |held: &&Arc<Part>| {
                let same = held.format == Format::Vsdx && held.role == PartRole::Embedding && held.media_type == part.media_type;
                same && held.bytes == part.bytes && previews.stands_for(held, picture)
            };
            doc.parts.iter().find(alike).map(|held| Arc::clone(&held.name))
        };
        let there: HashSet<String> = doc.parts.iter().filter(|part| part.format == Format::Vsdx).map(|part| fold(&part.name)).collect();
        let mut names: HashSet<String> = there.iter().cloned().chain(self.parts.iter().map(|part| fold(&part.name))).collect();
        let mut known: HashMap<Arc<str>, Arc<str>> = HashMap::new();
        let mut parts = Vec::with_capacity(self.parts.len());
        for part in &self.parts {
            if let Some(name) = own(part) {
                known.insert(Arc::clone(&part.name), name);
                continue;
            }
            // A part of that name is another document, or the same one with another picture.
            let free = there.contains(&fold(&part.name)).then(|| free_name(&part.name, &mut names)).flatten();
            let name: Arc<str> = free.map_or_else(|| Arc::clone(&part.name), Arc::from);
            known.insert(Arc::clone(&part.name), Arc::clone(&name));
            let row = previews.of.get(&part.name).map(|picture| Rel {
                source: Arc::clone(&name),
                id: Arc::from("rId1"),
                kind: Arc::from(IMAGE),
                target: Arc::clone(picture),
                external: false,
            });
            parts.push(Arc::new(Part { name, rels: Arc::new(row.into_iter().collect()), ..Part::clone(part) }));
        }
        let led = |row: &Rel| Rel { target: known.get(&row.target).map_or_else(|| Arc::clone(&row.target), Arc::clone), ..row.clone() };
        Ok(HeldObjects { page_part: None, rows: self.rows.iter().map(led).collect(), parts })
    }
}
