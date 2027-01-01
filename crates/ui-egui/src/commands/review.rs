//! The window commands of the Review reports: shape reports and the comparison of drawings.

use diacraft_engine::Result;
use serde_json::{Map, Value};

use super::{UiCommand, bad, flag, optional_text};
use crate::app::DiacraftApp;

/// Shape Reports and Compare Drawings.
pub(super) const REVIEW_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.shapeReports",
        label: "Shape Reports",
        menu: &["Review", "Reports"],
        shortcut: None,
        params: "close: pass true to close the Reports dialog, which changes nothing. Otherwise it opens on the first report or keeps the one chosen. Its \
                 Run opens the Run Report step for the report chosen. There OK with Table on the page calls `report.run` with place true on the page on \
                 view, OK with CSV file asks before it replaces a file and then starts a job that runs `report.export`, and Close changes nothing; \
                 report: text, optional. The id or the name of a report of \
                 `report.list` to choose in the dialog; run: pass true to open the Run Report step, without which the list of reports is shown",
    },
    UiCommand {
        id: "window.compareDrawings",
        label: "Compare Drawings",
        menu: &["Review", "Compare"],
        shortcut: None,
        params: "other: text, optional, the path of the other drawing. It is compared with the drawing on view at once, as OK of the dialog does, on a copy of \
                 the drawing and off the window's thread. The Compare pane opens, and without it the dialog opens; this_is: text, optional, newer (the default) \
                 or older, which of the two the drawing on view is (the dialog's Compare type); scope: text, optional, drawing (the default) or org. Org is \
                 Compare Organization Data: the dialog is titled so, and only the positions of an organization chart are compared; again: true to compare again \
                 with what the last comparison asked. It is Compare Again; results: text, optional, a path that ends in .csv. It compares again and writes the \
                 items there (Save Results, whose button asks the chooser for the path); choose: whole number, optional, the number from 0 of a line of the \
                 Compare pane to show. Its page is brought up and its shape selected; close: true to close the dialog and the pane, which changes nothing",
    },
];

impl DiacraftApp {
    /// Whether the review command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn review_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            "window.shapeReports" | "window.compareDrawings" => self.drawing_verdict(),
            _ => return None,
        })
    }

    /// Runs the review command `id`; `None` for an id of another area.
    pub(super) fn review_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.shapeReports" => self.shape_reports_command(id, p)?,
            "window.compareDrawings" => self.compare_command(id, p)?,
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// Review, Reports, Shape Reports (`window.shapeReports {report?, close?}`): opens the Reports dialog, on the report named if one is, or closes it.
    fn shape_reports_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        if flag(id, p, "close")?.unwrap_or(false) {
            self.close_reports_dialog();
            return Ok(());
        }
        let report = optional_text(id, p, "report")?;
        let run = flag(id, p, "run")?.unwrap_or(false);
        self.open_reports_dialog(report).map_err(|words| bad(id, words))?;
        if run {
            self.open_run_step();
        }
        Ok(())
    }
}
