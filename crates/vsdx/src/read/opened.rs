//! The read of a file that is opened: what DiaCraft states in a file for other programs is taken out of the drawing, and the file's own reading is kept beside it.

use std::sync::Arc;

use diacraft_doc::Document;

use super::read_with_parts;
use crate::VsdxError;
use crate::limits::Limits;
use crate::report::ReadReport;

/// As [`super::read`], and the report is given whether or not the file was read: **a refused file reports what the reader knew when it refused it**
/// (its size, the rows of its archive, the sizes of the parts it got to, and the budgets spent), which is what the sample-file run needs to move a
/// cap that a real file hit. The figures of a refused file are as far as the reader got and no further.
pub fn read_partial(bytes: &[u8], limits: &Limits) -> (Result<Document, VsdxError>, ReadReport) {
    let (result, report) = read_opened(bytes, limits);
    (result.map(|(drawing, _)| drawing), report)
}

/// As [`read_partial`], and **the document as the file holds it** beside the drawing, where the opening took something out of the drawing: the default face that a writer of DiaCraft's states in the rows of
/// letters past the first. A save into the file compares the file with what it is given as the drawing that the file reads as ([`crate::OriginalBytes`]), and refuses a file that holds a cell more: **that has
/// to be this document**. `None` where the opening took out nothing, and the drawing is what the file reads as. The two share every page and master that holds no such row.
pub fn read_opened(bytes: &[u8], limits: &Limits) -> (Result<(Document, Option<Document>), VsdxError>, ReadReport) {
    opened(read_with_parts(bytes, limits, true, None, None))
}

/// The last step of the read of a file that is opened, `read`: the default face that a writer of DiaCraft's states in the rows of letters is taken out of them, **where the writer stated it on the root as well**. It is
/// the file's and not the drawing's, as the face of the root is. In a file whose root names no face, a row that names the default one says what a person chose.
///
/// The second document is the one that the file holds, where a face was taken out: a save into the file compares the file with that. What a save reads of the file it made keeps the faces too, for the next one.
fn opened((result, report): (Result<Document, VsdxError>, ReadReport)) -> (Result<(Document, Option<Document>), VsdxError>, ReadReport) {
    let is_stated = report.states_the_default_face;
    let opened = result.map(|mut doc| {
        let filed = is_stated.then(|| doc.clone());
        diacraft_doc::root_face::taken_out_of_the_rows(&mut doc, is_stated);
        let filed = filed.filter(|filed| !shares_every_list(filed, &doc));
        (doc, filed)
    });
    (opened, report)
}

/// Whether two documents hold the very same pages and masters.
fn shares_every_list(a: &Document, b: &Document) -> bool {
    let pages = a.pages.iter().zip(b.pages.iter()).all(|(a, b)| Arc::ptr_eq(a, b));
    pages && a.masters.iter().zip(b.masters.iter()).all(|(a, b)| Arc::ptr_eq(a, b))
}
