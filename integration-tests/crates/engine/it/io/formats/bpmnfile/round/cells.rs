//! What the sheets of a drawing say of their own, without what a master gives them.

use diacraft_doc::{Document, Page, RowKey, SectionKey, Shape, Sheet, TextPart};

/// How deep the member that shows the text of a figure may stand in it.
const LEVELS: usize = 8;

pub(super) fn page(doc: &Document, id: u32) -> &Page {
    doc.page(id).unwrap_or_else(|| panic!("no page {id}"))
}

pub(super) fn shape(doc: &Document, page: u32, id: u32) -> &Shape {
    let found = self::page(doc, page).shapes.walk().find(|(shape, _)| shape.id == id);
    found.map(|(shape, _)| &**shape).unwrap_or_else(|| panic!("no shape {id} on page {page}"))
}

/// What the `User` row `row` says, `None` for one that says nothing.
pub(super) fn user(sheet: &Sheet, row: &str) -> Option<String> {
    in_row(sheet, "User", row)
}

/// What the row `row` of Shape Data says that the sheet has of its own, `None` for one that says nothing.
pub(super) fn data(sheet: &Sheet, row: &str) -> Option<String> {
    in_row(sheet, "Property", row)
}

/// The value of the cell `name` that stands in no section.
pub(super) fn cell(sheet: &Sheet, name: &str) -> Option<String> {
    said(sheet.cell(name)?.value.as_ref()?.text())
}

/// The formula of the cell `name` that stands in no section, empty for none.
pub(super) fn formula(sheet: &Sheet, name: &str) -> String {
    sheet.cell(name).and_then(|cell| cell.formula.text()).unwrap_or_default().to_owned()
}

/// How many rows the section `section` has.
pub(super) fn rows(sheet: &Sheet, section: &str) -> usize {
    let held = sheet.section(&SectionKey::new(section, None)).filter(|section| !section.del);
    held.map_or(0, |section| section.rows.iter().filter(|row| !row.del).count())
}

/// The numbers of the shapes that `formula` names with `Sheet.<n>!` after the words `after`, up to the end of the call that they stand in.
pub(super) fn named(formula: &str, after: &str) -> Vec<u32> {
    let Some((_, rest)) = formula.split_once(after) else { return Vec::new() };
    // The call ends at the first bracket that closes more than was opened in it.
    let mut open = 0_i32;
    let end = rest.find(|c: char| {
        open += i32::from(c == '(') - i32::from(c == ')');
        open < 0
    });
    let call = rest.split_at(end.unwrap_or(rest.len())).0;
    call.split("Sheet.").skip(1).filter_map(|part| part.split('!').next()?.parse().ok()).collect()
}

/// The text that `shape` has of its own, or the last member of it that has one: its lines, with no blank at either end.
fn text(shape: &Shape) -> String {
    let mut at = shape;
    for _ in 0..LEVELS {
        let parts = at.text.iter().flat_map(|text| &text.parts);
        let said = parts.filter_map(|part| match part {
            TextPart::Chars(text) | TextPart::Fld { text, .. } => Some(text.as_ref()),
            _ => None,
        });
        let said = said.collect::<String>().replace("\r\n", "\n").replace(['\r', '\u{b}', '\u{2028}', '\u{2029}'], "\n").trim().to_owned();
        if !said.is_empty() {
            return said;
        }
        let Some(last) = at.children.iter().rev().find(|member| !member.del) else { break };
        at = last;
    }
    String::new()
}

/// The text that `shape` shows. One without a text of its own shows its master's, or that of its row of the name: `name`, as a query tells it.
pub(super) fn shown(shape: &Shape, name: &str) -> String {
    let own = text(shape);
    if own.is_empty() { name.to_owned() } else { own }
}

fn in_row(sheet: &Sheet, section: &str, row: &str) -> Option<String> {
    let section = sheet.section(&SectionKey::new(section, None)).filter(|section| !section.del)?;
    let row = section.row(&RowKey::name(row)).filter(|row| !row.del)?;
    said(row.cells.get("Value")?.value.as_ref()?.text())
}

fn said(text: &str) -> Option<String> {
    Some(text.trim().to_owned()).filter(|text| !text.is_empty())
}
