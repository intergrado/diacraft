//! The formats that wait with the text of a box not yet made: those of all its text, and the letter formats of letters selected in it.

use std::sync::Arc;

use diacraft_engine::draw::MAX_TEXT_EDITS;
use diacraft_engine::formatting::TextFormat;
use serde_json::{Map, Value};

use super::piece::Piece;
use super::{Typed, with_letters};

/// The keys of `text.format` whose value adds to what is there (Increase Indent, tab stops put beside others): each press counts, so an earlier one stays.
const ADDING: [&str; 3] = ["indent", "tabs_add", "tabs_slots"];

impl Typed {
    /// Gives all the text of the box, and what is typed after, the keys of `format`. A key it names takes the place of the same key given before, to all the text or
    /// to letters selected. → `false`, and nothing is changed, when the box holds no more.
    pub(in crate::edit::typing::text) fn format_all(&mut self, format: Map<String, Value>) -> bool {
        let mut steps: Vec<Value> = self.box_formats.to_vec();
        for step in steps.iter_mut().filter_map(Value::as_object_mut) {
            step.retain(|key, _| ADDING.contains(&key.as_str()) || !format.contains_key(key));
        }
        steps.retain(|step| step.as_object().is_some_and(|step| !step.is_empty()));
        if steps.len() >= MAX_TEXT_EDITS {
            return false;
        }
        self.pieces = with_letters(&self.pieces, 0, usize::MAX, |piece| {
            let left = piece.format.as_deref().and_then(|typed| without(typed, &format));
            piece.with(left)
        });
        steps.push(Value::Object(format));
        self.box_formats = Arc::from(steps);
        self.formats_changed();
        true
    }

    /// Gives the letters `from..to` of the text, selected in the box, the letter format `format`.
    pub(in crate::edit::typing::text) fn format_letters(&mut self, from: usize, to: usize, format: &TextFormat) {
        self.pieces = with_letters(&self.pieces, from, to, |piece| given(piece, format));
        self.formats_changed();
    }

    /// Keeps the change of the formats: the states kept for the box's own Undo hold the formats of before, so only the state now is kept.
    fn formats_changed(&mut self) {
        self.last = None;
        self.seen.clear();
        self.unseen = true;
        self.settle(None);
        self.refresh();
    }
}

/// `piece` with the letter format `format` over its own. Letters of a shape's text that stayed take none.
fn given(piece: Piece, format: &TextFormat) -> Piece {
    if !piece.is_typed() {
        return piece;
    }
    let format = over(piece.format.as_deref(), format);
    piece.with(Some(Arc::new(format)))
}

/// The letter keys of `top` over those of `under`.
pub(super) fn over(under: Option<&TextFormat>, top: &TextFormat) -> TextFormat {
    let under = under.cloned().unwrap_or_default();
    let (underline, double_underline) = lines_over((under.underline, under.double_underline), (top.underline, top.double_underline));
    let (strike, double_strike) = lines_over((under.strike, under.double_strike), (top.strike, top.double_strike));
    TextFormat {
        font: top.font.clone().or(under.font.clone()),
        size: top.size.or(under.size),
        bold: top.bold.or(under.bold),
        italic: top.italic.or(under.italic),
        underline,
        double_underline,
        strike,
        double_strike,
        color: top.color.or(under.color),
        case: top.case.or(under.case),
        position: top.position.or(under.position),
        transparency: top.transparency.or(under.transparency),
        scale: top.scale.or(under.scale),
        spacing: top.spacing.or(under.spacing),
        ..under
    }
}

/// The keys of one pair of lines, `(single, double)`, of `top` over those of `under`, as the command would leave them one after the other: a kind set takes the place of
/// the other, and one taken away leaves the other. Never both kinds set, which the command refuses.
fn lines_over(under: (Option<bool>, Option<bool>), top: (Option<bool>, Option<bool>)) -> (Option<bool>, Option<bool>) {
    let ((was_single, was_double), (single, double)) = (under, top);
    let sets = |kind: Option<bool>| kind == Some(true);
    if sets(single) || sets(double) {
        top
    } else if (sets(was_single) && single == Some(false)) || (sets(was_double) && double == Some(false)) {
        (Some(false), Some(false))
    } else if sets(was_single) || sets(was_double) {
        under
    } else {
        (single.or(was_single), double.or(was_double))
    }
}

/// The letter format `typed` without the keys `format` names, and `None` where none is left.
fn without(typed: &TextFormat, format: &Map<String, Value>) -> Option<Arc<TextFormat>> {
    let named = |key: &str| format.contains_key(key);
    // A kind of line set for all the text takes the other kind of that line from the letters too.
    let sets = |key: &str| format.get(key).and_then(Value::as_bool) == Some(true);
    let mut out = typed.clone();
    out.font = out.font.filter(|_| !named("font"));
    out.size = out.size.filter(|_| !named("size"));
    out.bold = out.bold.filter(|_| !named("bold"));
    out.italic = out.italic.filter(|_| !named("italic"));
    out.underline = out.underline.filter(|_| !named("underline") && !sets("double_underline"));
    out.double_underline = out.double_underline.filter(|_| !named("double_underline") && !sets("underline"));
    out.strike = out.strike.filter(|_| !named("strike") && !sets("double_strike"));
    out.double_strike = out.double_strike.filter(|_| !named("double_strike") && !sets("strike"));
    out.color = out.color.filter(|_| !named("color"));
    out.case = out.case.filter(|_| !named("case"));
    out.position = out.position.filter(|_| !named("position"));
    out.transparency = out.transparency.filter(|_| !named("transparency"));
    out.scale = out.scale.filter(|_| !named("scale"));
    out.spacing = out.spacing.filter(|_| !named("spacing"));
    (!out.is_empty()).then(|| Arc::new(out))
}
