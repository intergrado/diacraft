//! **The objects that the shapes of a fragment show**: the documents of embedded ones as held parts, and the addresses of linked ones, each reached by a relationship that a shape names.
//! They come from another program's clipboard, so nothing of them is taken on trust: a document has a name in the folder of embedded objects and no relationship of its own, and nothing of a macro
//! project, no control and no other kind of part is one. The bytes are never opened. The picture that stands for an object is the shape's own.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Format, MAX_SHAPE_DEPTH, Part, PartRole, Rel, Shape, ShapeList, is_macro_part};

use super::FragmentError;

/// The part that the relationships of a fragment are of, as its shapes say it (`rel-source`). No page has it.
pub const OBJECTS_SOURCE: &str = "/clipboard/page.xml";
/// The folder that the documents of a fragment are named in.
pub const OBJECTS_FOLDER: &str = "/visio/embeddings/"; // brand-ok: a part name the format defines
/// The most bytes of the address of a linked object or picture.
pub const MAX_ADDRESS_BYTES: usize = 8_192;

/// The most bytes of the name of a document, of the type of a part and of a relationship, and of an `Id`.
const MAX_NAME_BYTES: usize = 200;

/// The ends of the types of a relationship to an embedded or a linked object, and to a linked picture.
const OBJECT_KINDS: [&str; 2] = ["/oleObject", "/package"];
const PICTURE_KIND: &str = "/image";

const DAMAGED: FragmentError = FragmentError::Damaged("what they say of their objects is not as the format says");

/// Whether `name` can be the name of a document of a fragment: one plain file name in [`OBJECTS_FOLDER`], and none of a macro project.
pub fn is_object_name(name: &str) -> bool {
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
    let file = name.strip_prefix(OBJECTS_FOLDER).unwrap_or_default();
    name.len() <= MAX_NAME_BYTES && !file.is_empty() && !file.starts_with('.') && !file.ends_with('.') && file.chars().all(plain)
}

/// Whether a fragment takes `row`, whatever part it is of: a relationship to a document, or to the address of a linked object or picture. A control is none of them.
pub fn is_object_row(row: &Rel) -> bool {
    let is_object = OBJECT_KINDS.iter().any(|end| row.kind.ends_with(end));
    let known = is_object || (row.external && row.kind.ends_with(PICTURE_KIND));
    let plain = |text: &str, most: usize| !text.is_empty() && text.len() <= most && !text.chars().any(char::is_control);
    known && plain(&row.kind, MAX_NAME_BYTES) && plain(&row.id, MAX_NAME_BYTES) && plain(&row.target, MAX_ADDRESS_BYTES)
}

/// Whether a fragment takes `part`, whatever its name: a document of a VSDX package that is of no macro project.
pub fn is_document(part: &Part) -> bool {
    let kind = part.media_type.to_ascii_lowercase();
    part.format == Format::Vsdx
        && part.role == PartRole::Embedding
        && !is_macro_part(part)
        && !kind.is_empty()
        && kind.len() <= MAX_NAME_BYTES
        && kind.chars().all(|c| c.is_ascii_graphic() || c == ' ')
        && !kind.contains("vbaproject")
}

/// Whether the document of a fragment holds objects, once what it says of them is checked: each relationship is named by a shape of the page and leads to a document that is there or to an address,
/// and each document is led to.
pub(super) fn checked(doc: &Document) -> Result<bool, FragmentError> {
    let held = doc.vsdx.as_deref();
    if held.is_some_and(|held| !held.holds_relationships_alone()) {
        return Err(FragmentError::Unknown("content that a selection of shapes does not have"));
    }
    let rows = held.map_or(&[][..], |held| held.rels.as_slice());
    if rows.is_empty() && doc.parts.is_empty() {
        return Ok(false);
    }
    let mut documents: HashSet<String> = HashSet::with_capacity(doc.parts.len());
    for part in doc.parts.iter() {
        if !is_document(part) {
            return Err(FragmentError::Unknown("content that a selection of shapes does not have"));
        }
        if !is_object_name(&part.name) || !part.rels.is_empty() || !part.manifest.is_empty() || !documents.insert(part.name.to_ascii_lowercase()) {
            return Err(DAMAGED);
        }
    }
    let named = named(doc);
    let (mut ids, mut led): (HashSet<String>, HashSet<String>) = (HashSet::with_capacity(rows.len()), HashSet::with_capacity(documents.len()));
    for row in rows {
        let target = row.target.to_ascii_lowercase();
        let leads = row.external || documents.contains(&target);
        if !is_object_row(row) || &*row.source != OBJECTS_SOURCE || !named.contains(&*row.id) || !leads || !ids.insert(row.id.to_ascii_lowercase()) {
            return Err(DAMAGED);
        }
        if !row.external {
            led.insert(target);
        }
    }
    if led.len() == documents.len() { Ok(true) } else { Err(DAMAGED) }
}

/// The relationship `Id`s that the shapes of the page name of [`OBJECTS_SOURCE`].
fn named(doc: &Document) -> HashSet<Arc<str>> {
    let shapes = doc.pages.iter().flat_map(|page| page.shapes.walk()).map(|(shape, _)| shape);
    shapes.filter(|shape| shape.rel_source() == Some(OBJECTS_SOURCE)).filter_map(|shape| shape.foreign.as_ref()?.rel_id.clone()).collect()
}

/// `doc` with no document and no address, for the copy a web page reads: each object is the picture that it shows. Refused for a shape that shows nothing without them.
pub(super) fn without_objects(doc: &Document) -> Result<Document, FragmentError> {
    let mut out = doc.clone();
    out.parts = Default::default();
    out.vsdx = None;
    let mut pages = Vec::with_capacity(doc.pages.len());
    for page in doc.pages.iter() {
        let mut page = (**page).clone();
        let shapes = page.shapes.iter().map(|shape| without_object(shape, 0)).collect::<Result<Vec<_>, _>>()?;
        page.shapes = ShapeList::from_vec(shapes);
        pages.push(Arc::new(page));
    }
    out.pages = pages.into_iter().collect();
    Ok(out)
}

fn without_object(shape: &Arc<Shape>, depth: usize) -> Result<Arc<Shape>, FragmentError> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(FragmentError::Damaged("more groups than a drawing nests"));
    }
    let members = shape.children.iter().map(|member| without_object(member, depth.saturating_add(1))).collect::<Result<Vec<_>, _>>()?;
    let same_members = shape.children.iter().zip(&members).all(|(was, now)| Arc::ptr_eq(was, now));
    let led = shape.foreign.as_ref().filter(|data| data.rel_id.is_some());
    if same_members && led.is_none() {
        return Ok(Arc::clone(shape));
    }
    let mut out = (**shape).clone();
    if !same_members {
        out.children = ShapeList::from_vec(members);
    }
    if let Some(data) = led {
        if data.picture.is_none() {
            return Err(FragmentError::Unknown("a linked picture, or an object with no picture, that a web page is not given"));
        }
        out.foreign = Some(Arc::new(ForeignData { rel_id: None, ..ForeignData::clone(data) }));
        out.set_rel_source(None);
    }
    Ok(Arc::new(out))
}
