//! What a drawing has beyond the BPMN shapes and flows (section I): the documentation and the Shape Data of each element, the rows of each page, the drawing's
//! resources and the roles of each activity, and the settings of other programs. It walks the file of plain values and fills what the shape or the page of each key says.

mod holder;
mod pages;
mod roles;
mod rows;
mod strip;
pub(super) mod walk;

use diacraft_bpmn::write::model::{File, Key};
use diacraft_doc::Document;

use self::holder::Holder;
use self::roles::Roles;
use self::rows::Elements;
use super::Choice;
use super::settings::{self, Unwritten};
use crate::bpmnfile::simulation_out::Wanted;
use crate::bpmnfile::written::{Class, Told};
use crate::draw::Problem;

/// Adds to each element of `file` what the drawing keeps of it. With `details` off, what is DiaCraft's own and no part of the process is left out, and so are the settings of other programs.
/// The technical details of the standard stay, for the process would say something else without them. → what of those settings and details no element
/// of the file takes.
pub(super) fn fill(doc: &Document, choice: &Choice, file: &mut File, told: &mut Told) -> Result<Unwritten, Problem> {
    let mut elements = Elements::new(doc);
    let asked = choice.simulation.then(|| Wanted::of(doc)).flatten().unwrap_or_default().roles;
    let mut roles = Roles::new(doc, &asked);
    let mut embedded = pages::fill(&mut elements, file)?;
    walk::each(file, |element| fill_element(&mut elements, &mut roles, &mut embedded, element))?;
    file.resources = roles.resources();
    let tally = elements.into_tally();
    for case in &tally.cut_documentation {
        told.add(Class::TextCut, case);
    }
    if choice.details {
        for case in &tally.cut_rows {
            told.add(Class::TextCut, case);
        }
        for case in &tally.rows_left_out {
            told.add(Class::RowsLeftOut, case);
        }
    } else {
        strip::without_details(file);
    }
    settings::fill(doc, &choice.pages, choice.details, file, told)
}

/// Fills one element of the file from its shape: what it keeps, who works on it, and the rows of its own page when it is a sub-process with one.
fn fill_element(elements: &mut Elements<'_>, roles: &mut Roles, embedded: &mut pages::Embedded, element: walk::Element<'_>) -> Result<(), Problem> {
    let walk::Element { common, holder, roles: given, page_rows, .. } = element;
    if let Some(rows) = page_rows
        && let Some(found) = embedded.remove(&common.key)
    {
        *rows = found;
    }
    let Key::Shape { page, shape } = common.key else { return Ok(()) };
    let Some(kept) = elements.shape(page, shape, holder, &common.name)? else { return Ok(()) };
    common.documentation = kept.documentation;
    common.rows = kept.rows;
    if let (Holder::Activity(_), Some(given)) = (holder, given) {
        *given = roles.of(page, shape, &kept.who);
    }
    Ok(())
}
