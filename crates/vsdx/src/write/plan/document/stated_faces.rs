//! What the first save of a new drawing stated in the document part beside the drawing's own, as a save into the file keeps it: the rows of the font table, and the face and language cells of the
//! root style.

use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::root_face::{self, DEFAULT_FACE};
use diacraft_doc::{Cell, CellAddr, Document, FaceName, Lookup, RowKey, Style, Value, package_names_diacraft};
use diacraft_opc::xml::{El, Node};

use crate::ns::Scope;
use crate::write::from_model::skeleton;

/// The faces to write: the drawing's table, with the rows of the file's that list a face by name alone put back at their places, for each such face that the drawing's table lacks and that a cell of the
/// drawing, or the file's root style, still names.
///
/// **Those rows are the file's and not the drawing's**: the first save of a new drawing lists the faces its cells name, the default face of the root among them, which is the mark by which a reader takes
/// the root's cells out again (`diacraft_doc::root_face`). A file that names another application is given no row, and a table of the drawing's that names a face gets no second one.
pub(super) fn faces<'d>(root: &El, sc: &Scope, base: &Document, doc: &'d Document) -> Cow<'d, [FaceName]> {
    let own = Cow::Borrowed(doc.fonts.as_slice());
    if !base.vsdx.as_deref().is_some_and(|held| package_names_diacraft(&held.props_rest)) {
        return own;
    }
    let mut listed: HashSet<String> = doc.fonts.iter().map(|face| face.name_u.to_ascii_lowercase()).collect();
    let mut dropped = bare_rows(root, sc);
    dropped.retain(|(_, name)| !listed.contains(&name.to_ascii_lowercase()));
    if dropped.is_empty() {
        return own;
    }
    let mut named: HashSet<String> = skeleton::faces_used(doc).iter().map(|name| name.to_ascii_lowercase()).collect();
    if !root_face::names_another_face(doc) && root_names_the_default_face(root, sc) {
        named.insert(DEFAULT_FACE.to_ascii_lowercase());
    }
    let mut faces = own.into_owned();
    for (at, name) in dropped {
        let key = name.to_ascii_lowercase();
        if named.contains(&key) && listed.insert(key) {
            faces.insert(at.min(faces.len()), FaceName { name_u: name.into(), raw: Default::default(), ext: Default::default() });
        }
    }
    Cow::Owned(faces)
}

/// The first child of `el`, whose scope is `sc`, that is `local` and passes `wanted`, with its scope.
fn child<'a>(el: &'a El, sc: &Scope, local: &str, wanted: impl Fn(&El) -> bool) -> Option<(&'a El, Scope)> {
    el.children.iter().find_map(|node| {
        let Node::El(child) = node else { return None };
        let inner = sc.enter(child);
        (inner.is(child, local) && wanted(child)).then_some((child, inner))
    })
}

/// The root styles of `base`, the drawing that the file reads as, and of `doc`, the drawing that is saved, **with the face and language cells that a writer stated on the root of the file** and the reader took
/// out of the drawing ([`root_face::taken_out`]): a patch finds the cells of the file in the first, and leaves each of them that the second says nothing of. `None` where the file states none that `base` lacks.
pub(super) fn roots_as_filed(root: &El, sc: &Scope, base: &Document, doc: &Document) -> Option<(Style, Style)> {
    if !base.vsdx.as_deref().is_some_and(|held| package_names_diacraft(&held.props_rest)) {
        return None;
    }
    let (held, now) = (base.style(0)?, doc.style(0)?);
    let (mut filed, mut given) = (held.sheet.as_ref().clone(), now.sheet.as_ref().clone());
    let mut states_one = false;
    for name in ["Font", "AsianFont", "ComplexScriptFont", "LangID"] {
        let at = CellAddr::in_row("Character", None, RowKey::Ix(0), name);
        let Some(value) = cell_of_the_root(root, sc, name).filter(|value| root_face::states(name, value)) else { continue };
        if !matches!(held.sheet.lookup(&at), Lookup::Missing) {
            continue;
        }
        let stated = || Cell::constant(Value::from_text(value));
        if filed.set_cell(&at, stated()).is_err() {
            continue;
        }
        states_one = true;
        if matches!(now.sheet.lookup(&at), Lookup::Missing) && given.set_cell(&at, stated()).is_err() {
            return None;
        }
    }
    let with = |style: &Style, sheet| Style { sheet: Arc::new(sheet), ..style.clone() };
    states_one.then(|| (with(held, filed), with(now, given)))
}

/// Whether the `Font` of row 0 of the `Character` section of the file's style 0 is the default face.
pub(super) fn root_names_the_default_face(root: &El, sc: &Scope) -> bool {
    cell_of_the_root(root, sc, "Font") == Some(DEFAULT_FACE)
}

/// The value of the cell `name` of row 0 of the `Character` section of the file's style 0.
fn cell_of_the_root<'a>(root: &'a El, sc: &Scope, name: &str) -> Option<&'a str> {
    let (sheets, sc) = child(root, sc, "StyleSheets", |_| true)?;
    let (style, sc) = child(sheets, &sc, "StyleSheet", |style| style.attr("ID") == Some("0"))?;
    let (section, sc) = child(style, &sc, "Section", |section| section.attr("N") == Some("Character"))?;
    let (row, sc) = child(section, &sc, "Row", |row| row.attr("IX") == Some("0"))?;
    child(row, &sc, "Cell", |cell| cell.attr("N") == Some(name))?.0.attr("V")
}

/// The rows of the file's table that list a face by name alone, each with its place among the faces.
fn bare_rows<'a>(root: &'a El, sc: &Scope) -> Vec<(usize, &'a str)> {
    let Some((table, sc)) = child(root, sc, "FaceNames", |_| true) else { return Vec::new() };
    let faces = table.children.iter().filter_map(|node| match node {
        Node::El(face) if sc.enter(face).is(face, "FaceName") => Some(face),
        _ => None,
    });
    faces.enumerate().filter_map(|(at, face)| face.attr("NameU").filter(|_| face.attrs.len() == 1).map(|name| (at, name))).collect()
}
