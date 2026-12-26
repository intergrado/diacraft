//! The comments as a file of the drawing is written: without the authors that a deletion left with no comment, and with nothing at all when every comment was deleted.

use std::collections::HashSet;

use super::Comments;
use crate::sheet::shared_vec::SharedVec;

impl Comments {
    /// Whether every comment was deleted here: a file written from these comments has no comments part, and so no author and no setting of the markers.
    #[must_use]
    pub fn all_deleted(&self) -> bool {
        self.deleted_here && self.items.is_empty()
    }

    /// The comments as a file of the drawing is written, and `None` when the list is written as it is. When every comment was deleted ([`Comments::all_deleted`]) nothing is left but the
    /// name of the part that held them, which a save takes out. Else an author with no comment is left out, but one that the file the comments were read from listed with none
    /// ([`Comments::from_parts`]): nobody deleted a comment of theirs here. This list stays whole, so that undo brings a comment back with its author, and the authors that are written
    /// keep their numbers.
    #[must_use]
    pub fn as_written(&self) -> Option<Comments> {
        if self.all_deleted() {
            return Some(Comments { part: self.part.clone(), deleted_here: true, ..Comments::default() });
        }
        if self.authors.is_empty() {
            return None;
        }
        let used: HashSet<u32> = self.items.iter().map(|c| c.author).collect();
        let stays = |id: u32| used.contains(&id) || self.listed_without_comment.contains(&id);
        if self.authors.iter().all(|a| stays(a.id)) {
            return None;
        }
        let mut written = self.clone();
        written.authors = SharedVec::from_vec(self.authors.iter().filter(|a| stays(a.id)).cloned().collect());
        Some(written)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/data/comments/written/tests.rs"]
mod tests;
