//! Where the words of a built-in master stand. A master's tables say where its block is; two things stand before them.
//!
//! * A spec that reads a group with no words of its own reads its block as a pin at 0 and a size of 0 by 0: the cells it lacks read 0. That is no place
//!   ([`no_block_read`]): the words stay on the whole shape, or follow the handle that moves them ([`moves_the_words`], [`words_at_handle`]).
//! * Where the block of a master breaks a word, lets a line of the figure cross its words or lets them stand outside the part, [`table::PLACES`] puts
//!   them elsewhere, wider, smaller or narrower, after every other pass ([`apply`]).

mod block;
mod table;

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Sheet, TextPart, Value};

use block::{Block, Side};

use crate::stencil::build::put_cell as put;
use crate::stencil::family_general::figure::{mm, mm_member};
use crate::stencil::number_text;

const MM_PER_INCH: f64 = 25.4;

/// The four margins of a block, in the order of [`Place::margins_pt`].
const MARGINS: [&str; 4] = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"];

/// How deep a master's members go.
const DEPTH: u8 = 8;

/// Which shapes of a master a row of the table is for.
#[derive(Clone, Copy, Debug)]
pub(super) enum Of {
    /// Every shape with words.
    Every,
    /// The shapes whose words are these.
    Said(&'static str),
    /// The shapes whose words are a number.
    Number,
    /// The shapes whose words hold a field, which shows what it works out.
    Field,
}

/// One change to the words of a master.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    pub master: &'static str,
    pub of: Of,
    pub block: Option<Block>,
    /// The local pin alone, as shares of the block: the words stand beside the pin the tables give.
    pub local: Option<(f64, f64)>,
    /// Left, right, top and bottom, in points.
    pub margins_pt: Option<[f64; 4]>,
    pub size_pt: Option<f64>,
    /// `FontScale`: the width of the letters as a share of their own, where the words keep their size and must be narrower.
    pub narrow: Option<f64>,
    /// `HorzAlign` and `VerticalAlign`.
    pub align: Option<(u8, u8)>,
    /// `TextBkgnd`: a ground of its own colour behind the lines, which a line of the figure under them does not cross.
    pub ground: Option<&'static str>,
    /// The words the shape shows instead.
    pub says: Option<&'static str>,
    /// Whether the words stand level on the page, however the line they belong to runs.
    pub level: bool,
    /// Whether words that a person writes widen the block: it is as wide as the row says, or as they are, whichever is more. The row's length
    /// holds the master's own words, also where their measure at the building of the master is short.
    pub grows: bool,
    /// Whether the words stand past the end of a line, on the side it points to, so that they are clear of it whichever way it runs
    /// ([`stand_past_the_end`]). The row says how the words are aligned.
    pub past_end: bool,
}

impl Place {
    pub(super) const NONE: Place = Place {
        master: "",
        of: Of::Every,
        block: None,
        local: None,
        margins_pt: None,
        size_pt: None,
        narrow: None,
        align: None,
        ground: None,
        says: None,
        level: false,
        grows: false,
        past_end: false,
    };
}

/// Whether the numbers of a block (pin x and y, width and height, as shares) are those of a group that shows no words of its own.
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) fn no_block_read(numbers: &[f64]) -> bool {
    numbers.iter().take(4).all(|n| n.abs() < 1e-9)
}

/// Whether a handle's tip says that it moves the words.
pub(in crate::stencil) fn moves_the_words(tip: &str) -> bool {
    tip.eq_ignore_ascii_case("Reposition Text") || tip == "Move Text Block"
}

/// Binds the block of `shape` to the handle in the `Control` row `row`: its pin follows the handle and its sides are what the words need.
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) fn words_at_handle(shape: &mut Shape, row: &str) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, formula) in [
        ("TxtPinX", format!("Controls.{row}")),
        ("TxtPinY", format!("Controls.{row}.Y")),
        ("TxtWidth", "TEXTWIDTH(TheText)".to_owned()),
        ("TxtHeight", "TEXTHEIGHT(TheText,TxtWidth)".to_owned()),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ] {
        put(sheet, &CellAddr::direct(name), Cell::with_formula(&formula, None).with_unit("IN"));
    }
}

/// Whether a row of the table places the words of the master `id` by a block or a local pin, which the drop of a line must not write its own block
/// over.
pub(crate) fn places_block(id: &str) -> bool {
    table::PLACES.iter().any(|place| place.master == id && (place.block.is_some() || place.local.is_some()))
}

/// Changes the words of the master `id` as [`table::PLACES`] says, in the shape and its members. Returns whether anything changed: the cached values
/// then have to be worked out again.
pub(in crate::stencil) fn apply(id: &str, shape: &mut Shape) -> bool {
    let mut changed = false;
    for place in table::PLACES.iter().filter(|place| place.master == id) {
        changed |= put_in(place, shape, 0);
    }
    changed
}

fn put_in(place: &Place, shape: &mut Shape, depth: u8) -> bool {
    let mut changed = false;
    if matches(place.of, shape) {
        write(place, shape, depth > 0);
        changed = true;
    }
    if depth >= DEPTH {
        return changed;
    }
    for at in 0..shape.children.len() {
        if let Some(member) = shape.children.get_mut(at) {
            changed |= put_in(place, Arc::make_mut(member), depth + 1);
        }
    }
    changed
}

