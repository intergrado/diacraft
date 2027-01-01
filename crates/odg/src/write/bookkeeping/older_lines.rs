//! States properties of a default graphic style that would otherwise be lost when a save replaces the generator.

mod stated;

pub use stated::is_default_style_as_stated;

use diacraft_container::Work;
use diacraft_container::xml_scan::{ScanError, Tag, TagKind, scan_tags};

use super::tag_names::TagNames;
use crate::limits::Limits;
use crate::ns::{FO, OFFICE, STYLE};
use crate::write::splice::{Splicer, escape_value};
use crate::write::{WriteError, WriteWork};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Statement {
    #[default]
    NoWrap,
    BlackLetters,
}

/// A default graphic style the walk is inside.
struct DefaultStyle {
    start: usize,
    end: usize,
    empty: bool,
    name: String,
    /// Whether the properties already state the value.
    says: bool,
    has_properties: bool,
    edit: Option<Edit>,
}

/// The walk over a part: the namespace bindings in force, and what it has found.
#[derive(Default)]
struct Walk<'a> {
    names: TagNames<'a>,
    statement: Statement,
    in_styles: bool,
    style: Option<DefaultStyle>,
    has_default: bool,
    insert_default: Option<Edit>,
    insert_styles: Option<Edit>,
    edits: Vec<Edit>,
}

/// Bytes `from..to` of the part, to be replaced with the text.
type Edit = (usize, usize, String);

