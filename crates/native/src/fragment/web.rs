//! **The copy a web page reads**: the fragment without what a page must not see. It names no file of the drawing it came from, and holds no setting of another program,
//! no document of an embedded object and no address of a linked one: any web page can read what the browser's custom format map holds, a path can name a person and their folders, a
//! setting may hold a password, and a document holds more than its picture shows.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, MAX_SHAPE_DEPTH, RowKey, SectionKey, Shape, ShapeList, Value};

use super::objects::{checked, without_objects};
use super::{Fragment, FragmentError, HEADER_BYTES, META, Parts, decode, delimited, encode, header, limits, parts, read_meta};

/// The child of DiaCraft's data that holds the settings of other programs.
pub const SETTINGS_CHILD: &str = "bpmn_settings";

/// The row of the User-defined Cells by which a shape, a page or the drawing names its entry.
pub const SETTINGS_ROW: &str = "bpmn_settings";

/// The most characters of the key that such a row holds.
pub const MAX_KEY_CHARS: usize = 40;

/// Whether the text `text` of such a row is a key. A long text is not counted to its end.
pub fn is_settings_key(text: &str) -> bool {
    !text.is_empty() && text.chars().nth(MAX_KEY_CHARS).is_none()
}

/// The fragment at the head of `bytes` as the copy a web page reads takes it: **with no source** and **with no settings of another program**, so no
/// `bpmn_settings` element and every row that named an entry empty, and each object the picture that it shows. The rest is the same fragment. One that names no file and holds none of these is given
/// as it is, and a marker too. One with a linked picture, or with an object that has no picture, is refused.
pub fn for_web_page(bytes: &[u8]) -> Result<Vec<u8>, FragmentError> {
    let whole = delimited(bytes)?;
    let parts = match parts(whole) {
        Err(FragmentError::NotCarried) => return Ok(whole.to_vec()),
        other => other?,
    };
    let mut fragment = decode(whole, &limits())?;
    let objects = checked(&fragment.document)?;
    if objects {
        fragment.document = without_objects(&fragment.document)?;
    }
    if !objects && !holds_settings(&fragment.document) {
        return without_source(whole, &parts);
    }
    encode(&emptied(fragment)?)
}

/// `whole`, which holds no setting, with a source of length 0.
fn without_source(whole: &[u8], parts: &Parts<'_>) -> Result<Vec<u8>, FragmentError> {
    let at = read_meta(parts.meta)?.source_at;
    let kept = parts.meta.get(..at).ok_or(META)?;
    if parts.meta.len().saturating_sub(at) == 4 {
        // Its length is 0 already: nothing to take out.
        return Ok(whole.to_vec());
    }
    let mut body = Vec::new();
    body.try_reserve_exact(kept.len().saturating_add(4).saturating_add(parts.package.len()))
        .map_err(|_| FragmentError::TooLarge("there is not enough memory for them"))?;
    body.extend_from_slice(kept);
    body.extend_from_slice(&0_u32.to_le_bytes());
    let meta_length = u32::try_from(body.len()).map_err(|_| FragmentError::TooLarge("they pass 64 MiB"))?;
    let package_length = u32::try_from(parts.package.len()).map_err(|_| FragmentError::TooLarge("they pass 64 MiB"))?;
    body.extend_from_slice(parts.package);
    let mut out = Vec::new();
    out.try_reserve_exact(HEADER_BYTES.saturating_add(body.len())).map_err(|_| FragmentError::TooLarge("there is not enough memory for them"))?;
    header(&mut out, 0, meta_length, package_length, crc32fast::hash(&body));
    out.extend_from_slice(&body);
    Ok(out)
}

/// Whether `doc` holds entries of settings, or a shape of its page or of a master names one.
fn holds_settings(doc: &Document) -> bool {
    let mut shapes = doc.pages.iter().flat_map(|page| page.shapes.walk()).chain(doc.masters.iter().flat_map(|master| master.shapes.walk()));
    doc.diacraft_child_as_given(SETTINGS_CHILD).is_some() || shapes.any(|(shape, _)| names_entry(shape))
}

/// `fragment` with no settings: the `bpmn_settings` element taken out, and each row that named an entry empty.
fn emptied(mut fragment: Fragment) -> Result<Fragment, FragmentError> {
    if !fragment.document.set_diacraft_child_as_given(SETTINGS_CHILD, None) {
        return Err(FragmentError::Unknown("content that a selection of shapes does not have"));
    }
    fragment.document.pages = fragment
        .document
        .pages
        .iter()
        .map(|page| {
            let mut page = (**page).clone();
            page.shapes = without_names(&page.shapes)?;
            Ok(Arc::new(page))
        })
        .collect::<Result<Vec<_>, FragmentError>>()?
        .into_iter()
        .collect();
    fragment.document.masters = fragment
        .document
        .masters
        .iter()
        .map(|master| {
            let mut master = (**master).clone();
            master.shapes = without_names(&master.shapes)?;
            Ok(Arc::new(master))
        })
        .collect::<Result<Vec<_>, FragmentError>>()?
        .into_iter()
        .collect();
    Ok(Fragment { source: None, ..fragment })
}

/// `shapes` with every row that names an entry empty.
fn without_names(shapes: &ShapeList) -> Result<ShapeList, FragmentError> {
    let shapes = shapes.iter().map(|shape| without_name(shape, 0)).collect::<Result<Vec<_>, _>>()?;
    Ok(ShapeList::from_vec(shapes))
}

fn without_name(shape: &Arc<Shape>, depth: usize) -> Result<Arc<Shape>, FragmentError> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(FragmentError::Damaged("more groups than a drawing nests"));
    }
    let members = shape.children.iter().map(|member| without_name(member, depth + 1)).collect::<Result<Vec<_>, _>>()?;
    let same_members = shape.children.iter().zip(&members).all(|(was, now)| Arc::ptr_eq(was, now));
    if same_members && !names_entry(shape) {
        return Ok(Arc::clone(shape));
    }
    let mut out = (**shape).clone();
    if !same_members {
        out.children = ShapeList::from_vec(members);
    }
    if names_entry(shape) {
        let mut sheet = (*out.sheet).clone();
        let value = CellAddr::in_row("User", None, RowKey::name(SETTINGS_ROW), "Value");
        sheet
            .set_cell(&value, Cell::constant(Value::from_text("")).with_unit("STR"))
            .map_err(|_| FragmentError::Damaged("a row of a shape cannot be changed"))?;
        out.sheet = Arc::new(sheet);
    }
    Ok(Arc::new(out))
}

/// Whether the shape's own row names an entry: a constant text, or a formula that is a text alone, that can be a key.
fn names_entry(shape: &Shape) -> bool {
    let section = shape.sheet.section(&SectionKey::new("User", None));
    let row = section.and_then(|section| section.row(&RowKey::name(SETTINGS_ROW))).filter(|row| !row.del);
    let cell = row.and_then(|row| row.cells.get("Value"));
    cell.and_then(Cell::constant_text).is_some_and(is_settings_key)
}
