//! What a part of a structure holds where a theme colours it (`docs/commands/themes.md`): the call of the theme with DiaCraft's own colour as its default, and the Quick Style numbers by which the theme answers.
//!
//! `THEMEVAL("LineColor",RGB(89,89,89))` is what `THEMEVAL()` is to a plain shape, and the colour beside it is the answer where no theme is on: such a page looks as it does with the colour alone.

use diacraft_doc::{Cell, FormulaSlot, Section, Value};

use crate::formatting::Rgb;
use crate::stencil::{MasterSpec, orgchart};

/// The number that a part holds of its own when it asks the theme by this module, and that no structure of an earlier version holds.
pub(crate) const FILL_NUMBER: &str = "QuickStyleFillColor";

/// The cells that say which theme a sheet reads.
const SELECTION: [&str; 8] = [
    "ThemeIndex",
    "ColorSchemeIndex",
    "EffectSchemeIndex",
    "ConnectorSchemeIndex",
    "FontSchemeIndex",
    "EmbellishmentIndex",
    "VariationColorIndex",
    "VariationStyleIndex",
];

const BLACK: Rgb = Rgb(0, 0, 0);
const WHITE: Rgb = Rgb(255, 255, 255);

/// The end of a formula that takes the colour of another sheet's words.
const WORDS_THERE: &str = "!Char.Color";

/// Every colour that a cell asks for.
const ALL: [Asks; 5] = [Asks::Line, Asks::Fill, Asks::Words, Asks::Grey, Asks::PaleGrey];

/// Which colour of the theme a cell of a structure asks for: that of a line, a fill or words by the part's Quick Style, or the neutral grey between the theme's dark and its light colour, halfway or near the
/// light one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Asks {
    Line,
    Fill,
    Words,
    Grey,
    PaleGrey,
}

/// The Quick Style of a part of a structure: the place of its colour in the variant and of its style in the variant's styles, counted from 100, or the number of a style itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Quick {
    pub colour: u8,
    pub matrix: u8,
    /// Whether the words have the numbers too, as they do on a ground that the theme colours. On any other ground they keep the theme's dark colour, which the `Theme` style asks for.
    pub words: bool,
}

impl Quick {
    /// The numbers as cells, in the order of a file.
    pub(crate) fn cells(self) -> impl Iterator<Item = (&'static str, Cell)> {
        let shape = [
            ("QuickStyleLineColor", self.colour),
            (FILL_NUMBER, self.colour),
            ("QuickStyleLineMatrix", self.matrix),
            ("QuickStyleFillMatrix", self.matrix),
            ("QuickStyleEffectsMatrix", self.matrix),
        ];
        let words = [("QuickStyleFontColor", self.colour), ("QuickStyleFontMatrix", self.matrix)];
        let words = words.into_iter().filter(move |_| self.words);
        shape.into_iter().chain(words).map(|(name, number)| (name, Cell::constant(Value::from_text(&number.to_string()))))
    }
}

/// The formula of [`call`]. Both ends of a grey have `own` as their default, so the mix is `own` with no theme.
pub(crate) fn formula(asks: Asks, own: Rgb) -> String {
    let theme = |property: &str| format!("THEMEVAL(\"{property}\",{})", own.formula());
    let grey = |light: &str| format!("BLEND({},{},{light})", theme("Dark"), theme("Light"));
    match asks {
        Asks::Line => theme("LineColor"),
        Asks::Fill => theme("FillColor"),
        Asks::Words => theme("TextColor"),
        Asks::Grey => grey("0.5"),
        Asks::PaleGrey => grey("0.8"),
    }
}

/// The cell that shows the theme's colour, and `own` where no theme is on.
pub(crate) fn call(asks: Asks, own: Rgb) -> Cell {
    Cell::with_formula(&formula(asks, own), Some(Value::from_text(&own.hex())))
}

/// The cell of the words of a member that stand on the band of its group, the shape `group`: the colour of the group's own words. The theme answers a group for the fill it draws, and a member that draws
/// none for the paper.
pub(crate) fn words_of_the_group(group: u32, own: Rgb) -> Cell {
    Cell::with_formula(&format!("Sheet.{group}{WORDS_THERE}"), Some(Value::from_text(&own.hex())))
}

/// The colour that a cell of [`words_of_the_group`] was made with, on a sheet that no theme has reached.
pub(crate) fn colour_of_the_group(held: &Cell) -> Option<Rgb> {
    let group = held.formula.text()?.strip_prefix("Sheet.")?.strip_suffix(WORDS_THERE)?;
    group.parse::<u32>().ok()?;
    Rgb::parse(held.value.as_ref()?.text())
}

/// The colour that `held` shows with no theme, where it is a call of this module: the default that its formula names, whatever a theme answers now.
pub(crate) fn own_colour(held: &Cell) -> Option<Rgb> {
    let text = held.formula.text().filter(|text| text.starts_with("THEMEVAL(\"") || text.starts_with("BLEND(THEMEVAL(\""))?;
    let (numbers, _) = text.split_once(",RGB(")?.1.split_once(')')?;
    let mut channels = numbers.split(',').map(|n| n.parse::<u8>().ok());
    let own = Rgb(channels.next()??, channels.next()??, channels.next()??);
    ALL.into_iter().any(|asks| formula(asks, own) == text).then_some(own)
}

