//! The groups of a drawing that hold no shapes, as an `.odg` save takes them: one that draws nothing is written as an empty `draw:g`, and one that draws a figure or words of its own as the shape it
//! draws. **A group whose members are all deleted-member markers is no group with nothing in it**: it is written as one element, whose data holds the markers (item 2).

use super::PageBasis;
use super::flattener::Flattener;
use super::work::Work;
use crate::formatting::LookReader;
use diacraft_doc::{Shape, ShapeRef, ShapeType, TextPart};
use std::sync::Arc;

impl Flattener<'_, '_, '_> {
    /// Whether the shape at `at` is copied as a group is: it holds shapes, or shows those of its master (which a flat file has no entry to tell from its own), or is a group that shows nothing at all.
    pub(super) fn is_copied_as_a_group(&self, shape: &Arc<Shape>, at: &ShapeRef, work: &mut Work) -> Result<bool, String> {
        if shape.has_members() || (!work.flat_file && shows_its_masters_shapes(shape, at, self.look)) {
            return Ok(true);
        }
        Ok(holds_nothing(shape) && self.figure(shape, at, work)?.is_none())
    }

    /// Whether the member `member` at `at` is a shape of the file that the save leaves in its element.
    pub(super) fn stays_in_its_element(&self, member: &Shape, at: &ShapeRef) -> bool {
        self.page_held.holds(member) && !self.was_flattened(member.id) && !changes_its_element(member, at, self.page_held, self.look)
    }
}

/// Whether the shape is a group that holds no shape and no marker.
fn holds_nothing(shape: &Shape) -> bool {
    shape.kind == ShapeType::Group && shape.children.is_empty()
}

/// Whether the shape holds a figure or words of its own.
fn draws(shape: &Shape) -> bool {
    let words = |part: &TextPart| !matches!(part, TextPart::Chars(chars) if chars.is_empty());
    shape.text.as_ref().is_some_and(|text| text.parts.iter().any(words))
        || shape.sheet.sections.iter().any(|section| section.name.as_str() == "Geometry" && !section.del)
}

/// Whether the shape is written as a `draw:g`: it holds shapes, or is a group with nothing in it that draws nothing of its own.
pub(in crate::io::formats::odgfile) fn is_drawn_group(shape: &Shape) -> bool {
    shape.has_members() || (holds_nothing(shape) && !draws(shape))
}

/// Whether the shape is a group of the file or is written as one: its own cells go into its entry as they are.
pub(super) fn is_kept_in_an_entry(shape: &Shape, held: PageBasis<'_>) -> bool {
    is_drawn_group(shape) || matches!(held, PageBasis::Index(page) if page.is_group(shape.id))
}

/// Whether the shape at `at` holds no shapes and its page shows those of its master ([`diacraft_doc::Resolver::effective_members`]).
pub(super) fn shows_its_masters_shapes(shape: &Shape, at: &ShapeRef, look: &LookReader<'_, '_>) -> bool {
    !shape.has_members()
        && (shape.master.is_some() || shape.master_shape.is_some())
        && look.res.effective_members(at).is_some_and(|members| !members.is_empty())
}

/// Whether the shape at `at` is written with another element than the one the file has for it, and so as a new shape is: a group that lost its shapes ([`lost_its_shapes`]), or one that holds shapes again
/// ([`holds_shapes_again`]).
pub(super) fn changes_its_element(shape: &Shape, at: &ShapeRef, held: PageBasis<'_>, look: &LookReader<'_, '_>) -> bool {
    holds_shapes_again(shape, held) || lost_its_shapes(shape, at, held, look)
}

/// Whether the shape may be one that [`changes_its_element`] tells, by a look at the shape alone.
pub(super) fn may_change_its_element(shape: &Shape, held: PageBasis<'_>) -> bool {
    holds_shapes_again(shape, held) || may_have_lost_its_shapes(shape, held)
}

/// Whether the file holds `shape` as the plain shape that a group without its members draws, and the shape holds shapes again: an undo gave them back, or one was put into it. Its element holds none, so the writer writes a
/// `draw:g` in its place.
pub(super) fn holds_shapes_again(shape: &Shape, held: PageBasis<'_>) -> bool {
    shape.has_members() && matches!(held, PageBasis::Index(page) if page.was_a_group(shape.id))
}

/// Whether the file holds `shape` as a `draw:g` that the shape may be none any more: it lost its members, and it is a plain shape now (Ungroup makes one of it), or it or its master may draw something ([`lost_its_shapes`]
/// tells).
fn may_have_lost_its_shapes(shape: &Shape, held: PageBasis<'_>) -> bool {
    matches!(held, PageBasis::Index(page) if page.is_group(shape.id))
        && (!is_drawn_group(shape) || (!shape.has_members() && (shape.master.is_some() || shape.master_shape.is_some())))
}

/// Whether the shape at `at`, which the file holds as a `draw:g`, lost its members and is no group any more or draws a figure or words, its own or its master's: a `draw:g` holds neither, so the shape is written as a
/// new one is.
fn lost_its_shapes(shape: &Shape, at: &ShapeRef, held: PageBasis<'_>, look: &LookReader<'_, '_>) -> bool {
    let of_its_master = || look.res.master_step(at).ok().flatten().and_then(|step| look.res.shape(&step.shape)).is_some_and(|shape| draws(shape));
    may_have_lost_its_shapes(shape, held) && !shows_its_masters_shapes(shape, at, look) && (!is_drawn_group(shape) || of_its_master())
}
