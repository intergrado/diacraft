//! The highlight of a shape's words when its `TextBkgnd` changed: every run says the new one, or `transparent`, so that no highlight of the file stands against it.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Shape;

use super::runs::{self, Part, Props, Run, View};
use crate::read::values::names::Ns;
use crate::write::styling::stylemap::{Op, Val, is_colour};

/// The group of a run's highlight among the parts of its style.
pub(crate) const ID: &str = "Highlight";

/// The styles with the highlight beside them: each made once, however many runs share the row it is made from.
struct Said {
    part: Part,
    /// By the row's place, which is kept so that no other takes it while the walk lasts.
    made: HashMap<*const Props, (Arc<Props>, Arc<Props>)>,
    /// The one of a run with no row.
    bare: Option<Arc<Props>>,
}

impl Said {
    fn on(&mut self, props: Option<&Arc<Props>>) -> Arc<Props> {
        let part = &self.part;
        let make = |of: Option<&Props>| runs::with_groups(of, vec![part.clone()]);
        match props {
            None => Arc::clone(self.bare.get_or_insert_with(|| make(None))),
            Some(props) => Arc::clone(&self.made.entry(Arc::as_ptr(props)).or_insert_with(|| (Arc::clone(props), make(Some(props)))).1),
        }
    }
}

/// Whether the save writes the highlight of the words again: `TextBkgnd` differs from the file's (`was` is the shape of the file, `is` the shape of the drawing) and the file's words have a
/// highlight, or may have one under some of them. Plain words of one style get none: their background is in DiaCraft's data.
pub(crate) fn changes(was: &Shape, is: &Shape, palette: &dyn Fn(i64) -> Option<String>) -> bool {
    let (Some(before), Some(after)) = (behind(was, palette), behind(is, palette)) else { return false };
    before != after && (before.is_some() || may_hold_highlight(was))
}

/// Puts the highlight of each text on its runs when it [`changes`]: `old` and `new` are the paragraphs of the two shapes.
pub(super) fn say((was, is): (&Shape, &Shape), (old, new): (&mut [View], &mut [View]), palette: &dyn Fn(i64) -> Option<String>) {
    let (Some(before), Some(after)) = (behind(was, palette), behind(is, palette)) else { return };
    // A paragraph that was typed anew has none of its neighbors' highlight: where the shape has a background, every run of a retext says it.
    if after.is_some() || changes(was, is, palette) {
        say_on(old, before.as_deref().filter(|_| before != after));
        say_on(new, after.as_deref());
    }
}

/// The colour a shape's `TextBkgnd` puts behind its words, as `#rrggbb` in lower case: `Some(None)` for none (no cell, 0 and 255), else the colour of the number (1 is the first of the table) or of
/// the text. `None` for a value that names no colour: what the file says stays.
fn behind(shape: &Shape, palette: &dyn Fn(i64) -> Option<String>) -> Option<Option<String>> {
    let Some(value) = shape.sheet.cell("TextBkgnd").and_then(|cell| cell.value.as_ref()) else { return Some(None) };
    let colour = match value.number() {
        Some(n) if n == 0.0 || n == 255.0 => return Some(None),
        Some(n) if n.fract() == 0.0 && (1.0..1e9).contains(&n) => {
            #[expect(clippy::cast_possible_truncation, reason = "the number is whole and below a billion")]
            let index = n as i64;
            palette(index - 1)
        }
        Some(_) => None,
        None => Some(value.text().to_owned()),
    };
    colour.filter(|c| is_colour(c)).map(|c| Some(c.to_ascii_lowercase()))
}

/// Whether some of the file's words can have a highlight and others none: a run names a style of its own, or two paragraphs name two styles. (No highlight under only some of the words is held anywhere
/// in the model.)
fn may_hold_highlight(shape: &Shape) -> bool {
    let Some(odf) = shape.text.as_deref().and_then(|text| text.ext.get()).map(|e| &e.odf) else { return false };
    let first = odf.paragraphs.first().map(|paragraph| &paragraph.style.name);
    odf.paragraphs.iter().any(|paragraph| Some(&paragraph.style.name) != first || paragraph.runs.iter().any(|run| run.style.name.is_some()))
}

/// Says `colour` (none: `transparent`) of every run of `views`, a paragraph of characters with no run getting one.
fn say_on(views: &mut [View], colour: Option<&str>) {
    let mut said = Said { part: part(colour), made: HashMap::new(), bare: None };
    for view in views {
        if view.runs.is_empty() && !view.chars.is_empty() {
            view.runs.push(Run { start: 0, end: view.chars.chars().count(), row: view.row, props: None });
        }
        for run in &mut view.runs {
            run.props = Some(said.on(run.props.as_ref()));
        }
        if let Some(typed) = &mut view.typed_on {
            *typed = said.on(Some(typed));
        }
    }
}

/// The group that writes `colour` behind a run's words.
fn part(colour: Option<&str>) -> Part {
    let value = colour.unwrap_or("transparent").to_owned();
    let op = Op { prop: 2, ns: Ns::Fo, local: "background-color", val: Val::Text(value.clone()) };
    Part { id: ID, sig: value, ops: vec![op], faces: Vec::new() }
}
