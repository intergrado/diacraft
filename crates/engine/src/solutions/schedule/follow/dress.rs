//! What the interim marks of a timeline draw and where their dates stand, written into the `User` rows that their figure reads: when the timeline is given its marks, and in the
//! step of each edit that gives the timeline another length or form, its marks another place or a date other words.

use diacraft_calc::{Budget, EvalOptions, EvalResult, OperandMode, Value as Calc, evaluate_text_with};
use diacraft_doc::{CellAddr, CellEdit, Document, ShapeRef, SheetRef, Value};

use super::band::{Across, BLOCK, Bar, Dress, Form, Spot, Tick, lay};
use super::leader::Leader;
use super::stand::Stand;
use super::{step, tied};
use crate::draw::layers::Locks;
use crate::draw::{self, Problem, Reader};
use crate::schedule::parts::{held_number, prop, user};
use crate::stencil::number_text;

/// The rows of a mark that its figure reads, in the order of [`rows`]. A mark whose master has none of them draws what it drew.
const ROWS: [&str; 9] = ["TickFrom", "TickTo", "TickTwice", "DateAt", "DateGrows", "DateSide", "DateOff", "DateWide", "DateHidden"];

/// The rows of an expanded timeline that say how far its dates and ticks reach under and over its bar: its two lines go round them.
const REACH: [&str; 2] = ["DatesUnder", "DatesOver"];

/// How far apart two shares of a height are that count as one.
const SAME: f64 = 1e-6;

/// The steps of the evaluator that the words of one mark may take.
const MEASURE_STEPS: u64 = 1 << 20;

/// A mark as it stands on its timeline.
struct Placed {
    id: u32,
    at: ShapeRef,
    /// The member that shows its date.
    words: SheetRef,
    stand: Stand,
}

/// Works out the ticks and the dates of the marks of each of `timelines`, shapes of `page` each with its place, and writes those that changed. A mark on a locked layer is left as it is, and so is one
/// whose master draws one form alone.
pub(in crate::solutions::schedule) fn dress(doc: &mut Document, page: u32, timelines: &[(u32, ShapeRef)]) -> Result<(), Problem> {
    let (mut writes, mut ids) = (Vec::new(), Vec::new());
    {
        let reader = Reader::new(doc);
        let mut locks = Locks::default();
        for (id, at) in timelines {
            let mut marks = placed(&reader, page, *id, at);
            let Some((bar, row, high)) = dressed(&reader, page, at, &mut marks) else { continue };
            for (mark, dress) in marks.iter().zip(&row) {
                if step::locked_layer(&reader, &mut locks, page, &mark.at).is_none() {
                    let own = fitted(&reader, mark, *dress, high);
                    write(&reader, (mark.id, &mark.at), ROWS.into_iter().zip(rows(&own)), (&mut writes, &mut ids));
                }
            }
            if bar.keeps_inside {
                let reach = reach(&reader, &bar, high, marks.iter().zip(&row));
                write(&reader, (*id, at), REACH.into_iter().zip(reach), (&mut writes, &mut ids));
            }
        }
    }
    if writes.is_empty() {
        return Ok(());
    }
    let undressed = doc.clone();
    draw::write_cells(doc, writes)?;
    ids.sort_unstable();
    ids.dedup();
    draw::settle(doc, &undressed, page, &ids, &[])
}

