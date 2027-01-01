//! The phases of the document part's patch.

mod stated_faces;
mod stated_settings;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, Style};
use diacraft_opc::Package;
use diacraft_opc::xml::{El, Node};

use crate::ns::{Scope, VIS, rel_type};
use crate::write::beside_pages::published::{drop_published_pages, published_pages};
use crate::write::beside_pages::settings;
use crate::write::trees::build;
use crate::write::trees::parts::Tree;
use crate::write::trees::patch;
use crate::write::{Plan, R, WriteError};

use super::document_changes::DocumentChanges;
use super::{first_target, replace_unknown};

/// The Snap and Glue words, patched where they sit; false when nothing else changed and the part is as it was.
pub(super) fn words(plan: &mut Plan<'_>, tree: &mut Tree, sc: &Scope, prefix: &str, doc: &Document, changes: &DocumentChanges) -> R<bool> {
    if changes.words
        && let settings::Patched::Left(why) = settings::patch_words(&mut tree.root, sc, prefix, &doc.snap_words())?
    {
        plan.warnings.push(why.to_owned());
        plan.words_left = true;
        // Nothing else changed: the part is as it was.
        if changes.only_words() {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The unknown elements of the document part, made the model's, but for what the settings state beside the model ([`stated_settings::keep`]). The model keeps the `PublishedPage` row of a page that
/// went, for the page may come back: of a page it does not hold, the part has the rows it had and no other.
pub(super) fn unknown(tree: &mut Tree, sc: &Scope, base: &Document, doc: &Document) -> R<()> {
    let filed = published_pages(&tree.root, sc);
    let settings = stated_settings::filed(&tree.root, sc);
    replace_unknown(&mut tree.root, sc, doc)?;
    if let Some(settings) = settings {
        stated_settings::keep(&mut tree.root, sc, settings, base, doc);
    }
    let pages: HashSet<u32> = doc.pages.iter().map(|page| page.id).collect();
    drop_published_pages(&mut tree.root, sc, &|id| !pages.contains(&id) && !filed.contains(&id));
    Ok(())
}

/// The colour table of the document part.
pub(super) fn colors(tree: &mut Tree, sc: &Scope, prefix: &str, doc: &Document) -> R<()> {
    replace(&mut tree.root, sc, prefix, "Colors", &["FaceNames", "StyleSheets", "DocumentSheet"], build::colors_el_ext(&doc.colors, &doc.ext)?);
    Ok(())
}

/// Whether the root style of the file `package` names the default face, which words that name none have there.
pub(in crate::write) fn root_names_the_default_face(package: &Package) -> bool {
    let name = package.rels("/").ok().and_then(|rels| first_target(&rels, &rel_type(VIS, "document")));
    let tree = name.and_then(|name| Tree::parse(&name, package.part(&name)?).ok());
    tree.is_some_and(|tree| stated_faces::root_names_the_default_face(&tree.root, &Scope::empty().enter(&tree.root)))
}

/// The font table of the document part ([`stated_faces::faces`]).
pub(super) fn fonts(tree: &mut Tree, sc: &Scope, prefix: &str, base: &Document, doc: &Document) -> R<()> {
    let table = build::fonts_el_ext(&stated_faces::faces(&tree.root, sc, base, doc), &doc.ext)?;
    replace(&mut tree.root, sc, prefix, "FaceNames", &["StyleSheets", "DocumentSheet"], table);
    Ok(())
}

/// The style sheets of the document part, patched in place or inserted, and the default styles that the file states.
pub(super) fn styles(tree: &mut Tree, sc: &Scope, prefix: &str, base: &Document, doc: &Document) -> R<()> {
    stated_settings::follow_the_styles(&mut tree.root, sc, base, doc);
    // (The root has the cells in both that the file states of its own, `stated_faces.rs`.)
    let roots = stated_faces::roots_as_filed(&tree.root, sc, base, doc);
    let (held, given) = roots.as_ref().map_or((None, None), |(held, given)| (Some(held), Some(given)));
    let (b, n) = (with_the_root(base, held), with_the_root(doc, given));
    match find(&tree.root, sc, "StyleSheets") {
        Some(at) => {
            if let Some(Node::El(el)) = tree.root.children.get_mut(at) {
                let esc = sc.enter(el);
                patch::patch_styles(el, &esc, &b, &n)?;
            }
        }
        None => {
            if !b.is_empty() {
                return Err(WriteError::Mismatch("the document part lacks the styles the model was read from"));
            }
            let styles: Vec<Node> = n.iter().map(|s| build::style_el(s).map(Node::El)).collect::<R<Vec<Node>>>()?;
            let mut el = build::element("StyleSheets", Vec::new(), styles);
            build::with_prefix(&mut el, prefix);
            let at = insert_before(&tree.root, sc, &["DocumentSheet"]);
            tree.root.children.insert(at, Node::El(el));
        }
    }
    Ok(())
}

/// The style sheets of `doc`, with `root` in the place of the root style where there is one.
fn with_the_root<'a>(doc: &'a Document, root: Option<&'a Style>) -> Vec<&'a Style> {
    doc.styles.iter().map(|style: &Arc<Style>| root.filter(|root| root.id == style.id).unwrap_or(style)).collect()
}

/// The `PublishedPage` rows of the pages that went, taken out. → whether one was.
pub(super) fn published(tree: &mut Tree, sc: &Scope, changes: &DocumentChanges) -> bool {
    !changes.gone_pages.is_empty() && drop_published_pages(&mut tree.root, sc, &|id| changes.gone_pages.contains(&id))
}

/// The document sheet of the document part.
pub(super) fn sheet(tree: &mut Tree, sc: &Scope, base: &Document, doc: &Document) -> R<()> {
    patch::patch_sheet_only(&mut tree.root, sc, "DocumentSheet", &[], &base.sheet, &doc.sheet)
}

/// Where `local` is among the root's children.
fn find(root: &El, sc: &Scope, local: &str) -> Option<usize> {
    root.children.iter().position(|n| matches!(n, Node::El(e) if sc.enter(e).is(e, local)))
}

/// The table that comes after: where a new one goes.
fn insert_before(root: &El, sc: &Scope, locals: &[&str]) -> usize {
    root.children.iter().position(|n| matches!(n, Node::El(e) if locals.iter().any(|l| sc.enter(e).is(e, l)))).unwrap_or(root.children.len())
}

/// Puts `made` in place of the root's `local` child, or before the first of `later`.
fn replace(root: &mut El, sc: &Scope, prefix: &str, local: &str, later: &[&str], mut made: El) {
    build::with_prefix(&mut made, prefix);
    match find(root, sc, local) {
        Some(at) => {
            if let Some(slot) = root.children.get_mut(at) {
                *slot = Node::El(made);
            }
        }
        None => {
            let at = insert_before(root, sc, later);
            root.children.insert(at, Node::El(made));
        }
    }
}
