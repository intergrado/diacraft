//! The part that a splice does not write, `styles.xml` beside `content.xml` and the other way round, looked at for the names and the ids that nothing new may take.

use crate::limits::Limits;
use crate::write::markup::scan::{Fam, Scan, scan_part_asking};
use crate::write::splice::package::parts::Source;
use crate::write::{Ask, PartKind, WriteError, WriteWork};

/// What [`other_names`] gives: the automatic styles of the other part (a family and a name each), and the names of its common styles.
type OtherNames = (Vec<(Fam, String)>, Vec<String>);

/// The scan of the part that `kind` is not, asked for its styles. `None` in a flat drawing, whose one part holds everything, and for a part that is not there or that the scan does not read.
pub(in crate::write) fn other_part(
    source: &mut Source<'_, '_>,
    kind: PartKind,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Option<Scan>, WriteError> {
    let (name, other) = match kind {
        PartKind::Content => ("styles.xml", PartKind::Styles),
        PartKind::Styles => ("content.xml", PartKind::Content),
    };
    if source.is_flat() {
        return Ok(None);
    }
    let Some(bytes) = source.part(name, work)? else { return Ok(None) };
    if diacraft_container::xml_scan::is_utf16(&bytes) {
        return Ok(None);
    }
    let ask = Ask { styles: true, ..Ask::default() };
    scan_part_asking(&bytes, other, &ask, limits, work).map(Some)
}

/// The names and families of the automatic styles of the part that `kind` is not, and the names of its common styles: a new name of the part being edited is a name
/// neither has. A flat drawing has one container of automatic styles, which the scan of the part being edited holds whole: no name of another part to avoid.
pub(in crate::write) fn other_names(
    source: &mut Source<'_, '_>,
    kind: PartKind,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<OtherNames, WriteError> {
    let Some(scan) = other_part(source, kind, limits, work)? else { return Ok((Vec::new(), Vec::new())) };
    // The markers of the line ends stand in `styles.xml`: the shapes of `content.xml` that are written name them.
    work.older_boxes.note(&scan.markers);
    let commons = scan.common_styles.into_iter().map(|c| c.name).collect();
    Ok((scan.defs.into_iter().map(|d| (d.family, d.name)).collect(), commons))
}