/// The bar of the timeline at `at`, what each of `marks` draws, which are put in the order they are read in, and the common height of the marks; `None` for a timeline with no mark.
fn dressed(reader: &Reader<'_>, page: u32, at: &ShapeRef, marks: &mut [Placed]) -> Option<(Bar, Vec<Dress>, f64)> {
    let high = common_height(marks.iter().map(|mark| mark.stand.size.1))?;
    let first = marks.first()?;
    let way = first.stand.way;
    let dot = |a: (f64, f64), b: (f64, f64)| a.0 * b.0 + a.1 * b.1;
    let turned = |v: (f64, f64)| dot(reader.vector_to_page(&first.at, v), reader.vector_to_page(at, v)) < 0.0;
    let bar = bar(reader, at, high, (turned((0.0, 1.0)), turned((1.0, 0.0))));
    marks.sort_by(|a, b| dot(a.stand.pin, way).total_cmp(&dot(b.stand.pin, way)));
    let paper = reader.units_per_inch(page);
    let spots: Vec<Spot> = marks
        .iter()
        .map(|mark| {
            let margins = ["LeftMargin", "RightMargin"].map(|name| reader.number(&mark.words, name).max(0.0) * paper / high);
            let wide = measured(reader.doc(), &mark.words, "TEXTWIDTH(TheText)").map_or(0.0, |wide| wide / high);
            Spot { along: dot(mark.stand.pin, way) / high, words: (wide - margins[0] - margins[1]).max(0.0), margin: margins[0].max(margins[1]) }
        })
        .collect();
    let row = lay(&bar, &spots, |i, wide| {
        let Some(mark) = marks.get(i) else { return f64::INFINITY };
        let margins: f64 = ["TopMargin", "BottomMargin"].iter().map(|name| reader.number(&mark.words, name).max(0.0) * paper).sum();
        height(reader, &mark.words, wide * high).map_or(f64::INFINITY, |need| (need - margins) / high)
    });
    Some((bar, row, high))
}

/// The median of `heights`, the lower of the two middle ones for an even number; `None` for none.
fn common_height(heights: impl IntoIterator<Item = f64>) -> Option<f64> {
    let mut heights: Vec<f64> = heights.into_iter().collect();
    heights.sort_by(f64::total_cmp);
    let last = heights.len().checked_sub(1)?;
    heights.get(last / 2).copied()
}

/// The marks of the timeline `id` at `at` that hold the rows, in no order.
fn placed(reader: &Reader<'_>, page: u32, id: u32, at: &ShapeRef) -> Vec<Placed> {
    let mut found = Vec::new();
    for (id, at) in tied::tied(reader.doc(), page, at, id, Leader::Timeline) {
        let sheet = SheetRef::Shape(at.clone());
        let holds =
            tied::built_in(reader, &at) == Some("timeline.interim") && ROWS.iter().all(|row| held_number(reader, &sheet, &user(row)).is_some());
        let last = reader.doc().shape(&at).and_then(|mark| mark.children.len().checked_sub(1)).and_then(|last| u32::try_from(last).ok());
        let stand = Stand::read(reader, &at);
        if let Some(last) = last
            && holds
            && stand.size.1 > 0.0
            && [stand.pin.0, stand.pin.1, stand.size.1].iter().all(|n| n.is_finite())
        {
            let words = SheetRef::Shape(ShapeRef { owner: at.owner, path: at.path.iter().copied().chain([last]).collect() });
            found.push(Placed { id, at, words, stand });
        }
    }
    found
}

/// What the timeline at `at` says of its marks, which are `high` high; `over` says whether they stand upside down on it and whether they are read backwards along it.
fn bar(reader: &Reader<'_>, at: &ShapeRef, high: f64, over: (bool, bool)) -> Bar {
    let sheet = SheetRef::Shape(at.clone());
    let form = reader.resolver().resolve(&sheet, &prop("TimelineType")).and_then(|found| found.value.cell).and_then(|cell| cell.value.as_ref());
    let form = match form.map_or("", Value::text) {
        "Line" => Form::Line,
        "Ruler" => Form::Ruler,
        "Divided" => Form::Divided,
        "Cylindrical" => Form::Cylindrical,
        _ => Form::Block,
    };
    let code = |row: &str| held_number(reader, &sheet, &user(row));
    let across = |row: &str| match code(row) {
        Some(n) if n < 0.5 => Across::Upper,
        Some(n) if n < 1.5 => Across::Middle,
        _ => Across::Lower,
    };
    let tick = match code("InterimType") {
        Some(n) if (1.5..2.5).contains(&n) => Tick::Extended,
        Some(n) if (2.5..3.5).contains(&n) => Tick::Inside,
        Some(n) if (3.5..4.5).contains(&n) => Tick::Outside,
        _ => Tick::Line,
    };
    let bar_high = reader.number(&sheet, "Height") / high;
    Bar {
        form,
        tick,
        ticks: across("InterimLoc"),
        dates: across("InterimDateLoc"),
        high: if bar_high.is_finite() { bar_high.max(0.0) } else { 1.0 },
        is_upside_down: over.0,
        is_backwards: over.1,
        keeps_inside: REACH.iter().all(|row| code(row).is_some()),
    }
}

