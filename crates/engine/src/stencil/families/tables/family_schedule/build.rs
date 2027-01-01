//! The finisher of the Schedule stencils: what a master's shape holds besides what the generic build gives it (modelled on the Business visual finisher).
//!
//! * **Drawing** (ours): a master is drawn on the General batch's pen (`family_general::figure`): its own geometry, its connection points and control handles as its spec records them
//!   (M7, M8), its locks (M9) and its members. The figure is the stencil's drawing, written from the spec's words (M18).
//! * **Words** (M6): the words of a group stand on its last member, which typing goes to (`IsTextEditTarget` 0 on the group): a member the drawing names, or else one of
//!   our own over the whole box that paints nothing. The shape or member that holds the words takes the text size and the alignment M6 records. A placeholder sentence of the reference is
//!   never copied (each spec's E1): such a master shows no words.
//! * **Look** (M13): the line weight, the line pattern and the fill pattern the tester read are the master's own cells; the colours are the theme's and DiaCraft's palette.
//! * **Hidden rows** (M10): a Shape Data row the spec marks hidden holds `Invisible` 1.
//! * **Menu rows** (M11): a row the spec shows in a submenu holds `FlyoutChild` 1, and one with a separator above it `BeginGroup` 1. A row that turns on what a drop leaves off holds `Checked` 0, so that
//!   its tick follows.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, SectionKey, Shape, ShapeType, Text, TextPart, Value};

use super::spec::{Extra, Words};
use super::{Draw, masters};
use crate::draw::actions::Behaviour;
use crate::stencil::build::put_shape_cell as put;
use crate::stencil::family_general::figure::{self, Facts, Member, Path, Pen};
use crate::stencil::{MASTER_SHAPE_ID, MasterSpec, Outline, Units, number_text};

