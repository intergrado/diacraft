//! The objects of a copy on their way to another drawing: the document of each embedded one that the copy holds, and the address of each linked object and picture, as a fragment of the shapes format
//! carries them (`diacraft_native::fragment`).
//!
//! A control stays behind, and its shape shows the picture: its bytes are another program's code. So does an object whose document the drawing lacks.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Part, RawAttrs, Rel, Shape, VsdxHeld};
use diacraft_native::fragment::{MAX_BYTES, OBJECTS_FOLDER, OBJECTS_SOURCE, is_document, is_object_name, is_object_row};
use diacraft_opc::name::{fold, resolve};

use super::super::{Entry, each_shape};
use super::{HeldObjects, Key, key};
use crate::draw::Problem;

/// The most characters of the extension that a document keeps when it is given another name.
const MAX_EXTENSION: usize = 8;

/// The objects that go to another drawing with a copy, or come with one.
#[derive(Default)]
pub(in crate::draw::copy::clipboard) struct Crossing {
    /// The part of the page that the shapes were on, which their `Id`s belong to; for one with none, each shape says it.
    page_part: Option<Arc<str>>,
    /// The `Id` that each relationship has in the fragment.
    ids: HashMap<Key, Arc<str>>,
    rows: Vec<Rel>,
    parts: Vec<Arc<Part>>,
}

impl Crossing {
    /// What the shapes of `entries` take of `objects`, those of their copy.
    pub(in crate::draw::copy::clipboard) fn of(objects: &HeldObjects, entries: &[Entry]) -> Result<Crossing, Problem> {
        let mut out = Crossing { page_part: objects.page_part.clone(), ..Crossing::default() };
        if objects.rows.is_empty() {
            return Ok(out);
        }
        let rows: HashMap<Key, &Rel> = objects.rows.iter().map(|row| (key(&row.source, &row.id), row)).collect();
        let documents: HashMap<String, &Arc<Part>> =
            objects.parts.iter().filter(|part| is_document(part)).map(|part| (fold(&part.name), part)).collect();
        let mut names: HashMap<String, Arc<str>> = HashMap::new();
        for entry in entries {
            each_shape(&entry.shape, |shape| {
                let Some(asked) = out.asked(shape).filter(|asked| !out.ids.contains_key(asked)) else { return Ok(()) };
                let Some(row) = rows.get(&asked).filter(|row| is_object_row(row)) else { return Ok(()) };
                let target = if row.external {
                    Arc::clone(&row.target)
                } else {
                    let Some(part) = resolve(&row.source, &row.target).and_then(|name| documents.get(&fold(&name)).copied()) else { return Ok(()) };
                    match names.get(&fold(&part.name)) {
                        Some(name) => Arc::clone(name),
                        None => {
                            let name = out.name_for(part);
                            names.insert(fold(&part.name), Arc::clone(&name));
                            let alone = Part { name: Arc::clone(&name), manifest: RawAttrs::new(), rels: Arc::new(Vec::new()), ..Part::clone(part) };
                            out.parts.push(Arc::new(alone));
                            name
                        }
                    }
                };
                let id: Arc<str> = Arc::from(format!("rId{}", out.rows.len().saturating_add(1)));
                out.ids.insert(asked, Arc::clone(&id));
                out.rows.push(Rel { source: Arc::from(OBJECTS_SOURCE), id, target, ..Rel::clone(row) });
                Ok(())
            })?;
        }
        Ok(out)
    }

    /// What came with the fragment that `document` is of, which keeps none of it.
    pub(in crate::draw::copy::clipboard) fn taken_from(document: &mut Document) -> Crossing {
        let rows = document.vsdx.take().map(|held| held.rels.clone()).unwrap_or_default();
        let parts = std::mem::take(&mut document.parts).iter().cloned().collect();
        let ids = rows.iter().map(|row| (key(&row.source, &row.id), Arc::clone(&row.id))).collect();
        Crossing { page_part: None, ids, rows, parts }
    }

    /// Whether the documents are more than a fragment holds, whatever else it holds.
    pub(in crate::draw::copy::clipboard) fn is_too_large(&self) -> bool {
        self.parts.iter().fold(0_usize, |sum, part| sum.saturating_add(part.bytes.len())) > MAX_BYTES
    }

    pub(in crate::draw::copy::clipboard) fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Puts the documents and the relationships into the document of a fragment.
    pub(in crate::draw::copy::clipboard) fn put_into(&self, document: &mut Document) {
        if self.is_empty() {
            return;
        }
        document.parts = self.parts.iter().cloned().collect();
        document.vsdx = Some(Arc::new(VsdxHeld { rels: self.rows.clone(), ..VsdxHeld::default() }));
    }

    /// The `Id` of [`OBJECTS_SOURCE`] by which `shape` names what it shows in the fragment; `None` for a shape that shows its picture there.
    pub(in crate::draw::copy::clipboard) fn id_of(&self, shape: &Shape) -> Option<Arc<str>> {
        self.ids.get(&self.asked(shape)?).cloned()
    }

    /// The objects as those of a copy of this drawing's: their shapes say [`OBJECTS_SOURCE`].
    pub(in crate::draw::copy::clipboard) fn into_objects(self) -> HeldObjects {
        HeldObjects { page_part: None, rows: self.rows, parts: self.parts }
    }

    /// The relationship that `shape` itself needs: that of an object, or of a picture that the drawing does not hold.
    fn asked(&self, shape: &Shape) -> Option<Key> {
        let data: &ForeignData = shape.foreign.as_deref()?;
        let id = data.rel_id.as_deref().filter(|_| !data.is_control() && (data.is_object() || data.picture.is_none()))?;
        Some(key(self.page_part.as_deref().or(shape.rel_source())?, id))
    }

    /// The name of the document `part` in the fragment: its own when a fragment takes it and no other has it.
    fn name_for(&self, part: &Part) -> Arc<str> {
        let taken: HashSet<String> = self.parts.iter().map(|part| fold(&part.name)).collect();
        if is_object_name(&part.name) && !taken.contains(&fold(&part.name)) {
            return Arc::clone(&part.name);
        }
        let plain = |end: &&str| !end.is_empty() && end.len() <= MAX_EXTENSION && end.bytes().all(|byte| byte.is_ascii_alphanumeric());
        let extension = part.name.rsplit_once('.').map(|(_, end)| end).filter(plain).unwrap_or("bin");
        let mut names = (1_usize..).map(|n| format!("{OBJECTS_FOLDER}oleObject{n}.{extension}"));
        Arc::from(names.find(|name| !taken.contains(&fold(name))).unwrap_or_default())
    }
}