impl Walk<'_> {
    fn visit(&mut self, tag: &Tag<'_>, work: &mut WriteWork) -> Result<(), WriteError> {
        if tag.kind == TagKind::Close {
            if tag.depth == 2 {
                self.names.leave(3);
                self.end_style();
            }
            if tag.depth == 0 && self.statement == Statement::BlackLetters && self.insert_styles.is_none() {
                self.insert_styles = Some((tag.start, tag.start, styles_with_black()));
            }
            return Ok(());
        }
        self.names.declare(tag);
        match tag.depth {
            0 if self.statement == Statement::BlackLetters && tag.kind == TagKind::Empty => {
                self.insert_styles = Some(insert_child(self.names.bytes, tag.start, tag.end, tag.name, true, styles_with_black()));
            }
            1 => self.root_child(tag),
            2 if self.in_styles && self.names.is(tag.name, STYLE, "default-style") => self.begin_style(tag),
            3 if self.style.is_some() && self.names.is(tag.name, STYLE, property_kind(self.statement)) => self.properties(work)?,
            _ => {}
        }
        Ok(())
    }

    fn root_child(&mut self, tag: &Tag<'_>) {
        self.in_styles = self.names.is(tag.name, OFFICE, "styles");
        if self.statement != Statement::BlackLetters {
            return;
        }
        if self.in_styles && self.insert_default.is_none() {
            let style = black_graphic_default(self.names.uri("style") != Some(STYLE), self.names.uri("fo") != Some(FO));
            self.insert_default = Some(insert_child(self.names.bytes, tag.start, tag.end, tag.name, tag.kind == TagKind::Empty, style));
        } else if self.insert_styles.is_none()
            && ["automatic-styles", "master-styles", "body"].iter().any(|local| self.names.is(tag.name, OFFICE, local))
        {
            self.insert_styles = Some((tag.start, tag.start, styles_with_black()));
        }
    }

    fn begin_style(&mut self, tag: &Tag<'_>) {
        if self.names.attribute(STYLE, "family").is_none_or(|(family, _)| family != "graphic") {
            return;
        }
        self.has_default = true;
        let empty = tag.kind == TagKind::Empty;
        let name = tag.name.to_owned();
        self.style = Some(DefaultStyle { start: tag.start, end: tag.end, empty, name, says: false, has_properties: false, edit: None });
        if empty {
            self.end_style();
        }
    }

    /// Notes whether the style speaks for itself, and how to add the statement to its first properties element.
    fn properties(&mut self, work: &mut WriteWork) -> Result<(), WriteError> {
        let (local, _) = property(self.statement);
        let said = self.names.attribute(FO, local);
        let says = match self.statement {
            Statement::NoWrap => said.as_ref().is_some_and(|(value, _)| value == "wrap" || value == "no-wrap"),
            Statement::BlackLetters => said.is_some() || self.names.attribute(STYLE, "use-window-font-color").is_some_and(|(v, _)| v == "true"),
        };
        let first = self.style.as_ref().is_some_and(|style| !style.has_properties);
        let edit = if first && !says { self.edit_of_properties(said.map(|(_, at)| at), work)? } else { None };
        if let Some(style) = self.style.as_mut() {
            style.says |= says;
            style.has_properties = true;
            style.edit = style.edit.take().or(edit);
        }
        Ok(())
    }

    /// Replaces an unrecognised value or adds an attribute after the existing ones.
    fn edit_of_properties(&self, said: Option<(usize, usize)>, work: &mut WriteWork) -> Result<Option<Edit>, WriteError> {
        let (local, value) = property(self.statement);
        if let Some((from, to)) = said {
            return Ok(Some((from, to, value.to_owned())));
        }
        let Some(at) = self.names.attrs_end else { return Ok(None) };
        let (prefix, declaration) = match self.names.uri("fo") {
            Some(FO) => ("fo".to_owned(), String::new()),
            None => ("fo".to_owned(), fo_declaration("fo", true)),
            Some(_) if self.statement == Statement::BlackLetters => {
                let prefix = self.free_fo_prefix(work)?;
                let declaration = fo_declaration(&prefix, true);
                (prefix, declaration)
            }
            Some(_) => return Ok(None),
        };
        Ok(Some((at, at, format!("{declaration} {prefix}:{local}=\"{value}\""))))
    }

    /// A prefix for FO that does not change any name in the scope of the existing element.
    fn free_fo_prefix(&self, work: &mut WriteWork) -> Result<String, WriteError> {
        let mut suffix = 1u64;
        loop {
            work.step();
            work.check_steps()?;
            let prefix = format!("fo{suffix}");
            if self.names.uri(&prefix).is_none() {
                return Ok(prefix);
            }
            suffix = suffix.saturating_add(1);
        }
    }

    /// Keeps the edit only where the default style gives no value for the property.
    fn end_style(&mut self) {
        let Some(style) = self.style.take() else { return };
        if style.says {
            return;
        }
        if style.has_properties {
            self.edits.extend(style.edit);
            return;
        }
        let binding = self.names.uri("fo");
        if self.statement == Statement::NoWrap && binding.is_some_and(|uri| uri != FO) {
            return;
        }
        let declaration = fo_declaration("fo", binding != Some(FO));
        let prefix = style.name.split_once(':').map_or_else(String::new, |(prefix, _)| format!("{prefix}:"));
        let kind = property_kind(self.statement);
        let (local, value) = property(self.statement);
        let properties = format!("<{prefix}{kind}{declaration} fo:{local}=\"{value}\"/>");
        self.edits.push(insert_child(self.names.bytes, style.start, style.end, &style.name, style.empty, properties));
    }
}

/// States `fo:wrap-option="no-wrap"` where a default graphic style gives no recognised wrap option.
pub(crate) fn state_no_wrap(part: &[u8], limits: &Limits, work: &mut WriteWork) -> Result<Option<Vec<u8>>, WriteError> {
    state_default_style(part, Statement::NoWrap, limits, work)
}

/// States black on a default graphic style that gives no text colour, making the style if needed.
pub(crate) fn state_black_letters(part: &[u8], limits: &Limits, work: &mut WriteWork) -> Result<Option<Vec<u8>>, WriteError> {
    state_default_style(part, Statement::BlackLetters, limits, work)
}

