//! The package of a master row with all that an application gives it: an icon, a page sheet and its attributes.

use diacraft_testkit::package::{MasterSpec, PageSpec, shape_with};

use super::{base, page_sheet};
use crate::stencil::store::stencil_open::process_master;

/// An icon that is a whole ICO file, one pixel by one: a save keeps it. One that is no whole file counts as none, and the save draws another.
const WHOLE_ICON: &str = "AAABAAEAAQEAAAEAIAAwAAAAFgAAACgAAAABAAAAAgAAAAEAIAAAAAAACAAAAAAAAAAAAAAAAAAAAAAAAAAAAP//AAAAAA==";

/// A master with an icon, a page sheet, and the attributes an application gives a master row.
pub(super) fn master_row() -> Vec<u8> {
    let page = shape_with(10, r#" Master="1""#, r#"<Cell N="PinX" V="3"/><Cell N="PinY" V="4"/>"#);
    base()
        .master(
            MasterSpec::new(1, "Process")
                .attrs(r#" UniqueID="{00000000-0000-4000-8000-000000000101}" BaseID="{00000000-0000-4000-8000-000000000201}" MatchByName="0" IconSize="1" PatternFlags="0" Prompt="a box" Hidden="0" IconUpdate="1" AlignName="2" MasterType="2""#)
                .icon(WHOLE_ICON)
                .shapes(&process_master().shapes),
        )
        .page(PageSpec::new(1, "Page-1").sheet(page_sheet()).shapes(&page))
        .build()
}