/// The values of [`ROWS`].
fn rows(dress: &Dress) -> [f64; 9] {
    let flag = |on: bool| if on { 1.0 } else { 0.0 };
    [dress.from, dress.to, flag(dress.is_twice), dress.at, dress.grows, dress.side, dress.off, dress.wide, flag(dress.is_hidden)]
}

/// The shares of `dress`, which are shares of the common height `common`, for the mark `mark` of its own height: a height above the lower edge keeps its place from the middle on the paper, a length its
/// length, and the growth of its date block is moved into `at` so that its words stand where those of the common height do.
fn fitted(reader: &Reader<'_>, mark: &Placed, dress: Dress, common: f64) -> Dress {
    let mark_height = mark.stand.size.1;
    if mark_height == common {
        return dress;
    }
    let share = common / mark_height;
    let level = |y: f64| 0.5 + (y - 0.5) * share;
    let mut own =
        Dress { from: level(dress.from), to: level(dress.to), at: level(dress.at), off: dress.off * share, wide: dress.wide * share, ..dress };
    let words = height(reader, &mark.words, dress.wide * common).unwrap_or(0.0);
    let common_block = (common * BLOCK).max(words);
    let own_block = (mark_height * BLOCK).max(words);
    own.at += dress.grows * (common_block - own_block) / (2.0 * mark_height);
    own
}

/// How far the dates and the ticks reach past the lower and the upper edge of the bar, in shares of its height.
fn reach<'a>(reader: &Reader<'_>, bar: &Bar, common: f64, row: impl Iterator<Item = (&'a Placed, &'a Dress)>) -> [f64; 2] {
    let (mut under, mut over) = (0.5_f64, 0.5_f64);
    for (mark, dress) in row {
        let words = if dress.is_hidden { 0.0 } else { (height(reader, &mark.words, dress.wide * common).unwrap_or(0.0) / common).max(BLOCK) };
        let other = if dress.is_twice { 1.0 - dress.from } else { dress.from };
        let ends = [dress.from, dress.to, other, dress.at + dress.grows * words];
        under = ends.iter().fold(under, |low, end| low.min(*end));
        over = ends.iter().fold(over, |top, end| top.max(*end));
    }
    let past = |far: f64| if bar.high > 0.0 { ((far - bar.high / 2.0) / bar.high).max(0.0) } else { 0.0 };
    let (under, over) = (past(0.5 - under), past(over - 0.5));
    if bar.is_upside_down { [over, under] } else { [under, over] }
}

/// Adds to `writes` the rows of the shape at `at` whose values are others than it holds, and to `ids` the shape when there are any.
fn write(
    reader: &Reader<'_>,
    (id, at): (u32, &ShapeRef),
    rows: impl Iterator<Item = (&'static str, f64)>,
    (writes, ids): (&mut Vec<(SheetRef, CellAddr, CellEdit)>, &mut Vec<u32>),
) {
    let sheet = SheetRef::Shape(at.clone());
    for (row, value) in rows {
        let addr = user(row);
        if !value.is_finite() || held_number(reader, &sheet, &addr).is_some_and(|held| (held - value).abs() <= SAME) {
            continue;
        }
        writes.push((sheet.clone(), addr, CellEdit::Value(Value::from_text(&number_text(value)))));
        ids.push(id);
    }
}

/// How high the words of the member `words` are in a block `wide` wide, its margins and all, in drawing units.
fn height(reader: &Reader<'_>, words: &SheetRef, wide: f64) -> Option<f64> {
    measured(reader.doc(), words, &format!("TEXTHEIGHT(TheText,{} in)", number_text(wide)))
}

/// What `formula` works out to on the member `words`; `None` for no number, and for words that take more than [`MEASURE_STEPS`].
fn measured(doc: &Document, words: &SheetRef, formula: &str) -> Option<f64> {
    let options = EvalOptions { operands: OperandMode::Cached, ..crate::measure::eval_options() };
    match evaluate_text_with(doc, words, None, formula, &options, &Budget::with_steps(MEASURE_STEPS)).result {
        EvalResult::Value(Calc::Number(size)) if size.stored.is_finite() => Some(size.stored),
        _ => None,
    }
}