/// A styles part for a drawing that has nowhere to state its default text colour.
pub(crate) fn black_styles_part(version: Option<&str>, limits: &Limits, work: &mut WriteWork) -> Result<Vec<u8>, WriteError> {
    work.charge_attribute(limits)?;
    work.charge_attribute(limits)?;
    let version = escape_value(version.unwrap_or("1.3"), b'"');
    let default = black_graphic_default(true, true);
    Ok(format!(
        "<office:document-styles xmlns:office=\"{OFFICE}\" office:version=\"{version}\"><office:styles>{default}</office:styles></office:document-styles>"
    )
    .into_bytes())
}

fn property_kind(statement: Statement) -> &'static str {
    match statement {
        Statement::NoWrap => "graphic-properties",
        Statement::BlackLetters => "text-properties",
    }
}

fn property(statement: Statement) -> (&'static str, &'static str) {
    match statement {
        Statement::NoWrap => ("wrap-option", "no-wrap"),
        Statement::BlackLetters => ("color", "#000000"),
    }
}

fn fo_declaration(prefix: &str, declare: bool) -> String {
    if declare { format!(" xmlns:{prefix}=\"{FO}\"") } else { String::new() }
}

fn black_graphic_default(declare_style: bool, declare_fo: bool) -> String {
    let style = if declare_style { format!(" xmlns:style=\"{STYLE}\"") } else { String::new() };
    let fo = fo_declaration("fo", declare_fo);
    let (local, value) = property(Statement::BlackLetters);
    // A missing default graphic style leaves custom words on one line. State the same wrap option when adding the style.
    format!(
        "<style:default-style style:family=\"graphic\"{style}{fo}><style:graphic-properties fo:wrap-option=\"no-wrap\"/><style:text-properties fo:{local}=\"{value}\"/></style:default-style>"
    )
}

fn styles_with_black() -> String {
    format!("<office:styles xmlns:office=\"{OFFICE}\">{}</office:styles>", black_graphic_default(true, true))
}

/// Inserts a child after the start tag. For an empty element, opens it and adds its closing tag.
fn insert_child(bytes: &[u8], start: usize, end: usize, name: &str, empty: bool, child: String) -> Edit {
    if !empty {
        return (end, end, child);
    }
    let tag = bytes.get(start..end).unwrap_or_default();
    let slash = tag.iter().rposition(|byte| *byte == b'/').map_or(end, |at| start.saturating_add(at));
    (slash, end, format!(">{child}</{name}>"))
}

/// Splices the requested property into the default graphic style, with the part's scan and each write charged to the save.
fn state_default_style(part: &[u8], statement: Statement, limits: &Limits, work: &mut WriteWork) -> Result<Option<Vec<u8>>, WriteError> {
    work.charge_scan(part.len(), limits)?;
    let mut walk = Walk { names: TagNames::of(part), statement, ..Walk::default() };
    let mut counted = Work::default();
    let scanned = scan_tags(part, &limits.container.xml, &mut counted, |tag| walk.visit(tag, work));
    work.package.scan_events = work.package.scan_events.saturating_add(counted.xml_events);
    match scanned {
        Ok(()) => {}
        Err(ScanError::Visit(error)) => return Err(error),
        // The wrap statement is only needed in a styles part that can be spliced.
        Err(ScanError::Xml(_)) if statement == Statement::NoWrap => return Ok(None),
        Err(ScanError::Xml(_)) if diacraft_container::xml::is_utf16(part) => {
            return Err(WriteError::Unsupported("a change to a part written in UTF-16"));
        }
        Err(ScanError::Xml(error)) => return Err(WriteError::SelfCheck(format!("the default graphic style could not be read: {error}"))),
    }
    if statement == Statement::BlackLetters
        && !walk.has_default
        && let Some(edit) = walk.insert_default.or(walk.insert_styles)
    {
        work.charge_attribute(limits)?;
        walk.edits.push(edit);
    }
    if walk.edits.is_empty() {
        return Ok(None);
    }
    let mut splicer = Splicer::new(part);
    for (from, to, text) in walk.edits {
        work.charge_attribute(limits)?;
        splicer.replace(from, to, text);
    }
    Ok(Some(splicer.apply(work, limits)?))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/bookkeeping/older_lines/tests.rs"]
mod tests;