/// Whether the cell `name` says which theme a sheet reads or which of its entries.
pub(crate) fn is_number(name: &str) -> bool {
    name.starts_with("QuickStyle") || SELECTION.contains(&name)
}

/// Whether `spec` is a master of a structure of several parts: a card of an organization chart, or a frame that holds other shapes.
pub(crate) fn is_a_structure(spec: &MasterSpec) -> bool {
    spec.is_container() || orgchart::is_position(spec)
}

/// Whether a part's fill is the one that the theme gives, or `own` with no theme, as a formula: no longer where a person chose a colour.
fn still_asks(own: Rgb) -> String {
    format!("FillForegnd={}", formula(Asks::Fill, own))
}

/// The `FillPattern` of a heading that is open with no theme and takes the theme's fill, and with `for_words` only while the part has words. A colour that a person chose shows with a theme and with none.
///
/// Only a theme gives two calls with different defaults one colour, so the inner comparison is false with none. A call of the pattern itself tells nothing: it keeps its default under a theme too.
/// With `for_words` the question about the words stands outermost: 0 with no words, and the colour's answer with words.
pub(crate) fn pattern_of_the_theme(own: Rgb, for_words: bool) -> Cell {
    let another = if own == BLACK { WHITE } else { BLACK };
    let theme = format!("IF({},1,0)", still_asks(another));
    let filled = format!("IF({},{theme},1)", still_asks(own));
    let formula = if for_words { format!("IF(LEN(SHAPETEXT(TheText))=0,0,{filled})") } else { filled };
    Cell::with_formula(&formula, Some(Value::from_text("0")))
}

/// The `NoFill` of the body of a part with such a heading: a theme leaves the body open, and a colour that a person chose fills it with the heading. **White is what the theme answers with none**, so a command that gives a
/// colour writes a plain 0 in its place ([`is_open_body`], [`holds_a_colour_of_a_person`]).
pub(crate) fn open_body(own: Rgb) -> Cell {
    Cell::with_formula(&still_asks(own), Some(Value::from_text("1")))
}

/// Whether `held` is the formula of [`open_body`].
pub(crate) fn is_open_body(held: &Cell) -> bool {
    held.formula.text().is_some_and(|text| text.starts_with("FillForegnd=THEMEVAL("))
}

/// Whether `held` is the formula of [`pattern_of_the_theme`], in the form that asks about the words outermost or in the form that an earlier version wrote.
pub(crate) fn is_pattern_of_the_theme(held: &Cell) -> bool {
    held.formula.text().is_some_and(|text| {
        text.starts_with("IF(FillForegnd=THEMEVAL(") || text.starts_with("IF(LEN(SHAPETEXT(TheText))=0,0,IF(FillForegnd=THEMEVAL(")
    })
}

/// Whether the outline of a part, its `Geometry` sections, holds a colour that a person gave: the bar of a heading for a theme comes first and takes no line, and a body after it takes its fill by a plain 0.
pub(crate) fn holds_a_colour_of_a_person<'a>(mut outline: impl Iterator<Item = &'a Section>) -> bool {
    let is = |section: &Section, name: &str, number: f64| {
        let held = section.cells.get(name).filter(|cell| cell.formula.text().is_none());
        held.and_then(|cell| cell.value.as_ref()).and_then(Value::number) == Some(number)
    };
    outline.next().is_some_and(|bar| is(bar, "NoLine", 1.0)) && outline.any(|body| is(body, "NoFill", 0.0) && is(body, "NoLine", 0.0))
}

/// Gives `section`, a body with [`open_body`] made for a part whose `FillForegnd` is `fill`, the value that its formula has there.
pub(crate) fn fill_the_body(section: &mut Section, fill: &Cell) {
    if own_colour(fill).is_none()
        && let Some(open) = section.cells.get("NoFill").filter(|cell| is_open_body(cell))
    {
        let filled = Cell { value: Some(Value::from_text("0")), ..open.clone() };
        section.cells.put("NoFill", filled);
    }
}

/// Whether `held` is the colour `own` as DiaCraft writes a colour of its own, and a person's too: the colour alone or `RGB` of its three numbers. A call, any other formula and another colour are not.
pub(crate) fn holds_only(held: &Cell, own: Rgb) -> bool {
    let value = held.value.as_ref().map(Value::text);
    match &held.formula {
        FormulaSlot::Absent => value.is_some_and(|value| value.eq_ignore_ascii_case(&own.hex())),
        FormulaSlot::Local(formula) => {
            let plain: String = formula.source.chars().filter(|c| !c.is_whitespace()).collect();
            plain.eq_ignore_ascii_case(&own.formula())
        }
        _ => false,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/model/theme_call/tests.rs"]
mod tests;
