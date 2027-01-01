//! The styles of a drawing, each with what it includes, what it is based on and whether it is hidden or built in.

use diacraft_doc::{Document, Resolver, SheetRef};

use super::{HIDDEN, INCLUDES, based_on};
use crate::draw::is_built_in_style;

/// One style sheet as a list shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StyleInfo {
    pub id: u32,
    pub name: String,
    pub based_on: Option<u32>,
    pub text: bool,
    pub line: bool,
    pub fill: bool,
    pub hidden: bool,
    pub built_in: bool,
}

/// Every style sheet of the drawing, in the file's order.
pub(crate) fn list_styles(doc: &Document) -> Vec<StyleInfo> {
    let resolver = Resolver::new(doc);
    doc.styles
        .iter()
        .map(|style| {
            let flag = |name: &str| {
                let found = resolver.resolve(&SheetRef::Style(style.id), &diacraft_doc::CellAddr::direct(name));
                found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number))
            };
            let [text, line, fill] = INCLUDES.map(|(_, name)| flag(name).is_none_or(|n| n != 0.0));
            // HideForApply is the one cell a based-on style does not take.
            let hidden = style.sheet.cell(HIDDEN).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).is_some_and(|n| n != 0.0);
            StyleInfo {
                id: style.id,
                name: style.name.as_deref().or(style.name_u.as_deref()).map_or_else(|| style.id.to_string(), str::to_owned),
                based_on: based_on(style.sheet.links),
                text,
                line,
                fill,
                hidden,
                built_in: is_built_in_style(style),
            }
        })
        .collect()
}
