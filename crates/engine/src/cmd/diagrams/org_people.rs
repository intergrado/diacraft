//! `orgchart.export`: the people of an org chart written as a workbook or a CSV file (`docs/commands/diagrams.md`,
//! "Exporting the people"). The rows, their words and the file are made by `solutions/report/people.rs`.

use std::path::Path;

use serde_json::{Value, json};

use super::orgchart::target_page;
use crate::Session;
use crate::cmd::file::is_the_open_drawing;
use crate::cmd::file::report::scope_of;
use crate::cmd::params::{optional_bool, optional_whole};
use crate::cmd::{CommandSpec, has_document, required_text};
use crate::error::{Result, bad, failed};
use crate::file::{save_target, write_target};
use crate::report::{Limits, PeopleForm, Scope, people};

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        "orgchart.export",
        "Export Organization Data",
        ["Org Chart", "Organization Data"],
        None,
        "path: text, the file to write, whose name must end in .xlsx or .csv in any letter case. Another type is refused before anything is read, and so is the \
         drawing's own file, and the file is written whole or not at all; scope: text, optional. With all (the default, unless page is given) every page that is \
         not a background, in the drawing's order, and with page one page; page: whole number, optional, the id of the page, which alone means scope page (left \
         out with scope page, the first page that holds a position); hidden: true or false, optional (default false). Whether the hidden Shape Data fields are \
         written too, in columns after the shown ones. The file has a heading record and one record for each position: Unique_ID, Calendar, Department, E-Mail, \
         Name, Telephone, Title, Reports_To, Master_Shape and then each other field. A workbook has one sheet, every cell a text but Master_Shape. A CSV file is \
         UTF-16 little-endian, its first bytes FF FE and never the UTF-8 mark, with commas, CR LF and a quote before a value a spreadsheet would run. Answers {path, bytes, scope, pages, positions, columns, \
         mapping, cut, notes, message}: columns is the headings, mapping what orgchart.import takes to read the file back, notes what was guarded, cut, left out \
         or would make the import refuse the file. A drawing with no position writes no file and answers positions 0 and message. It changes nothing in the \
         drawing, records no undo step and is refused inside a batch",
        has_document,
        export
    )]
}

/// Writes the people of the chart at `path`, whole or not at all.
fn export(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "orgchart.export";
    if s.in_group() {
        return Err(failed(ID, format!("`{ID}` cannot run inside a batch or other undo group")));
    }
    let text = required_text(p, "path", ID)?;
    let path = Path::new(text);
    // The type is judged before anything is read.
    let wrong_type =
        || bad(ID, "`path` must name a file that ends in .xlsx or .csv: the people of a chart are written as a workbook or CSV, and no other type");
    let form = PeopleForm::of(path).ok_or_else(wrong_type)?;
    let hidden = optional_bool(p, "hidden", ID)?.unwrap_or(false);
    let page = optional_whole(p, "page", ID)?;
    // Every page, unless a page or `scope: page` is asked for.
    let scope = if page.is_none() && p.get("scope").is_none_or(Value::is_null) {
        Scope::AllPages
    } else {
        match scope_of(s, p, ID)? {
            Scope::Page(_) if page.is_none() => Scope::Page(target_page(s, p, None, ID)?),
            scope => scope,
        }
    };
    // The file that would be written, judged before it is read: a link is refused unless it leads to the drawing's own file, and then the drawing is.
    let target = save_target(path, s.path().or(s.drawing_path())).map_err(|e| failed(ID, format!("the people could not be saved: {e}")))?;
    if PeopleForm::of(&target) != Some(form) {
        return Err(wrong_type());
    }
    if is_the_open_drawing(&target, &[s.path(), s.drawing_path()]) {
        return Err(failed(ID, "the people could not be saved: that is the drawing's own file, which an export never writes"));
    }
    let made = people(s.document_or(ID)?, scope, form, hidden, Limits::STANDARD).map_err(|e| e.into_engine(ID))?;
    let mapping = serde_json::to_value(&made.mapping).map_err(|e| failed(ID, e.to_string()))?;
    let mut out = json!({
        "path": text,
        "bytes": 0,
        "scope": if matches!(scope, Scope::AllPages) { "all" } else { "page" },
        "pages": made.pages,
        "positions": made.positions,
        "columns": made.columns,
        "mapping": mapping,
        "cut": made.cut,
        "notes": made.notes,
    });
    if made.positions == 0 {
        let message = if matches!(scope, Scope::AllPages) {
            crate::said!("No page holds a position, so no file was written.")
        } else {
            crate::said!("The page holds no position, so no file was written.")
        };
        out["message"] = json!(message);
        return Ok(out);
    }
    write_target(&target, &made.bytes).map_err(|e| failed(ID, format!("the people could not be saved: {e}")))?;
    out["bytes"] = json!(made.bytes.len());
    Ok(out)
}
