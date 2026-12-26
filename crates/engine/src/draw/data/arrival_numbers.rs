//! The numbers a shape takes as it arrives on a page by a drop or as a copy: a component's tag ([`component_tags`]) and a UML kind's
//! number ([`uml_numbers`]).

use diacraft_doc::Document;

use super::{component_tags, uml_numbers};
use crate::draw::Problem;

/// The shapes `ids` of page `page` have just arrived: a component among them takes its tag's number and, when `kinds` holds, a UML kind takes its
/// page's next number. A move to another page and the shapes a master is made of keep the names they have.
pub(crate) fn arrive(doc: &mut Document, page: u32, ids: &[u32], kinds: bool) -> Result<(), Problem> {
    component_tags::arrive(doc, page, ids)?;
    if kinds { uml_numbers::arrive(doc, page, ids) } else { Ok(()) }
}
