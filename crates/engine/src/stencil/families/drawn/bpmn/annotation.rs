//! The figure of BPMN's Text Annotation: a callout that holds its words itself, with an open bracket and a dotted
//! leader as its two members.
//!
//! **The leader is a member of its own**, for a shape has one line pattern: it stays dotted whatever a theme or a format gives the note (M13). It ends
//! at `Scratch` row `IX` 0, where the callouts of the gallery end theirs, and the yellow handle stands there (M8).
//!
//! `User.Side` says which side of the words the bracket stands on: 1 the top, 2 the bottom, 3 the left, 4 the right. It is the one
//! `User.Orientation` names, or for its 0, Automatic, the left while the note is tied to nothing and the side that faces the end once it is (M12, M18).
//!
//! The height is a `BOUND` whose least is what the words need while `User.ResizeWithText` is on. A resize writes its first argument, so the note goes
//! back to the height a person gave it when the words need less, or when the item is off.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Value};

use super::{FULL, TEN, lines, marks, member, tables};
use crate::stencil::build::{put_cell, put_shape_cell};
use crate::stencil::callout::{TIP_X, TIP_Y};
use crate::stencil::group_master::{Factor, MemberSpec, drop_factor};
use crate::stencil::{Co, Dress, Flag, OwnedPath, TextBox, TextSpec, fh, fk, fw, length, number_text, plain};

/// The master.
const ID: &str = "bpmn.text-annotation";

/// The length of an arm of a bracket on the left or the right, as a share of the width: 0.094 inch as it is dropped.
const ARM_SHARE: f64 = 0.09375;
/// The length of an arm of a bracket at the top or the bottom, in inches: a share of a height that follows the words would grow with them.
const ARM: f64 = 0.09375;

/// The least height, in inches (M5, M9).
const LEAST: f64 = 0.3125;
/// The most height a `BOUND` lets through, in inches: more than any page.
const MOST: &str = "1000000 in";

/// How far to the left of the middle of the note and below it the leader ends on a drop, in inches (M8: at -0.375 of the width and -0.512 of the height).
const END: (f64, f64) = (0.875, 0.316_25);

/// The row of the yellow handle, and its tip (M8).
const HANDLE: &str = "Association";
const HANDLE_TIP: &str = "Create Association";

/// What the words need at the width of their block, their margins with them.
const WORDS: &str = "TEXTHEIGHT(TheText,TxtWidth)";

/// The place of the leader among the members.
const LEADER: usize = 1;

/// The side of the bracket: the one Orientation names, else the side that faces the end of the leader of a note that is tied (`Scratch` row `IX` 0 holds the way to the shape it is tied to,
/// and noughts while it is tied to none), else the left. The end is compared with the box as shares of it, so that a flat note turns to a shape under it at once.
pub(super) const SIDE: &str = concat!(
    "IF(User.Orientation>0,User.Orientation,IF(ABS(Scratch.A1)+ABS(Scratch.B1)+Scratch.C1>0,",
    "IF(ABS(Scratch.X1-LocPinX)*Height>=ABS(Scratch.Y1-LocPinY)*Width,IF(Scratch.X1>LocPinX,4,3),IF(Scratch.Y1>LocPinY,1,2)),3))"
);
/// Whether the leader ends inside the box, over the words: then none is drawn.
pub(super) const IS_END_INTERIOR: &str = "AND(Scratch.X1>=0,Scratch.X1<=Width,Scratch.Y1>=0,Scratch.Y1<=Height)";

/// The block of the words as it is dropped, to the right of the bracket. [`block_cells`] moves it off a bracket on another side.
pub(super) const TEXT: TextBox = TextBox { x: 0.1, y: 0.0, w: 0.9, h: 1.0 };

/// The note: "Text" on a drop, in 10 pt (M6). Its members are what a route goes round (M12).
pub(super) static DRESS: Dress = Dress {
    data: &tables::DATA_TEXT_ANNOTATION,
    text: TextSpec::Plain("Text"),
    chars: TEN,
    line_weight_pt: Some(0.72),
    locks: &[("LockCalcWH", 1.0)],
    select_mode: Some(1),
    text_edit_target: Some(true),
    obj_type: Some(8),
    ..Dress::NONE
};
/// The bracket has the box of the note and stands in the way of a route.
static BRACKET_DRESS: Dress = Dress { line_weight_pt: Some(0.72), obj_type: Some(1), ..Dress::NONE };
/// The leader is dotted, as an Association is, and stands in no route's way (M13).
static LEADER_DRESS: Dress = Dress { line_weight_pt: Some(0.72), line_pattern: Some(Flag::Formula("GUARD(3)")), obj_type: Some(4), ..Dress::NONE };

/// The members. Both have the box of the note, so that the group's frame is the box of its members, which an `.odg` keeps.
pub(super) static MEMBERS: [MemberSpec; 2] =
    [member("Bracket", FULL, marks(bracket), &BRACKET_DRESS), member("Leader", FULL, marks(leader), &LEADER_DRESS)];

