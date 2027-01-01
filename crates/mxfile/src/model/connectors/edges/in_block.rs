//! A connector that draw.io draws as a wide arrow or a pair of lines: the cells and the sections it has beside those of every connector.

use std::sync::Arc;

use diacraft_doc::{Cell as DocCell, Row, Section, Sheet, Value as DocValue};

use crate::PaperScale;
use crate::error::DrawioError;
use crate::model::Builder;
use crate::model::connectors::block::{Block, Now, OUTLINE_IX, WIDTH_ROW};
use crate::model::passes::kit;
use crate::report::{Reading, Unit};

/// The words that the window shows at the handle of the width.
const TIP: &str = "Change Arrow Width";

impl Builder {
    /// The rows of `block`, its outline along the route that the first section of `sheet` holds, and the handle that changes its width.
    pub(super) fn block_cells(&mut self, reading: &mut Reading<'_>, sheet: &mut Sheet, block: &Block, paper: PaperScale) -> Result<(), DrawioError> {
        let Some(route) = sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(0)).map(Arc::clone) else { return Ok(()) };
        reading.charge(Unit::ModelItems, u64::try_from(route.rows.len()).unwrap_or(u64::MAX).saturating_mul(4))?;
        for (name, cell) in block.rows() {
            kit::user_cell(sheet, name, cell);
        }
        let now = Now {
            line: paper.px(number(sheet, "LineWeight")) / 100.0,
            arrows: ["BeginArrow", "EndArrow"].map(|name| number(sheet, name) != 0.0),
            hidden: route.cells.get("NoShow").and_then(|cell| cell.value.as_ref()?.number()).is_some_and(|n| n != 0.0),
        };
        let rows: Vec<Arc<Row>> = route.rows.iter().map(Arc::clone).collect();
        let mut forms = self.forms();
        let Some(drawn) = block.drawn(&rows, now, |source, n, unit| forms.formula(source, n, unit))? else {
            // A route of too many points has no outline: it is drawn as a plain one until it is routed again.
            if let Some(route) = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(0)) {
                Arc::make_mut(route).cells.put("NoLine", DocCell::number(0.0));
            }
            return Ok(());
        };
        let mut scratch = Section::new("Scratch", None);
        scratch.rows = drawn.scratch.into();
        let mut outline = Section::new("Geometry", Some(OUTLINE_IX));
        outline.cells.put("NoFill", DocCell::number(if block.kind.is_closed() { 0.0 } else { 1.0 }));
        outline.cells.put("NoLine", DocCell::number(0.0));
        outline.cells.put("NoShow", drawn.no_show);
        outline.rows = drawn.outline.into();
        let mut handle = Vec::from(drawn.handle);
        handle.extend(["XCon", "YCon", "CanGlue"].map(|name| (name, DocCell::number(0.0))));
        handle.push(("Prompt", DocCell::text_constant(TIP)));
        let mut handles = Section::new("Control", None);
        handles.rows.push(kit::named_row(WIDTH_ROW, handle));
        sheet.sections.extend([outline, scratch, handles].map(Arc::new));
        Ok(())
    }
}

/// The number a cell of the sheet holds, 0 for none.
fn number(sheet: &Sheet, name: &str) -> f64 {
    sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(DocValue::number).unwrap_or(0.0)
}
