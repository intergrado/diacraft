//! The stamp of a text's formatting that an earlier release made of the markup as it stands.

use std::sync::Arc;

use diacraft_doc::{Row, Sheet, Text, TextPart};

use super::super::shape_state::ShapeRead;
use super::super::{FrameShows, Turns, rows_of_text, shape_style};
use crate::error::OdgError;
use crate::ext::fingerprint::{Fp, Key, PARAGRAPH_CELLS, RUN_CELLS, RowDigests, format_fp, format_value, is_said_as_none, plain_format_fp};
use crate::ext::payload::Tier2;
use crate::ext::tier3::Natives;
use crate::read::Reader;
use crate::read::elements::text::{self, TextRules};
use crate::read::styling::props::{Out, View};
use crate::read::styling::sheets::{self, Sheets};
use crate::read::styling::styles::Family;
use crate::read::values::names::Ns;

/// The row that a marker names, for the markers of one kind.
type MarkerRow = fn(&TextPart) -> Option<u32>;

/// Puts the stamp that this program makes of the formatting of the shape's text (`natives`) in the place of the one that `tier2` holds, where that one is what an earlier release made of the same markup: the
/// text that DiaCraft's data carries then stands. The words are read a second time only where the stamp does not hold and the characters are those it was made with.
pub(super) fn renew(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>, natives: &Natives, tier2: &mut Tier2) {
    let stamp = |key: Key| tier2.fps.get(&key.attr()).and_then(|held| Fp::parse(held));
    let (Some(now), Some(held)) = (natives.format, stamp(Key::Format)) else { return };
    if now == held || stamp(Key::Text).is_some_and(|characters| natives.text != Some(characters)) {
        return;
    }
    let mut fits = fits_as(r, state, tier2, held, TextRules::Of030);
    if fits == Some(false) && (View { set: state.cx.set, layers: state.cx.sheets.defaults.clone() }).has_graphic_default_black(r) {
        // An edited save spells out the black the generator supplied. The carried text can still hold the stamp of the implicit colour.
        fits = fits_as(r, state, tier2, held, TextRules::Of030WithImplicitBlack);
    }
    if fits == Some(true) {
        tier2.fps.insert(Key::Format.attr(), now.text());
    }
}

/// Checks a formatting stamp by the given rules and gives back the temporary read's memory.
fn fits_as(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>, tier2: &Tier2, held: Fp, rules: TextRules) -> Option<bool> {
    let depth = state.names.depth();
    let fits = r.aside(|r| fits(r, state, tier2, held, rules));
    // A read that found no room stopped inside an element.
    state.names.leave(state.names.depth().saturating_sub(depth));
    fits
}

/// Whether the words of the shape have the formatting that `held` is the stamp of, and what the data `tier2` says of the letters that the stamp leaves out.
fn fits(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>, tier2: &Tier2, held: Fp, rules: TextRules) -> Result<bool, OdgError> {
    let (container, declares) = match state.shows {
        Some(FrameShows::Text(inside) | FrameShows::Image(inside)) => (inside, state.names.enter(inside)),
        Some(FrameShows::Object) => return Ok(false),
        None => (state.el, 0),
    };
    // By the rules of 0.3.0, the paragraph style that the shape names stands over the shape's graphic style.
    let named = state.attrs.peek(Ns::Draw, "text-style-name").and_then(|name| state.cx.set.find(r, Family::Paragraph, name, state.cx.file));
    let style = shape_style(r, &mut *state.cx, state.graphic, named, !state.copy, Turns::of(state.kind, state.shows))?;
    let layers = (&style.text_layers[..], style.text_size);
    let read = text::read_by(r, &mut *state.names, &mut *state.cx, container, layers, rules)?;
    state.names.leave(declares);
    let mut sheet = Sheet::default();
    let local = Out { paragraph: style.local.paragraph.clone(), character: style.local.character.clone(), ..Out::default() };
    sheets::apply(r, &mut sheet, local)?;
    rows_of_text(&mut sheet, &read)?;
    let Some(text) = &read.text else { return Ok(plain_format_fp(0) == held) };
    let mut steps = 0u64;
    let made = format_fp(text, &sheet, &mut steps, &mut RowDigests::default());
    r.take_items(usize::try_from(steps).unwrap_or(usize::MAX))?;
    let above = (state.cx.sheets, style.links.text.unwrap_or(0));
    Ok(made == held && says_the_same_of_the_first(tier2, (text, &sheet), above))
}

/// Whether the data `tier2` says of the first letter what the markup says, `read` and the rows of `sheet`. **Letters that have what the whole shape has carry no marker, and the stamp leaves out what that is**: a side or a
/// size that the shape's named style says is seen nowhere else. `above` gives what a row leaves to the style sheets.
fn says_the_same_of_the_first(tier2: &Tier2, (read, sheet): (&Text, &Sheet), above: (&Sheets, u32)) -> bool {
    let run: MarkerRow = |part| if let TextPart::Cp(row) = part { Some(*row) } else { None };
    let paragraph: MarkerRow = |part| if let TextPart::Pp(row) = part { Some(*row) } else { None };
    [("Character", &RUN_CELLS[..], run), ("Paragraph", &PARAGRAPH_CELLS[..], paragraph)].into_iter().all(|(section, cells, marker)| {
        // Rows that the data does not carry are the markup's, and a marker's row is in the stamp.
        let Some(carried) = tier2.sections.iter().find(|held| held.name.as_str() == section) else { return true };
        if first_marker(read, marker).is_some() {
            return true;
        }
        let ours = tier2.text.as_ref().and_then(|text| first_marker(text, marker)).unwrap_or(0);
        let ours = carried.rows.iter().find(|row| row.ix == Some(ours));
        let theirs = sheet.sections.iter().find(|held| held.name.as_str() == section).and_then(|held| held.rows.iter().find(|row| row.ix == Some(0)));
        cells.iter().all(|cell| shown(ours, (section, cell), above) == shown(theirs, (section, cell), above))
    })
}

/// The row of the last marker before the first letter of `text`. An empty line before it holds none: what 0.3.0 wrote says nothing of its look.
fn first_marker(text: &Text, row_of: MarkerRow) -> Option<u32> {
    let is_before = |part: &&TextPart| match part {
        TextPart::Chars(chars) => chars.chars().all(|letter| matches!(letter, '\n' | '\r')),
        TextPart::Fld { .. } | TextPart::Hidden(_) => false,
        _ => true,
    };
    text.parts.iter().take_while(is_before).filter_map(row_of).last()
}

/// What the cell `name` of `row`, a row of `section`, says, or the style sheets above where the row says nothing: `None` for nothing and for 0.
fn shown(row: Option<&Arc<Row>>, (section, name): (&str, &str), (sheets, link): (&Sheets, u32)) -> Option<String> {
    let cell = row.and_then(|row| row.cells.get(name)).or_else(|| sheets.text_cell(link, section, name))?;
    let is_zero = cell.value.as_ref().and_then(diacraft_doc::Value::number) == Some(0.0);
    (!is_zero && !is_said_as_none(name, cell)).then(|| format_value(name, cell))
}