/// The bracket on each of the four sides, all but one of them hidden.
fn bracket() -> Vec<OwnedPath> {
    let (z, w, h) = (fw(0.0), fw(1.0), fh(1.0));
    let (near, far) = (fw(ARM_SHARE), fw(1.0 - ARM_SHARE));
    let (low, high): (Co, Co) = (fk(ARM), h.plus(fk(-ARM)));
    vec![
        lines(false, "Sheet.5!User.Side<>1", &[(z, high), (z, h), (w, h), (w, high)]),
        lines(false, "Sheet.5!User.Side<>2", &[(z, low), (z, z), (w, z), (w, low)]),
        lines(false, "Sheet.5!User.Side<>3", &[(near, h), (z, h), (z, z), (near, z)]),
        lines(false, "Sheet.5!User.Side<>4", &[(far, h), (w, h), (w, z), (far, z)]),
    ]
}

/// The leader's path, drawn while it is not hidden and its end is off the words. [`leader_ends`] writes where it begins and ends, which no share of the box says.
fn leader() -> Vec<OwnedPath> {
    vec![lines(false, "OR(Sheet.5!User.HideLeader,Sheet.5!User.IsEndInterior)", &[(fw(0.0), fh(0.5)), (fw(0.0), fh(0.0))])]
}

/// Writes what the tables have no words for: the end of the leader, the yellow handle on it, the leader itself, and the height that follows the words.
pub(in crate::stencil) fn finish(id: &str, shape: &mut Shape) {
    if id != ID {
        return;
    }
    end_cells(shape);
    handle_cells(shape);
    height_cells(shape);
    block_cells(shape);
    leader_ends(shape);
}

/// A length a formula gives, which the master's build works out.
fn formula(text: &str) -> Cell {
    Cell::with_formula(text, None).with_unit("IN")
}

/// The end of the leader of a note tied to nothing. It is told from the pin, which stays where it is while the words make the note higher.
fn end_cells(shape: &mut Shape) {
    let factor = drop_factor(Factor::Shape);
    let away = |pin: &str, inches: f64| formula(&format!("{pin}-{}*{factor}", number_text(inches)));
    let cells = [("A", length(0.0)), ("B", length(0.0)), ("C", plain(0.0)), ("X", away("LocPinX", END.0)), ("Y", away("LocPinY", END.1))];
    for (name, cell) in cells {
        put_shape_cell(shape, &CellAddr::in_row("Scratch", None, RowKey::Ix(0), name), cell);
    }
}

/// The yellow handle, bound to the end of the leader. A drag of it ties the note or puts the end at a place (`draw/callouts/leader.rs`).
fn handle_cells(shape: &mut Shape) {
    let cells = [
        ("X", formula(TIP_X)),
        ("Y", formula(TIP_Y)),
        ("XDyn", formula(&format!("Controls.{HANDLE}"))),
        ("YDyn", formula(&format!("Controls.{HANDLE}.Y"))),
        ("XCon", plain(0.0)),
        ("YCon", plain(0.0)),
        ("CanGlue", plain(1.0).with_unit("BOOL")),
        ("Prompt", Cell::constant(Value::from_text(HANDLE_TIP)).with_unit("STR")),
    ];
    for (name, cell) in cells {
        put_shape_cell(shape, &CellAddr::in_row("Control", None, RowKey::name(HANDLE), name), cell);
    }
}

/// The height that follows the words. A resize writes the first argument of its `BOUND`, and the least height is what the words need while Resize with Text is on.
fn height_cells(shape: &mut Shape) {
    let least = format!("{}*{}", number_text(LEAST), drop_factor(Factor::Shape));
    let height = format!("BOUND({least},0,FALSE,MAX({least},IF(User.ResizeWithText,{WORDS},0)),{MOST})");
    put_shape_cell(shape, &CellAddr::direct("Height"), formula(&height));
}

/// The block of the words stands off the side of the bracket. Its width is one for each side: the height is reckoned from it, and the side from the height.
fn block_cells(shape: &mut Shape) {
    put_shape_cell(shape, &CellAddr::direct("TxtPinX"), formula("Width*IF(User.Side=3,0.55,IF(User.Side=4,0.45,0.5))"));
}

/// The leader goes from the middle of the bracket's side to the end.
fn leader_ends(shape: &mut Shape) {
    let Some(leader) = shape.children.get_mut(LEADER) else { return };
    let sheet = Arc::make_mut(&mut Arc::make_mut(leader).sheet);
    let begin = (
        "Sheet.5!Width*IF(Sheet.5!User.Side=3,0,IF(Sheet.5!User.Side=4,1,0.5))",
        "Sheet.5!Height*IF(Sheet.5!User.Side=1,1,IF(Sheet.5!User.Side=2,0,0.5))",
    );
    let end = (format!("Sheet.5!{TIP_X}"), format!("Sheet.5!{TIP_Y}"));
    for (row, x, y) in [(1, begin.0, begin.1), (2, end.0.as_str(), end.1.as_str())] {
        put_cell(sheet, &CellAddr::in_row("Geometry", Some(0), RowKey::Ix(row), "X"), formula(x));
        put_cell(sheet, &CellAddr::in_row("Geometry", Some(0), RowKey::Ix(row), "Y"), formula(y));
    }
}
