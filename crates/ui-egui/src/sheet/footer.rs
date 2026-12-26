//! The words of the sheet's footer and of a tab whose object is gone, and what the formula bar and the footer say of the selection.

use diacraft_engine::doc::{Document, RowKey};
use diacraft_engine::sheetview::Place;
use diacraft_i18n::{filled, tl, tn};

use super::bar::BarText;
use super::cell;
use super::view::{Sel, View};
use crate::app::DiacraftApp;
use crate::commands::refusal::said_words;

impl DiacraftApp {
    /// What the footer says: the command's words for a refused text while it stays in the editor, then what the last commit did for as long as the selection is where the commit
    /// left it, then where the selected cell comes from, then how big the sheet is.
    pub(crate) fn sheet_footer_text(&self) -> String {
        let Some(tab) = self.ui.sheet.tabs.get(self.ui.sheet.active) else { return String::new() };
        if let Some(words) = tab.edit.as_ref().and_then(|e| e.refusal.as_ref()) {
            return said_words(words);
        }
        if let Some((sel, words)) = &tab.note
            && *sel == tab.selected
        {
            return words.clone();
        }
        match (&tab.bar, &tab.view) {
            (Some((_, _, words)), _) if !words.is_empty() => words.clone(),
            (_, Some(view)) if !view.is_gone() => size_words(view.outline().sections.len(), view.outline().total_lines),
            _ => String::new(),
        }
    }
}

/// How big a sheet is: how many sections and lines it has.
fn size_words(sections: usize, lines: u64) -> String {
    let sections = tn!(sections as u64, "{n} section", "{n} sections");
    let lines = tn!(lines, "{n} line", "{n} lines");
    // i18n: the footer of the ShapeSheet with nothing selected: how many sections and then how many lines the sheet has.
    filled(tl!("{sections}, {lines}"), &[("sections", &sections), ("lines", &lines)])
}

/// What an object that is gone is called in the words of its tab.
pub(super) fn gone_words(place: &Place) -> &'static str {
    match place {
        Place::Shape { .. } => tl!("This shape is not in the drawing."),
        Place::Page(_) => tl!("This page is not in the drawing."),
        Place::Master(_) => tl!("This master is not in the drawing."),
        Place::Style(_) => tl!("This style is not in the drawing."),
        Place::Document => tl!("This drawing has no sheet."),
    }
}

/// What the bar and the footer say of `sel`: the cell's reference, formula and value, and where it comes from. → the three, and whether the formula was cut by the reading.
pub(super) fn bar_of(view: &mut View, doc: &Document, sel: Option<&Sel>) -> (BarText, String, bool) {
    let Some(sel) = sel else { return (BarText::default(), String::new(), false) };
    match sel {
        Sel::Cell { .. } => match view.cell_of(doc, sel) {
            Some((_, cell)) => {
                let text = BarText {
                    reference: cell.reference.clone().unwrap_or_else(|| cell.name.clone()),
                    formula: cell.formula.clone(),
                    value: cell.shown.clone(),
                    error: cell.error.is_some(),
                };
                (text, cell::where_from(&cell), cell.truncated)
            }
            None => (BarText::default(), String::new(), false),
        },
        Sel::Row { section, row } => {
            let label = match row {
                RowKey::Name(name) => format!("{section}.{name}"),
                RowKey::Ix(ix) => format!("{section}.{}", ix.saturating_add(1)),
            };
            (BarText { reference: label, ..BarText::default() }, tl!("A row is selected").to_owned(), false)
        }
        Sel::Header { section } => (
            BarText { reference: section.clone(), ..BarText::default() },
            // i18n: the footer when a section's header is selected; Space and Enter are the keys' names.
            tl!("A section is selected: Space or Enter folds it").to_owned(),
            false,
        ),
    }
}
