//! The paddings of the words of a connector of the file that an edit moved from where its element has them: those that put them where the drawing shows them now in a program that puts them in the middle
//! of the box round the line it draws ([`words_padding`]). The margin cells ride in DiaCraft's data then, as the style holds paddings that are not theirs.

use diacraft_doc::{CellName, route_row};

use super::say_words;
use crate::read::kept::no_path::has_no_path;
use crate::write::changes::compare::{Node, Pair};
use crate::write::elements::own::{self, Said, Tier2Delta};
use crate::write::elements::shapes::AsRead;
use crate::write::elements::words_padding::{WordsPadding, as_high_as_its_words, words_padding};
use crate::write::paragraphs::text::TextEdit;
use crate::write::splice::shapes::route::{self, Route, Seg};
use crate::write::styling::stylemap::{CellVal, MARGINS, StyleEdit};
use crate::write::{WriteError, WriteWork};

/// The pairs of margin cells that move the words across and down, the one that moves them on first.
const PAIRS: [[&str; 2]; 2] = [["LeftMargin", "RightMargin"], ["TopMargin", "BottomMargin"]];

/// The least difference of two paddings, in inches, that is written.
const SAME_PADDING: f64 = 1e-4;

/// `style` and `delta` of `pair`'s shape with how its words stand in the file ([`say_words`], which `text` is for) and, for a connector, with the paddings that put them where the drawing shows them,
/// where its element has them elsewhere. `route` is the path this save writes.
pub(in crate::write::changes::compare) fn words_place(
    pair: &Pair<'_>,
    (connector, route): (bool, Option<&Route>),
    (style, text): (Option<StyleEdit>, Option<&TextEdit>),
    mut delta: Option<Tier2Delta>,
    work: &mut WriteWork,
) -> Result<(Option<StyleEdit>, Option<Tier2Delta>), WriteError> {
    let mut style = say_words(pair, (style, text), work)?;
    let Some(straight) = element_draws(pair, connector, route) else { return Ok((style, delta)) };
    if let Some(edit) = &mut style {
        keep_in_the_middle(pair, edit, &mut delta);
    }
    let was = padding_of(pair.base, straight, work);
    let now = padding_of(pair.doc, straight, work);
    let sheet = &pair.doc.shape.sheet;
    let (mut written, mut stands) = (Vec::new(), Vec::new());
    for ([first, second], (was, now)) in PAIRS.into_iter().zip([(was.across, now.across), (was.down, now.down)]) {
        let values =
            now.map(|values| values.map(|inches| Some(CellVal { text: inches.to_string(), number: Some(inches), unit: None, automatic: false })));
        if !same(was, now) {
            let [a, b] = values.unwrap_or_else(|| [first, second].map(|cell| held(pair.doc, cell)));
            written.extend([(first, a), (second, b)]);
        } else if let Some([a, b]) = values {
            stands.extend([(first, a), (second, b)]);
        }
    }
    if written.is_empty() {
        return Ok((style.filter(|edit| !edit.is_empty()), delta));
    }
    // A style has its four margins written together: paddings that did not move are written as they stand.
    written.append(&mut stands);
    let mut edit = style.unwrap_or_default();
    put_margins(pair.doc, &mut edit, &written);
    if let Some(drawn) = &mut edit.if_drawn {
        put_margins(pair.doc, drawn, &written);
    }
    edit.only_if_drawn = false;
    let carried = delta.get_or_insert_default();
    for (cell, value) in written {
        let name = CellName::new(cell);
        own::carry(carried, &name, sheet.cells.get(&name));
        // The data is judged by the padding that the style holds now, which is not the cell's own number.
        carried.restated.retain(|(noted, _)| *noted != cell);
        carried.restated.push((cell, value.and_then(|value| value.number).map_or(Said::Unjudged, Said::Number)));
    }
    Ok((Some(edit), delta))
}

