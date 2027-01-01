//! The phases of the pages' save: the pictures new to page parts, then the parts of the pages that changed.

use diacraft_doc::formula_glue::CONNECTS_KEY;
use diacraft_doc::package::around_shapes;
use diacraft_doc::{Page, ShapeList};
use diacraft_opc::name::fold;

use crate::write::trees::build::{page_attrs, rest_of};
use crate::write::trees::par::Rewrite;
use crate::write::{Plan, R, WriteError};

use super::matched::{Matched, Step};
use super::{Background, masters_used};

/// A page part whose relationships follow the edit: the part, the masters its shapes used before and use now, and the background when it changed.
pub(super) type Touched = (String, Vec<u32>, Vec<u32>, Background);

impl Plan<'_> {
    /// **A picture new to a page part the file has gets a row of the part and a part** (`page_rows`), and an object that came back its own row and its part (`object_parts/back.rs`): for each page of
    /// the model, the shapes its patched part is given, with the rows of the pictures named, and `None` where there are none.
    pub(super) fn dress_pages(&mut self, pages: &Matched<'_, Page>) -> R<Vec<Option<ShapeList>>> {
        let mut found: Vec<Option<(&Page, String)>> = Vec::with_capacity(pages.now.len());
        for (j, p) in pages.now.iter().enumerate() {
            let place = pages.places.get(j).copied().flatten();
            let there = place.and_then(|i| Some((*pages.base.get(i)?, self.base_page_parts.get(i).cloned().flatten()?)));
            // Which part each page has is known before the first is dressed: whether the file holds the object of a frame is asked of all pages at once (`held_frames.rs`).
            if let Some((_, part)) = &there {
                self.page_part.insert(p.id, part.clone());
            }
            found.push(there);
        }
        let mut dressed: Vec<Option<ShapeList>> = Vec::with_capacity(pages.now.len());
        for (p, found) in pages.now.iter().zip(found) {
            dressed.push(match found {
                Some((old, part)) if old.shapes != p.shapes => {
                    // A row an undo needs again is made first, an object's before a picture's, so that no new picture takes its `Id`. The shapes then carry the `Id`s the pictures' rows were
                    // given, with the prefix `r`.
                    let objects = self.restore_object_rows(&part, p.part_name.as_deref(), &around_shapes(&p.ext), (&old.shapes, &p.shapes))?;
                    let (made, restored) = self.restore_picture_rows(&part, &old.shapes, &p.shapes)?;
                    let dressed = self.dress_new_pictures(&part, (false, p.id), &old.shapes, restored.as_ref().unwrap_or(&p.shapes))?;
                    match dressed.or(restored) {
                        Some(shapes) => Some(shapes),
                        None if made || objects => Some(p.shapes.clone()),
                        None => None,
                    }
                }
                Some((old, part)) if self.lacks_an_object() => {
                    // The page's part stands as it is, and names the row already.
                    self.restore_object_rows(&part, p.part_name.as_deref(), &around_shapes(&p.ext), (&old.shapes, &p.shapes))?;
                    None
                }
                _ => None,
            });
        }
        Ok(dressed)
    }

    /// Patches the parts of the pages that stay, each given its shapes of `dressed` when it has some, and notes those taken out: whether the pages index differs, and the parts whose
    /// relationships follow.
    pub(super) fn page_jobs<'r>(&mut self, pages: &Matched<'r, Page>, dressed: &'r [Option<ShapeList>]) -> R<(bool, Vec<Touched>)> {
        let mut touched = Vec::new();
        let (index_changed, gone) = pages
            .patch(self, page_row_same, |plan, i, j, old, new| plan.page_step(i, dressed.get(j).and_then(Option::as_ref), old, new, &mut touched))?;
        self.removed_pages.extend(gone);
        self.relate_pages_to_split_masters()?;
        Ok((index_changed, touched))
    }

    /// What the walk asks of the page at `i` of the baseline: its part patched when its shapes or connects changed, its relationships noted in `touched` when those or its background
    /// changed, and the index rewritten when it has no part and needs none.
    fn page_step<'r>(&mut self, i: usize, given: Option<&'r ShapeList>, old: &'r Page, new: &'r Page, touched: &mut Vec<Touched>) -> R<Step<'r>> {
        let doc = self.doc;
        let part = self.base_page_parts.get(i).cloned().flatten();
        if let Some(part) = &part {
            self.page_part.insert(new.id, part.clone());
        }
        let content = old.shapes != new.shapes || old.connects != new.connects;
        let background = old.back_page != new.back_page;
        if !content && !background {
            return Ok(Step::Same);
        }
        // **A part patched is an edit when its patch changes its bytes** (`rewrite_all`): a page whose shapes differ from the file's model only where the two say one thing (a
        // picture the drawing holds by its bytes, which the file names by a row: `picture_change`) is patched to the bytes it has, and a save that is no edit stamps no time and no name.
        if background {
            self.edited = true;
        }
        let Some(part) = part else {
            return if old.rel_id.is_none() {
                Ok(Step::Index)
            } else {
                Err(WriteError::Unsupported("an edit to a page whose part is not in the file"))
            };
        };
        if self.shared_part(&part) {
            return Err(WriteError::Unsupported("an edit to a page whose part another page shares"));
        }
        let job = content.then(|| Rewrite {
            part: part.clone(),
            root: "PageContents",
            shapes: (&old.shapes, given.unwrap_or(&new.shapes)),
            connects: (&old.connects, &new.connects),
            kept: (rest_of(&old.ext, CONNECTS_KEY), rest_of(&new.ext, CONNECTS_KEY)),
            rels_made: given.is_some(),
            anew: false,
        });
        let back = background.then_some((old.back_page, new.back_page));
        let now = masters_used(&new.shapes);
        let mut before = masters_used(&old.shapes);
        // A master the page still names by `USE` keeps its row when the last instance of it goes.
        if before.iter().any(|id| !now.contains(id)) {
            let named = crate::read::use_calls::named_by_page(doc, new);
            before.retain(|id| now.contains(id) || !named.contains(id));
        }
        touched.push((part, before.into_iter().collect(), now.into_iter().collect(), back));
        Ok(job.map_or(Step::Same, Step::Patch))
    }

    /// Whether more than one page of the baseline model names this part.
    fn shared_part(&self, part: &str) -> bool {
        self.base_page_parts.iter().flatten().filter(|p| fold(p) == fold(part)).count() > 1
    }
}

/// Whether two pages are the same row of the pages index: everything but their shapes and the writer's `r:id`.
fn page_row_same(a: &Page, b: &Page) -> bool {
    std::ptr::eq(a, b) || (page_attrs(a) == page_attrs(b) && a.sheet == b.sheet && a.passthrough == b.passthrough)
}
