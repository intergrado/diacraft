//! The patch of the parts of pages and masters on more than one thread: what an edit that touched the shapes of several pages costs is the patch of each page's tree, which are
//! independent of one another, so they are made together and put in the plan in the order the pages have. See [`crate::write::write_with_threads`].

mod charge;
mod pieces;

pub(in crate::write) use charge::tree_bytes;

use diacraft_doc::{Connects, Kept, ShapeList};
use diacraft_opc::xml::{El, Node};

use super::build::{self, connects_el, shapes_el};
use super::silent_rows::with_silent;
use super::splice::splice;
use crate::ns::{NS_REL, Scope};
use crate::write::{R, WriteError, trees::patch};

/// The most bytes that the page and master parts being patched at once may take together ([`Rewrite::charge`]). A part charged more than this is patched when no other is.
const REWRITE_WINDOW: usize = 640 << 20;

/// A page or master part to patch: its name, what its root must be, and the shapes and connects it had and has. What `Plan::rewrite_all` runs: a function of these and of the bytes of the part,
/// so that it may run on any thread.
pub(in crate::write) struct Rewrite<'r> {
    pub(in crate::write) part: String,
    pub(in crate::write) root: &'static str,
    pub(in crate::write) shapes: (&'r ShapeList, &'r ShapeList),
    pub(in crate::write) connects: (&'r Connects, &'r Connects),
    /// What the list of connections of the part keeps, had and has: the rows that glue nothing are among it (`silent_rows.rs`).
    pub(in crate::write) kept: (Option<&'r Kept>, Option<&'r Kept>),
    /// The new shapes name relationships the save made in the part's relationships (pictures new to the page: `page_rows::Plan::dress_new_pictures`): their `Rel`s need the prefix `r`.
    pub(in crate::write) rels_made: bool,
    /// The shapes were given other numbers (`master_numbers.rs`): an element of the part is not the one of the shape that now has its number, so every shape is taken out and written anew.
    pub(in crate::write) anew: bool,
}