/// Whether the element of the file is a connector with words, and if so whether the box of the line another program draws is that of the straight line between the ends.
fn element_draws(pair: &Pair<'_>, connector: bool, route: Option<&Route>) -> Option<bool> {
    let has_words = pair.doc.shape.text.as_ref().is_some_and(|text| !text.parts.is_empty());
    if !connector || !has_words || pair.becomes_connector() {
        return None;
    }
    let read = AsRead::of(pair.base.shape).ok().filter(|read| read.element == "connector")?;
    // (The type `line` is the straight one. With no path of the file's and none written by this save, that program routes the line for itself, and its box is taken to be that of the ends, as the
    // reader takes it. An earlier save of the session may have given the element its path.)
    let by_the_ends = has_no_path(pair.base.shape) && !matches!(route, Some(Route::Path(_)));
    Some(by_the_ends || read.conn_type.flatten().as_deref() == Some("line"))
}

/// The paddings that the model of `node` asks for.
fn padding_of(node: &Node<'_>, straight: bool, work: &mut WriteWork) -> WordsPadding {
    let sheet = &node.shape.sheet;
    let Some([begin, end]) = own::ends(sheet, &node.outer) else { return WordsPadding::default() };
    let ends = [Seg::Move(begin), Seg::Line(end)];
    let drawn = if straight { None } else { route::in_model(sheet, &node.outer, &mut work.cells_compared) };
    let margins = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].map(|cell| sheet.cell(cell)?.value.as_ref()?.number());
    let padding = words_padding(sheet, &node.outer, drawn.as_deref().unwrap_or(&ends), margins);
    // (A side that the style states for its text area stays as it is. The reader makes these formulas of it, and a width of `MAX` where the style states no side.)
    let formula = |name: &str| sheet.cell(name).and_then(|cell| cell.formula.text());
    let across_held = formula("TxtLocPinX").is_some_and(|pin| pin.contains("ABS(EndX-BeginX)"))
        && !formula("TxtWidth").is_some_and(|width| width.starts_with("MAX("));
    WordsPadding { across: padding.across.filter(|_| !across_held), down: padding.down }
}

fn same(was: Option<[f64; 2]>, now: Option<[f64; 2]>) -> bool {
    match (was, now) {
        (None, None) => true,
        (Some(was), Some(now)) => was.iter().zip(now).all(|(a, b)| (a - b).abs() <= SAME_PADDING),
        _ => false,
    }
}

/// The margin cell `name` of `node`'s own sheet, as a style writes it.
fn held(node: &Node<'_>, name: &str) -> Option<CellVal> {
    let cell = node.shape.sheet.cell(name)?;
    CellVal::of(cell).ok().or_else(|| CellVal::cached(cell)).filter(|value| value.number.is_some())
}

/// Puts `written` among the margins of `edit`, the four of which are written together.
fn put_margins(doc: &Node<'_>, edit: &mut StyleEdit, written: &[(&'static str, Option<CellVal>)]) {
    let kept = |name: &str, list: &[(&'static str, Option<CellVal>)]| list.iter().find(|(cell, _)| *cell == name).map(|(_, value)| value.clone());
    let margins: Vec<_> = MARGINS
        .into_iter()
        .map(|(cell, _)| (cell, kept(cell, written).or_else(|| kept(cell, &edit.margins)).unwrap_or_else(|| held(doc, cell))))
        .collect();
    for (cell, value) in written {
        match edit.changes.iter_mut().find(|(changed, _)| changed == cell) {
            Some(change) => change.1.clone_from(value),
            None => edit.changes.push((*cell, value.clone())),
        }
    }
    edit.margins = margins;
}

/// **A block as high as its words has them in its middle**, whatever a place along its height says: the style keeps the middle that it was written with, and the cell rides in DiaCraft's data.
fn keep_in_the_middle(pair: &Pair<'_>, edit: &mut StyleEdit, delta: &mut Option<Tier2Delta>) {
    let sheet = &pair.doc.shape.sheet;
    if route_row::words_in_box(sheet) || !as_high_as_its_words(sheet) {
        return;
    }
    let before = edit.changes.len();
    edit.changes.retain(|(cell, value)| *cell != "VerticalAlign" || value.as_ref().is_none_or(|value| value.number == Some(1.0)));
    if edit.changes.len() != before {
        let name = CellName::new("VerticalAlign");
        own::carry(delta.get_or_insert_default(), &name, sheet.cells.get(&name));
    }
}
