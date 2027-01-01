//! What keeps a member of a group from being converted in place: a `LockGroup` above it, being part of a table, a data graphic or a container, and
//! the limit on groups inside each other. A plain member that none of these keeps becomes a group at its place, as a plain shape of the page does.

use diacraft_doc::{Document, Owner, Shape, ShapeRef};

use super::{Skip, form_of};
use crate::draw::MAX_GROUP_DEPTH;
use crate::draw::container::is_design_group;
use crate::draw::data_graphic::is_member;
use crate::draw::group::from_master::part_kept_whole;
use crate::draw::pictures::shown_foreign;
use crate::draw::protect::{self, Passed, Why, passed_words};
use crate::draw::read::Reader;
use crate::draw::tables::of_a_table;

/// Why the plain shape at `at`, with the `ID` `id` and the name `name`, is left as it is: `None` for a shape of the page and for a member that may be converted.
pub(super) fn refusal(doc: &Document, reader: &Reader<'_>, shape: &Shape, at: &ShapeRef, id: u32, name: &str) -> Option<Skip> {
    if at.path.len() < 2 {
        return None;
    }
    if let Some(group) = protect::locked_group_above(doc, reader, at) {
        let passed = Passed { id, name: name.to_owned(), why: Why::InGroup { group } };
        return Some(Skip { by_protection: true, ..Skip::new(passed_words(&[passed], "converted").unwrap_or_default()) });
    }
    if at.path.len() > MAX_GROUP_DEPTH {
        return Some(Skip::new(format!("shapes are nested too deeply to convert here (at most {MAX_GROUP_DEPTH} levels)")));
    }
    if let Some(words) = part_kept_whole(reader.worked(), at) {
        return Some(Skip::new(words));
    }
    part_of(doc, shape, at, name).map(|why| Skip::not_picture(name, &why))
}

/// What the member at `at`, with the name `name`, is a part of, in the words of the refusal: a table, a data graphic or a container of a design, whose parts a conversion would break. `None` for a
/// part of none.
fn part_of(doc: &Document, shape: &Shape, at: &ShapeRef, name: &str) -> Option<String> {
    if of_a_table(shape) {
        return Some(format!(crate::said!("{name} is part of a table"), name = name));
    }
    let prefix = |keep: usize| at.path.get(..keep).map(|path| ShapeRef { owner: at.owner, path: path.to_vec() });
    // The graphic's own shape says so, and the shapes in it do not, so the shape and every group round it are asked.
    if (1..=at.path.len()).filter_map(prefix).any(|at| doc.shape(&at).is_some_and(|shape| is_member(doc, shape))) {
        return Some(format!(crate::said!("{name} is part of a data graphic"), name = name));
    }
    let in_a_design = (1..at.path.len()).filter_map(prefix).any(|at| doc.shape(&at).is_some_and(|group| is_design_group(group)));
    in_a_design.then(|| format!(crate::said!("{name} is part of a container of a design"), name = name))
}

/// Whether shape `id` of `page` is a member of a group that shows a picture holding no shapes, for which the window keeps the Convert to Group row grey.
pub fn member_shows_a_bitmap(doc: &Document, page: u32, id: u32) -> bool {
    let Some(at) = doc.find_shape(Owner::Page(page), id) else { return false };
    let reader = Reader::new(doc);
    at.path.len() > 1
        && doc.shape(&at).is_some_and(|shape| {
            shown_foreign(reader.resolver(), &at, shape).and_then(|data| data.picture.as_ref()).is_some_and(|media| form_of(media).is_none())
        })
}
