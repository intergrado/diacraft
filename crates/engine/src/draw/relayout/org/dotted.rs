//! The dotted lines of a chart: a second, dotted report between two positions, which the Dotted-line report of each family draws. **It is no reporting line**: the hierarchy, the
//! layout, the export and the commands on what stands below a position leave it out, and it stays glued and is routed. Every reader of a chart's lines asks here.

use std::collections::HashSet;

use diacraft_doc::{Document, Master, ShapeRef};

use crate::draw::{Problem, scan};
use crate::stencil::hooks::{Kind, family_of};
use crate::stencil::store::taken_names::unnumbered;

/// The universal name of a Dotted-line report in a drawing from elsewhere, whose master the tables do not know.
const NAME: &str = "Dotted-line report";

/// Whether `master` draws a dotted line: a built-in Dotted-line report of any family, or, when the tables do not know the master, one of that universal name.
fn draws_dotted(master: &Master) -> bool {
    match crate::stencil::builtin_of_master(master) {
        Some(spec) => matches!(family_of(spec), Some((_, Kind::DottedLineReport))),
        None => master.name_u.as_deref().or(master.name.as_deref()).is_some_and(|name| unnumbered(name).eq_ignore_ascii_case(NAME)),
    }
}

/// The connectors among `lines` of page `page` that are dotted lines. The page is walked only when the drawing holds a master that draws one.
pub(crate) fn dotted_among(doc: &Document, page: u32, lines: impl IntoIterator<Item = u32>) -> Result<HashSet<u32>, Problem> {
    let masters: HashSet<u32> = doc.masters.iter().filter(|m| draws_dotted(m)).map(|m| m.id).collect();
    if masters.is_empty() {
        return Ok(HashSet::new());
    }
    let found = scan::find_named(doc, page, &lines.into_iter().collect())?;
    Ok(found.into_iter().filter(|(_, at)| doc.shape(at).and_then(|s| s.master).is_some_and(|m| masters.contains(&m))).map(|(id, _)| id).collect())
}

/// The connectors of `lines` that are reporting lines: those of `lines` that are no dotted line.
pub(crate) fn hierarchy(doc: &Document, page: u32, mut lines: Vec<(u32, ShapeRef)>) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    let dotted = dotted_among(doc, page, lines.iter().map(|(id, _)| *id))?;
    lines.retain(|(id, _)| !dotted.contains(id));
    Ok(lines)
}
