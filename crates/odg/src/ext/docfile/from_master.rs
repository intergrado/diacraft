//! The `from-master` elements of a group's entry (item 5): each says at which place among the group's members an element stands for one that the group leaves to its master.

use diacraft_container::xml::{El, Node};
use diacraft_doc::Shape;

use super::super::body::Sc;
use super::el;
use crate::error::OdgError;
use crate::members::from_master::FromMaster;
use crate::read::Reader;

/// The name of the element, and of its attribute.
const NAME: &str = "from-master";
const PLACE: &str = "place";

/// The places the entry `entry` says, each charged. One that is no number is none.
pub(super) fn read_places(r: &mut Reader<'_>, entry: &El, sc: &Sc) -> Result<Vec<u32>, OdgError> {
    let mut out = Vec::new();
    for child in entry.elements().filter(|child| sc.enter(child).is(child, NAME)) {
        r.take_items(1)?;
        out.extend(child.attr(PLACE).and_then(diacraft_sheetxml::passthrough::canonical_u32));
    }
    Ok(out)
}

/// The elements for the group `group` of the page `page`: one for each of its members that is among `marks`.
pub(super) fn els(group: &Shape, page: u32, marks: &FromMaster) -> Vec<Node> {
    if marks.is_empty() {
        return Vec::new();
    }
    let places = group.children.iter().enumerate().filter(|(_, member)| marks.contains(&(page, member.id)));
    places.map(|(place, _)| Node::El(el(NAME, vec![(PLACE.to_owned(), place.to_string())], Vec::new()))).collect()
}
