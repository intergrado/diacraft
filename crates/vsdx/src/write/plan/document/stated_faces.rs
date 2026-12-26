//! The font table a save into a file writes: the drawing's, and the rows the first save of a new drawing stated beside them.

use std::borrow::Cow;
use std::collections::HashSet;

use diacraft_doc::root_face::{self, DEFAULT_FACE};
use diacraft_doc::{Document, FaceName, package_names_diacraft};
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

/// Whether the `Font` of row 0 of the `Character` section of the file's style 0 is the default face.
fn root_names_the_default_face(root: &El, sc: &Scope) -> bool {
    child(root, sc, "StyleSheets", |_| true)
        .and_then(|(sheets, sc)| child(sheets, &sc, "StyleSheet", |style| style.attr("ID") == Some("0")))
        .and_then(|(style, sc)| child(style, &sc, "Section", |section| section.attr("N") == Some("Character")))
        .and_then(|(section, sc)| child(section, &sc, "Row", |row| row.attr("IX") == Some("0")))
        .and_then(|(row, sc)| child(row, &sc, "Cell", |cell| cell.attr("N") == Some("Font")))
        .is_some_and(|(cell, _)| cell.attr("V") == Some(DEFAULT_FACE))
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