/// The characters a shape holds, and whether it holds a field.
fn words_of(shape: &Shape) -> (String, bool) {
    let parts = shape.text.as_deref().map_or(&[][..], |text| text.parts.as_slice());
    let chars = parts.iter().filter_map(|part| match part {
        TextPart::Chars(chars) => Some(chars.as_ref()),
        _ => None,
    });
    let field = parts.iter().any(|part| matches!(part, TextPart::Fld { .. }));
    (chars.collect(), field)
}

fn matches(of: Of, shape: &Shape) -> bool {
    let (words, field) = words_of(shape);
    match of {
        Of::Every => !words.is_empty() || field,
        Of::Said(said) => words == said,
        Of::Number => !words.is_empty() && words.chars().all(|c| c.is_ascii_digit()),
        Of::Field => field,
    }
}

/// Writes what the row changes on `shape`, a `member` of the master or its top shape: a length of paper follows the drop scale of the group.
fn write(place: &Place, shape: &mut Shape, member: bool) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let formula = |formula: &str| Cell::with_formula(formula, None);
    if let Some(block) = place.block {
        let side = |of: &str, side: Side| match side {
            Side::Share(share) => format!("{of}*{}", number_text(share)),
            Side::Across(share) => format!("{}*{}", if of == "Width" { "Height" } else { "Width" }, number_text(share)),
            Side::Inches(inches) => (if member { mm_member } else { mm })(inches * MM_PER_INCH),
        };
        let width = side("Width", block.width);
        let width = if place.grows { format!("MAX({width},TEXTWIDTH(TheText))") } else { width };
        for (name, text) in [
            ("TxtPinX", format!("Width*{}", number_text(block.pin.0))),
            ("TxtPinY", format!("Height*{}", number_text(block.pin.1))),
            ("TxtWidth", width),
            ("TxtHeight", side("Height", block.height)),
            ("TxtLocPinX", format!("TxtWidth*{}", number_text(block.local.0))),
            ("TxtLocPinY", format!("TxtHeight*{}", number_text(block.local.1))),
        ] {
            put(sheet, &CellAddr::direct(name), formula(&text).with_unit("IN"));
        }
        let angle = if block.degrees == 0.0 { "0".to_owned() } else { format!("{} deg", number_text(block.degrees)) };
        put(sheet, &CellAddr::direct("TxtAngle"), formula(&angle));
    }
    if place.level {
        put(sheet, &CellAddr::direct("TxtAngle"), formula("-Angle"));
    }
    if let Some((x, y)) = place.local {
        put(sheet, &CellAddr::direct("TxtLocPinX"), formula(&format!("TxtWidth*{}", number_text(x))).with_unit("IN"));
        put(sheet, &CellAddr::direct("TxtLocPinY"), formula(&format!("TxtHeight*{}", number_text(y))).with_unit("IN"));
    }
    if place.past_end {
        stand_past_the_end(sheet, matches!(place.align, Some((0, _))));
    }
    if let Some(margins) = place.margins_pt {
        for (name, pt) in MARGINS.into_iter().zip(margins) {
            put(sheet, &CellAddr::direct(name), formula(&format!("{} pt", number_text(pt))).with_unit("PT"));
        }
    }
    if let Some(pt) = place.size_pt {
        let size = Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT");
        put(sheet, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"), size);
    }
    if let Some(share) = place.narrow {
        let width = Cell::constant(Value::from_text(&number_text(share)));
        put(sheet, &CellAddr::in_row("Character", None, RowKey::Ix(0), "FontScale"), width);
    }
    if let Some((horizontal, vertical)) = place.align {
        let constant = |n: u8| Cell::constant(Value::from_text(&n.to_string()));
        put(sheet, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"), constant(horizontal));
        put(sheet, &CellAddr::direct("VerticalAlign"), constant(vertical));
    }
    if let Some(ground) = place.ground {
        put(sheet, &CellAddr::direct("TextBkgnd"), formula(ground));
    }
    if let Some(words) = place.says
        && let Some(text) = shape.text.as_mut()
    {
        Arc::make_mut(text).parts = vec![TextPart::Chars(Arc::from(words))];
    }
}

/// The local pin of words that stand past the end of a level block's line: the edge of the letters that faces the line lands on that end, to the side of it the line points. The block's pin is
/// at 0 of the height, and the line runs at half of it, so the local pin is carried from the one to the other. `left`: the letters start at the block's left side, else they are centered in it.
fn stand_past_the_end(sheet: &mut Sheet, left: bool) {
    let (wide, high) = ("TEXTWIDTH(TheText)", "TEXTHEIGHT(TheText,TxtWidth)");
    let (ahead, behind, middle) = if left {
        ("0".to_owned(), wide.to_owned(), format!("{wide}*0.5"))
    } else {
        (format!("(TxtWidth-{wide})*0.5"), format!("(TxtWidth+{wide})*0.5"), "TxtWidth*0.5".to_owned())
    };
    let x = format!("IF(COS(Angle)>0.38,{ahead},IF(COS(Angle)<-0.38,{behind},{middle}))+SIN(Angle)*Height*0.5");
    let y = format!("IF(SIN(Angle)>0.38,(TxtHeight-{high})*0.5,IF(SIN(Angle)<-0.38,(TxtHeight+{high})*0.5,TxtHeight*0.5))-COS(Angle)*Height*0.5");
    for (name, text) in [("TxtLocPinX", x), ("TxtLocPinY", y)] {
        put(sheet, &CellAddr::direct(name), Cell::with_formula(&text, None).with_unit("IN"));
    }
}

#[cfg(all(test, feature = "stencil-tables"))]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/model/word_places/tests.rs"]
mod tests;
