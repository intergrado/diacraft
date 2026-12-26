//! The package of a workbook: its fixed parts, and each sheet written into the archive as it is made.

use diacraft_container::ContainerError;
use diacraft_container::limits::MAX_PACKAGE_BYTES;
use diacraft_container::xml::escape;
use diacraft_container::zip::ArchiveWriter;

use super::Sheet;
use super::sheet::{self, filtered};
use super::styles::Styles;
use crate::{Error, xstring};

pub(super) const DECLARATION: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
pub(super) const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const RELATIONSHIPS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const OFFICE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const EXTENDED: &str = "http://schemas.openxmlformats.org/officeDocument/2006/extended-properties";
const CONTENT: &str = "application/vnd.openxmlformats-officedocument";

/// The program every workbook names.
const APPLICATION: &str = "DiaCraft";

/// The archive of a workbook, which never holds more than `cap` bytes.
struct Parts {
    archive: ArchiveWriter,
    cap: usize,
}

impl Parts {
    fn add(&mut self, name: &str, bytes: &[u8]) -> Result<(), Error> {
        self.archive.add_smallest(name, bytes).map_err(|e| refused(&e))?;
        if self.archive.written_bytes() > self.cap {
            return Err(Error::Limit("file bytes"));
        }
        Ok(())
    }

    fn finish(self) -> Result<Vec<u8>, Error> {
        let cap = self.cap;
        let bytes = self.archive.finish().map_err(|e| refused(&e))?;
        if bytes.len() > cap {
            return Err(Error::Limit("file bytes"));
        }
        Ok(bytes)
    }
}

/// The file, and how many of its texts were cut. `names` are the sheets' names as they are written, one for each sheet.
pub(super) fn package(sheets: &[Sheet], names: &[String], styles: &Styles, cap: usize) -> Result<(Vec<u8>, usize), Error> {
    let mut parts = Parts { archive: ArchiveWriter::new(), cap };
    parts.add("[Content_Types].xml", content_types(sheets.len()).as_bytes())?;
    parts.add("_rels/.rels", root_relationships().as_bytes())?;
    parts.add("docProps/app.xml", application().as_bytes())?;
    parts.add("xl/workbook.xml", workbook(sheets, names).as_bytes())?;
    parts.add("xl/_rels/workbook.xml.rels", workbook_relationships(sheets.len()).as_bytes())?;
    parts.add("xl/styles.xml", styles.part().as_bytes())?;
    // The uncompressed bytes the sheets may still take, so that a book past what a package may hold is refused while it is made.
    let mut room = usize::try_from(MAX_PACKAGE_BYTES).unwrap_or(usize::MAX);
    let mut cut_texts = 0;
    for (at, sheet) in sheets.iter().enumerate() {
        let (xml, cut) = sheet::part(sheet, styles, room)?;
        room = room.saturating_sub(xml.len());
        cut_texts += cut;
        parts.add(&format!("xl/worksheets/sheet{}.xml", at + 1), &xml)?;
    }
    Ok((parts.finish()?, cut_texts))
}

fn content_types(sheets: usize) -> String {
    let mut types = format!(
        "{DECLARATION}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
         <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
         <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
         <Override PartName=\"/docProps/app.xml\" ContentType=\"{CONTENT}.extended-properties+xml\"/>\
         <Override PartName=\"/xl/workbook.xml\" ContentType=\"{CONTENT}.spreadsheetml.sheet.main+xml\"/>\
         <Override PartName=\"/xl/styles.xml\" ContentType=\"{CONTENT}.spreadsheetml.styles+xml\"/>"
    );
    for number in 1..=sheets {
        types.push_str(&format!("<Override PartName=\"/xl/worksheets/sheet{number}.xml\" ContentType=\"{CONTENT}.spreadsheetml.worksheet+xml\"/>"));
    }
    types.push_str("</Types>");
    types
}

fn root_relationships() -> String {
    format!(
        "{DECLARATION}<Relationships xmlns=\"{RELATIONSHIPS}\">\
         <Relationship Id=\"rId1\" Type=\"{OFFICE}/officeDocument\" Target=\"xl/workbook.xml\"/>\
         <Relationship Id=\"rId2\" Type=\"{OFFICE}/extended-properties\" Target=\"docProps/app.xml\"/></Relationships>"
    )
}

fn application() -> String {
    format!("{DECLARATION}<Properties xmlns=\"{EXTENDED}\"><Application>{APPLICATION}</Application></Properties>")
}

/// `xl/workbook.xml`: the sheets and, for each that has one, the hidden name of its filter.
fn workbook(sheets: &[Sheet], names: &[String]) -> String {
    let mut list = String::new();
    let mut filters = String::new();
    for (at, (sheet, name)) in sheets.iter().zip(names).enumerate() {
        let number = at + 1;
        list.push_str(&format!("<sheet name=\"{}\" sheetId=\"{number}\" r:id=\"rId{number}\"/>", attribute(&xstring::escaped(name))));
        if let Some((column, row)) = filtered(sheet) {
            let quoted = name.replace('\'', "''");
            let range = format!("'{quoted}'!$A$1:${column}${row}");
            filters.push_str(&format!(
                "<definedName name=\"_xlnm._FilterDatabase\" localSheetId=\"{at}\" hidden=\"1\">{}</definedName>",
                text(&xstring::escaped(&range))
            ));
        }
    }
    let defined = if filters.is_empty() { String::new() } else { format!("<definedNames>{filters}</definedNames>") };
    format!(
        "{DECLARATION}<workbook xmlns=\"{MAIN}\" xmlns:r=\"{OFFICE}\"><bookViews><workbookView/></bookViews><sheets>{list}</sheets>{defined}</workbook>"
    )
}

/// The relationships of the workbook part: each sheet (`rId1` and on) and the styles after them.
fn workbook_relationships(sheets: usize) -> String {
    let mut all = format!("{DECLARATION}<Relationships xmlns=\"{RELATIONSHIPS}\">");
    for number in 1..=sheets {
        all.push_str(&format!("<Relationship Id=\"rId{number}\" Type=\"{OFFICE}/worksheet\" Target=\"worksheets/sheet{number}.xml\"/>"));
    }
    all.push_str(&format!("<Relationship Id=\"rId{}\" Type=\"{OFFICE}/styles\" Target=\"styles.xml\"/></Relationships>", sheets + 1));
    all
}

fn attribute(value: &str) -> String {
    let mut out = Vec::new();
    escape::attribute(&mut out, value);
    String::from_utf8_lossy(&out).into_owned()
}

fn text(value: &str) -> String {
    let mut out = Vec::new();
    escape::text(&mut out, value);
    String::from_utf8_lossy(&out).into_owned()
}

/// The words of a failure of the archive writer.
fn refused(error: &ContainerError) -> Error {
    match error {
        ContainerError::PackageTooLarge { .. } | ContainerError::PartTooLarge { .. } => Error::Limit("file bytes"),
        ContainerError::OutOfMemory { .. } => Error::Limit("memory"),
        _ => Error::Invalid("the workbook could not be packed"),
    }
}
