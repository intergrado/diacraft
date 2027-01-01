//! Where the children of a `Shapes` or a `Connects` come from: the tree of the list, or the part that is read one child at a time.

use std::sync::Arc;

use diacraft_doc::Shape;
use diacraft_opc::xml::{El, Node};

use crate::error::VsdxError;
use crate::read::content_stream::ContentStream;
use crate::read::reader::Reader;

/// The children of a `Shapes` or a `Connects`, in the order of the file.
///
/// The list that stands in the root of a large part is given one child at a time by the stream of the part. Every other list, that of a group's members always, is one whose tree is in hand.
pub(super) enum Children<'c, 't> {
    Tree(std::slice::Iter<'c, Node>),
    Stream(&'c mut ContentStream<'t>),
}

impl<'c, 't> Children<'c, 't> {
    /// The children of `list`, whose tree is in hand.
    pub(super) fn of(list: &'c El) -> Children<'c, 't> {
        Children::Tree(list.children.iter())
    }

    /// The next child, or `None` when the list has ended. A child of a stream is held until the one after it is asked for.
    pub(super) fn next(&mut self, reader: &mut Reader<'_>) -> Result<Option<&Node>, VsdxError> {
        match self {
            Children::Tree(nodes) => Ok(nodes.next()),
            Children::Stream(stream) => stream.next_in_list(reader),
        }
    }

    /// Lets the drawing's own shapes take the place of the equal ones of `shapes`, what a stream has given so far, a run of them at a time (`twin.rs`). (The shapes of a tree are shared with the
    /// page they are of, once it is read.)
    pub(super) fn share_run(&mut self, reader: &mut Reader<'_>, shapes: &mut [Arc<Shape>]) {
        if let Children::Stream(stream) = self {
            stream.share_run(reader, shapes);
        }
    }
}
