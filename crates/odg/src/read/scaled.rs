//! The read of a file whatever its scale is.

use diacraft_doc::Document;

use super::read_unscaled_partial;
use crate::error::OdgError;
use crate::limits::Limits;
use crate::report::ReadReport;

/// Reads the drawing in `bytes` within `limits`, in this order:
///
/// 1. **The package** (`Package::read_kept`): the archive and the manifest. A package with no `content.xml` is `no_drawing_content`.
///    Every other file is inflated, each charged to the media budget before it is inflated, so that the model can keep it (step 6).
/// 2. **`meta.xml` and `settings.xml`**, under [`Limits::max_small_part_bytes`]: the generator, the drawing scale, and what the
///    model keeps of them. A file with a scale is on paper: its places and sizes are made the drawing's own before the read (`paper.rs`).
/// 3. **`styles.xml`**: the font faces, the common and default styles with their dashes, markers, gradients and list styles, the automatic styles and
///    page layouts, the layer set and the master pages; then the root style, the style sheets and the background pages
///    of the master pages that hold shapes. Each style's values are parsed once, as the style is read, and the names it holds
///    are looked up once, when its part has been read (`StyleSet::resolve`).
/// 4. **`content.xml`**: its font faces and automatic styles, then each `draw:page` with its shapes. Beside the cells, the reader fills the model's
///    `odf` slots with what no cell reads and what cells only approximate, each charged before it is made; a style's values are made once and shared
///    by every shape that names it.
/// 5. **The document**: the pages in document order with `ID`s 0, 1, 2, ..., the background pages after them, the styles and the [`ShapeIndex`](crate::ShapeIndex),
///    checked once more against the model's caps.
/// 6. **What the model keeps beside the drawing** (`read/kept/keep.rs`): the font faces, the roots of the parts, `mimetype`, the manifest's rows, and
///    every package entry that no field reads, its bytes the package's own.
///
/// The trees of `styles.xml` and `content.xml` are each parsed once (`Package::parse_tree`, which looks them through for macros as [`Package::read`]
/// does) and dropped after their step, so that a read never holds both.
pub fn read(bytes: &[u8], limits: &Limits) -> Result<(Document, ReadReport), OdgError> {
    let (result, report) = read_partial(bytes, limits);
    result.map(|doc| (doc, report))
}

/// As [`read`], and the report is given whether or not the drawing was read: a refused file reports what the reader knew when it refused it.
pub fn read_partial(bytes: &[u8], limits: &Limits) -> (Result<Document, OdgError>, ReadReport) {
    drawn(bytes, limits, |bytes| read_unscaled_partial(bytes, limits))
}

/// What `read` gives of the file in `bytes`, whose places and sizes it is given in the lengths of the drawing whatever the file's scale is.
pub(super) fn drawn(
    bytes: &[u8],
    limits: &Limits,
    read: impl FnOnce(&[u8]) -> (Result<Document, OdgError>, ReadReport),
) -> (Result<Document, OdgError>, ReadReport) {
    let drawn = crate::paper::as_drawn(bytes, limits, read);
    let (result, mut report) = drawn.read;
    let events = &mut report.work.package.xml_events;
    *events = events.saturating_add(drawn.work.xml_events);
    if drawn.as_written {
        let count = report.warning_counts.entry("scale_unreadable").or_insert(0);
        *count = count.saturating_add(1);
        if report.warnings.len() < limits.max_report_entries {
            report.warnings.push("the drawing's scale cannot be applied to its places and sizes, which are read as they are written".to_owned());
        }
    }
    // The elements a save wrote for members that an instance leaves to its master are no shapes of the drawing.
    let result = result.map(|mut doc| {
        crate::members::from_master::take_out(&mut doc, &mut report.index);
        // The last step: the index holds each page as the caller is given it, and nothing changes the drawing between the two.
        report.index.hold_as_read(&doc);
        doc
    });
    (result, report)
}
