//! The sheet of a page read from an `.odg`: its size, margins and orientation by its layout, and its scale by the settings.

use diacraft_doc::{Cell, CellName, Document, Sheet};

use crate::error::OdgError;
use crate::read::Reader;
use crate::read::styling::styles::PageLayout;
use crate::read::values::cells::{self, SCALE_TYPE, custom_scale};
use crate::read::values::units::{LenUnit, Length};

/// The page sheet a layout gives, and the page's height in inches. A page with no layout, or
/// one that gives no size, takes DiaCraft's new page's size, with a warning.
pub(super) fn page_sheet(r: &mut Reader, layout: Option<&PageLayout>, scale: Option<&(f64, f64)>) -> Result<(Sheet, f64), OdgError> {
    let mut sheet = Sheet::default();
    let put = |r: &mut Reader, sheet: &mut Sheet, name: &str, cell: Cell| -> Result<(), OdgError> {
        r.take_cells(1)?;
        sheet.cells.insert(CellName::new(name), cell);
        Ok(())
    };
    let (width, height) = match layout.and_then(|l| l.width.zip(l.height)) {
        Some(size) => size,
        None => {
            r.warn("page_size_missing", || "a page's master page names no page layout with a size; DiaCraft's new page's size is used".to_owned());
            let blank = Document::new_blank();
            let number = |name: &str| blank.pages.get(0).and_then(|p| p.sheet.cell(name)).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0);
            (Length { inches: number("PageWidth"), unit: LenUnit::In }, Length { inches: number("PageHeight"), unit: LenUnit::In })
        }
    };
    put(r, &mut sheet, "PageWidth", cells::length(width.inches, width.unit.word()))?;
    put(r, &mut sheet, "PageHeight", cells::length(height.inches, height.unit.word()))?;
    if let Some(layout) = layout {
        for (margin, name) in layout.margins.iter().zip(["PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin"]) {
            if let Some(m) = margin {
                put(r, &mut sheet, name, cells::length(m.inches, m.unit.word()))?;
            }
        }
        match layout.orientation.as_deref() {
            Some("portrait") => put(r, &mut sheet, "PrintPageOrientation", cells::plain(1.0))?,
            Some("landscape") => put(r, &mut sheet, "PrintPageOrientation", cells::plain(2.0))?,
            _ => {}
        }
    }
    let (numerator, denominator) = scale.copied().unwrap_or((1.0, 1.0));
    let unit = width.unit;
    put(r, &mut sheet, "PageScale", cells::length(numerator * unit.inches(), unit.word()))?;
    put(r, &mut sheet, "DrawingScale", cells::length(denominator * unit.inches(), unit.word()))?;
    if numerator != denominator {
        put(r, &mut sheet, SCALE_TYPE, custom_scale())?;
    }
    Ok((sheet, height.inches))
}
