//! The cell styles of a workbook: the plain one, the bold one of the headings, and one for each number format that a column uses.

use diacraft_container::xml::escape;

use super::{ColumnFormat, Sheet};

/// The most places after the decimal point that a number format shows.
const MAX_PLACES: u8 = 30;

/// The number of the first format that is written and not built in.
const FIRST_WRITTEN: usize = 164;

/// The style of a heading: the second of the cell styles.
pub(super) const HEADING: usize = 1;

/// How many cell styles come before those of the number formats.
const FIXED: usize = 2;

/// The number formats of a workbook's columns, each once, in the order first seen.
pub(super) struct Styles {
    formats: Vec<Code>,
}

/// A number format: one of those every spreadsheet has, by its number, or one written in the styles part.
#[derive(PartialEq, Eq)]
enum Code {
    Built(usize),
    Written(String),
}

impl Styles {
    pub(super) fn of(sheets: &[Sheet]) -> Self {
        let mut formats = Vec::new();
        for column in sheets.iter().flat_map(|sheet| &sheet.columns) {
            if let Some(code) = code_of(column.format)
                && !formats.contains(&code)
            {
                formats.push(code);
            }
        }
        Self { formats }
    }

    /// The number of the cell style of a column of this format; `None` for the plain one, which a cell has without saying so.
    pub(super) fn index(&self, format: ColumnFormat) -> Option<usize> {
        let code = code_of(format)?;
        self.formats.iter().position(|held| *held == code).map(|at| at + FIXED)
    }

    /// `xl/styles.xml`.
    pub(super) fn part(&self) -> String {
        let written: Vec<&str> = self.formats.iter().filter_map(written_text).collect();
        let mut numbers = String::new();
        if !written.is_empty() {
            numbers = format!("<numFmts count=\"{}\">", written.len());
            for (at, code) in written.iter().enumerate() {
                numbers.push_str(&format!("<numFmt numFmtId=\"{}\" formatCode=\"{}\"/>", FIRST_WRITTEN + at, attribute(code)));
            }
            numbers.push_str("</numFmts>");
        }
        let mut next = FIRST_WRITTEN;
        let mut styles = String::from(
            "<xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/><xf numFmtId=\"0\" fontId=\"1\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\"/>",
        );
        for code in &self.formats {
            let number = match code {
                Code::Built(number) => *number,
                Code::Written(_) => {
                    next += 1;
                    next - 1
                }
            };
            styles.push_str(&format!("<xf numFmtId=\"{number}\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/>"));
        }
        format!(
            "{}<styleSheet xmlns=\"{}\">{numbers}\
             <fonts count=\"2\"><font><sz val=\"11\"/><name val=\"Arial\"/><family val=\"2\"/></font>\
             <font><b/><sz val=\"11\"/><name val=\"Arial\"/><family val=\"2\"/></font></fonts>\
             <fills count=\"2\"><fill><patternFill patternType=\"none\"/></fill><fill><patternFill patternType=\"gray125\"/></fill></fills>\
             <borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders>\
             <cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs>\
             <cellXfs count=\"{}\">{styles}</cellXfs>\
             <cellStyles count=\"1\"><cellStyle name=\"Normal\" xfId=\"0\" builtinId=\"0\"/></cellStyles></styleSheet>",
            super::parts::DECLARATION,
            super::parts::MAIN,
            self.formats.len() + FIXED
        )
    }
}

/// The text of a format that is written in the styles part.
fn written_text(code: &Code) -> Option<&str> {
    match code {
        Code::Built(_) => None,
        Code::Written(text) => Some(text),
    }
}

/// The format a column's numbers are shown in, or `None` for the general one.
fn code_of(format: ColumnFormat) -> Option<Code> {
    let places = |places: u8| "0".repeat(usize::from(places.min(MAX_PLACES)));
    match format {
        ColumnFormat::General => None,
        ColumnFormat::Whole | ColumnFormat::Decimal { places: 0 } => Some(Code::Built(1)),
        ColumnFormat::Decimal { places: 2 } => Some(Code::Built(2)),
        ColumnFormat::Decimal { places: n } => Some(Code::Written(format!("0.{}", places(n)))),
        ColumnFormat::Percent { places: 0 } => Some(Code::Built(9)),
        ColumnFormat::Percent { places: 2 } => Some(Code::Built(10)),
        ColumnFormat::Percent { places: n } => Some(Code::Written(format!("0.{}%", places(n)))),
        ColumnFormat::Text => Some(Code::Built(49)),
    }
}

/// `value` as an attribute spells it.
fn attribute(value: &str) -> String {
    let mut out = Vec::new();
    escape::attribute(&mut out, value);
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/data/src/book_write/styles/tests.rs"]
mod tests;