/// What a drawing function writes: the General batch's pen, and which member takes the words typed on the group.
pub(super) struct Figure {
    pub pen: Pen,
    /// The place of the member that takes the words, among the members; `None` gives the group a member of its own for them.
    pub text_member: Option<usize>,
    /// The colour of the words, a formula, where the drawing gives one.
    pub text_colour: Option<&'static str>,
    /// The line weight in points and the line pattern, where the drawing's own look differs from what the spec records (M18 over M13).
    pub line: Option<(f64, u8)>,
    /// The fill pattern, where the drawing's own look differs from what the spec records.
    pub fill_pattern: Option<u8>,
    /// The drawing writes the line ends itself (a timeline's arrowheads follow its menu).
    pub own_arrows: bool,
    /// The horizontal and the vertical alignment of the words, formulas, where they follow the drawing.
    pub alignment: Option<[String; 2]>,
    /// The `User` rows that the drawing reads besides those of the catalogue, each with its number or its formula.
    pub rows: Vec<(&'static str, String)>,
    /// The place of the member that shows the dates, where they have a block of their own.
    pub dates: Option<usize>,
}

impl Figure {
    /// Adds a member, which takes the words typed on the group.
    pub(super) fn text_member(&mut self, member: Member) {
        self.text_member = Some(self.pen.members.len());
        self.pen.member(member);
    }
}

/// A cell holding a number with no unit.
pub(super) fn number(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A cell holding the number that `text` says, or the formula that it is.
fn number_or_formula(text: &str) -> Cell {
    text.parse().map_or_else(|_| Cell::with_formula(text, None), number)
}

/// A length in inches shown in points (a line weight, a text size).
pub(super) fn points(pt: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT")
}

/// The words a master shows, as the spec says them: a placeholder sentence is left out, and a field is the drawing's.
fn words_of(words: Words) -> Option<&'static str> {
    match words {
        Words::Plain(text) => Some(text),
        Words::None | Words::Field | Words::Hint => None,
    }
}

/// A member over the whole box of the group that paints nothing and holds the group's words: its path is the box, with no fill and no line, so that a file that draws a member
/// with no figure as a box draws nothing here either.
pub(super) fn words_member(name: &'static str) -> Member {
    let mut path = Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    path.fill = false;
    path.stroke = false;
    Member::new(name, vec![path])
}

/// Puts the member that takes the words last, so that it is on top and is the one typing reaches, and gives it the group's words.
fn words_last(fig: &mut Figure, extra: &Extra) {
    let at = match fig.text_member {
        Some(at) if at < fig.pen.members.len() => at,
        _ => {
            fig.pen.member(words_member("Text"));
            fig.pen.members.len() - 1
        }
    };
    let mut member = fig.pen.members.remove(at);
    if member.text.is_none() {
        member.text = words_of(extra.words);
    }
    fig.pen.members.push(member);
    fig.text_member = Some(fig.pen.members.len() - 1);
}

/// Draws the master and gives it what the spec records besides its figure.
pub(super) fn finish(spec: &MasterSpec, facts: &'static Facts, extra: &'static Extra, draw: Draw, units: Units, shape: &mut Shape) {
    let routed = matches!(spec.outline, Outline::Connector(_));
    let mut colour = None;
    let mut line = None;
    let mut fill = None;
    let mut own_arrows = false;
    let mut alignment = None;
    let mut dates = None;
    if !routed {
        let mut fig = Figure {
            pen: Pen::new(facts).on(units),
            text_member: None,
            text_colour: None,
            line: None,
            fill_pattern: None,
            own_arrows: false,
            alignment: None,
            rows: Vec::new(),
            dates: None,
        };
        draw(facts, extra, &mut fig);
        if fig.pen.members.is_empty() {
            if let Some(words) = words_of(extra.words) {
                fig.pen.words(words);
            }
        } else {
            words_last(&mut fig, extra);
        }
        if extra.text_locked {
            fig.pen.number("LockTextEdit", 1.0);
        }
        colour = fig.text_colour;
        line = fig.line;
        fill = fig.fill_pattern;
        own_arrows = fig.own_arrows;
        alignment = fig.alignment;
        dates = fig.dates;
        figure::apply(fig.pen, shape);
        for (row, value) in fig.rows {
            put(shape, &CellAddr::in_row("User", None, RowKey::name(row), "Value"), number_or_formula(&value));
        }
        figure::frame(facts, units, shape);
    }
    style(extra, routed, own_arrows, line, fill, shape);
    let group = shape.kind == ShapeType::Group && !shape.children.is_empty();
    if group {
        put(shape, &CellAddr::direct("IsTextEditTarget"), number(0.0));
        let last = shape.children.len() - 1;
        for place in dates.into_iter().chain([last]) {
            if let Some(member) = shape.children.get_mut(place) {
                text_format(extra, colour, alignment.as_ref(), Arc::make_mut(member));
            }
        }
    } else {
        text_format(extra, colour, alignment.as_ref(), shape);
    }
    if routed {
        // A routed connector is the connector's build: its locks are written here (M9).
        for lock in facts.locks {
            put(shape, &CellAddr::direct(lock), number(1.0));
        }
    }
    if routed && let Some(words) = words_of(extra.words) {
        shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
    }
    if matches!(extra.obj, 1 | 2 | 4 | 12) && !routed {
        put(shape, &CellAddr::direct("ObjType"), number(f64::from(extra.obj)));
    }
    if extra.glue != 0 {
        put(shape, &CellAddr::direct("GlueType"), number(f64::from(extra.glue)));
    }
    hide_data(extra, shape);
    menu_flags(extra, shape);
    unticked(spec, shape);
    debug_assert_eq!(shape.id, MASTER_SHAPE_ID);
}

/// The line, the fill and the rounding the tester read. A routed connector's line is its look's.
fn style(extra: &Extra, routed: bool, own_arrows: bool, own: Option<(f64, u8)>, fill: Option<u8>, shape: &mut Shape) {
    let style = &extra.style;
    if !routed {
        let (weight, pattern) = own.unwrap_or((style.line_pt, style.line_pattern));
        put(shape, &CellAddr::direct("LineWeight"), points(weight));
        put(shape, &CellAddr::direct("LinePattern"), number(f64::from(pattern)));
        if !own_arrows {
            put(shape, &CellAddr::direct("BeginArrow"), number(f64::from(style.begin_arrow)));
            put(shape, &CellAddr::direct("EndArrow"), number(f64::from(style.end_arrow)));
        }
    }
    // A one-dimensional master paints no fill of its own (`connector_default_fill`), but for one whose drawing says it fills: a timeline's bar.
    let one_d = shape.sheet.cells.has_end("BeginX");
    let pattern = fill.unwrap_or(if one_d && !routed { 0 } else { style.fill_pattern });
    put(shape, &CellAddr::direct("FillPattern"), number(f64::from(pattern)));
    if style.rounding_mm > 0.0 {
        // The radius of a corner follows the drop factor.
        let radius = format!("{}*IF(DropOnPageScale>0,DropOnPageScale,1)", number_text(style.rounding_mm / 25.4));
        put(shape, &CellAddr::direct("Rounding"), Cell::with_formula(&radius, None).with_unit("MM"));
    }
}

/// The text size and the alignment M6 records, or the `alignment` of the drawing's own, on the shape that holds the words.
fn text_format(extra: &Extra, colour: Option<&str>, alignment: Option<&[String; 2]>, shape: &mut Shape) {
    put(shape, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"), points(extra.text_pt));
    if let Some(colour) = colour {
        put(shape, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"), Cell::with_formula(colour, None));
    }
    let [across, down] = match alignment {
        Some([across, down]) => [number_or_formula(across), number_or_formula(down)],
        None => [number(f64::from(extra.align.0)), number(f64::from(extra.align.1))],
    };
    put(shape, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"), across);
    put(shape, &CellAddr::direct("VerticalAlign"), down);
    if let Some(margins) = extra.margins {
        for (cell, pt) in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].into_iter().zip(margins) {
            put(shape, &CellAddr::direct(cell), points(pt));
        }
    }
}

/// `Invisible` 1 on the Shape Data rows the spec marks hidden.
fn hide_data(extra: &Extra, shape: &mut Shape) {
    for row in extra.hidden_data {
        let held = shape.sheet.section(&SectionKey::new("Property", None)).is_some_and(|section| section.row(&RowKey::name(row)).is_some());
        if held {
            put(shape, &CellAddr::in_row("Property", None, RowKey::name(row), "Invisible"), Cell::constant(Value::from_text("1")).with_unit("BOOL"));
        }
    }
}

/// `FlyoutChild` and `BeginGroup` of the menu rows the spec shows in a submenu or under a separator.
fn menu_flags(extra: &Extra, shape: &mut Shape) {
    for (row, flyout, separator) in extra.menu_flags {
        let held = shape.sheet.section(&SectionKey::new("Actions", None)).is_some_and(|section| section.row(&RowKey::name(row)).is_some());
        if !held {
            continue;
        }
        for (cell, on) in [("FlyoutChild", *flyout), ("BeginGroup", *separator)] {
            if on {
                put(shape, &CellAddr::in_row("Actions", None, RowKey::name(row), cell), Cell::constant(Value::from_text("1")).with_unit("BOOL"));
            }
        }
    }
}

/// `Checked` 0 on the menu rows that turn a value on and that a drop leaves off: a tick follows a choice in the cell that its row holds.
fn unticked(spec: &MasterSpec, shape: &mut Shape) {
    let Some((_, catalog)) = masters::CATALOG.iter().find(|(identity, _)| *identity == spec.identity) else { return };
    for row in catalog.actions.iter().filter(|row| !row.checked && matches!(row.does, Some(Behaviour::Toggle { .. }))) {
        put(shape, &CellAddr::in_row("Actions", None, RowKey::name(row.row), "Checked"), Cell::constant(Value::from_text("0")).with_unit("BOOL"));
    }
}