impl Rewrite<'_> {
    /// The bytes that patching the part, whose bytes are `bytes`, holds, for the window of the patches in flight.
    pub(in crate::write) fn charge(&self, bytes: &[u8]) -> usize {
        charge::patch_bytes(bytes, self.shapes.0, self.shapes.1)
    }

    /// The part patched at the shapes and connects that differ, from its bytes `bytes`: every other byte is copied ([`splice`]), and a part in UTF-16, whose text has no places in its bytes, is
    /// written whole.
    pub(in crate::write) fn run(&self, bytes: &[u8]) -> R<Vec<u8>> {
        crate::fault::strike_rewrite(self.root);
        if !crate::work::makes_trees()
            && let Some(out) = splice(self, bytes)?
        {
            return Ok(out);
        }
        self.run_whole(bytes)
    }

    /// The connects that the part has and is given, the rows that glue nothing among them. A derived record is no element of the part: the part had none for it and is given none.
    pub(super) fn written_connects(&self) -> (Connects, Connects) {
        (with_silent(self.connects.0.written(), self.kept.0), with_silent(self.connects.1.written(), self.kept.1))
    }

    /// How the `Rel`s that the save writes into the part reach the relationships namespace, which they name by the prefix `r`: whether the root `root` binds no `r` and is given the binding, and, for
    /// a root that binds it elsewhere, that each `Rel` declares its own while the guard is held ([`build::ForeignR`]), as a part the writer makes does.
    pub(super) fn bind_r(&self, root: &El) -> (bool, build::ForeignR) {
        let bound = root.attr("xmlns:r");
        let is_foreign = bound.is_some_and(|uri| uri != NS_REL);
        (self.rels_made && bound.is_none(), build::ForeignR::enter_foreign(self.rels_made && is_foreign))
    }

    /// The part patched by its tree: the tree of `bytes`, with the shapes and the connects changed as [`patch`] changes them, written again.
    fn run_whole(&self, bytes: &[u8]) -> R<Vec<u8>> {
        let (part, root, shapes) = (self.part.as_str(), self.root, self.shapes);
        let written = self.written_connects();
        let connects = (&written.0, &written.1);
        let (mut tree, _room) = build::open_tree(part, Some(bytes), root, "a page or master part is not in the file")?;
        let sc = Scope::empty().enter(&tree.root);
        let (binds_r, _r) = self.bind_r(&tree.root);
        if binds_r {
            tree.root.attrs.push(("xmlns:r".to_owned(), NS_REL.to_owned()));
        }
        let prefix = tree.root.prefix().to_owned();
        let find = |root: &El, local: &str| root.children.iter().position(|n| matches!(n, Node::El(e) if sc.enter(e).is(e, local)));
        match find(&tree.root, "Shapes") {
            Some(at) => {
                if let Some(Node::El(el)) = tree.root.children.get_mut(at) {
                    let esc = sc.enter(el);
                    if self.anew {
                        let none = ShapeList::default();
                        patch::patch_shapes(el, &esc, shapes.0, &none)?;
                        patch::patch_shapes(el, &esc, &none, shapes.1)?;
                    } else {
                        patch::patch_shapes(el, &esc, shapes.0, shapes.1)?;
                    }
                }
            }
            None => {
                if !shapes.0.is_empty() {
                    return Err(WriteError::Mismatch("a part lacks the shapes the model was read from"));
                }
                if !shapes.1.is_empty() {
                    // Every shape here is new to the part: one that shows a picture no relationship names is refused, as `patch_shapes` refuses it (written here, it lost its picture).
                    for shape in shapes.1.iter() {
                        patch::refuse_a_new_picture(shape)?;
                    }
                    let mut made = shapes_el(shapes.1, 0)?;
                    build::with_prefix(&mut made, &prefix);
                    tree.root.children.insert(0, Node::El(made));
                }
            }
        }
        match find(&tree.root, "Connects") {
            Some(at) => {
                if let Some(Node::El(el)) = tree.root.children.get_mut(at) {
                    let esc = sc.enter(el);
                    patch::patch_connects(el, &esc, connects.0, connects.1)?;
                }
            }
            None => {
                if !connects.0.is_empty() {
                    return Err(WriteError::Mismatch("a part lacks the connects the model was read from"));
                }
                if !connects.1.is_empty() {
                    let mut made = connects_el(connects.1);
                    build::with_prefix(&mut made, &prefix);
                    tree.root.children.push(Node::El(made));
                }
            }
        }
        crate::work::part_text(0);
        tree.bytes(part)
    }
}

/// The parts of `work` (a job and the bytes of its part) patched on up to `threads` threads, in the order of `work`: the first that failed is the error, and a worker that panicked is
/// [`WriteError::Worker`] in its place. The parts in flight are held to [`REWRITE_WINDOW`].
pub(in crate::write) fn patch_together(threads: usize, work: &[(&Rewrite<'_>, &[u8])]) -> R<Vec<Vec<u8>>> {
    let mut tasks: Vec<diacraft_container::par::Ordered<'_, R<Vec<u8>>>> = Vec::new();
    tasks.try_reserve_exact(work.len()).map_err(|_| WriteError::Limit("the parts to patch do not fit in memory"))?;
    for &(job, bytes) in work {
        tasks.push(diacraft_container::par::Ordered { charge: job.charge(bytes), task: Box::new(move || job.run(bytes)) });
    }
    let mut outs: Vec<Vec<u8>> = Vec::new();
    outs.try_reserve_exact(work.len()).map_err(|_| WriteError::Limit("the parts to patch do not fit in memory"))?;
    for result in diacraft_container::par::run_ordered(threads, REWRITE_WINDOW, tasks) {
        outs.push(result.map_err(|_| WriteError::Worker("patched a page or master part"))??);
    }
    Ok(outs)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/write/trees/par/tests.rs"]
mod tests;
