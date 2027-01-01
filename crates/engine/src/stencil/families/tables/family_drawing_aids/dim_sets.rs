//! The sets of dimensions: the three baselines and the two multi-ordinates (S-R10, our own drawing). A set measures from one begin to four ends. The first end is
//! the shape's own, and the second to the fourth are its first three handles.
//!
//! **A further dimension shows only while its handle stands past the end of the first**, and then with its lines and its own number. Each keeps the level of its handle, whatever its length and
//! whichever of the others show. The shape holds the figure, the handles and the first number, which is its text. A shape has one text, so a member holds each further number. What hides a line
//! and a number is a formula of the master, so that a drawing opened elsewhere behaves the same. No formula divides.
//!
//! **A set stays level, or plumb, whatever the heights of its two ends** (S-R14, S-R15, [`LineFrame`]), and one whose end passes its begin is mirrored. So its lines stay on the side they were on,
//! and its numbers read as before.

use super::build::{Figure, formula, number, words_member};
use super::dim_figures::{WHITE, inches, number_block, stroke};
use super::dims::{length_text, signed_length_text};
use super::line_frame::LineFrame;
use super::ordinate_leaders;
use crate::stencil::dress::FieldText;
use crate::stencil::family_general::figure::{Member, Path, UserValue, Z, f, mm, mm_member, own_inches, w};
use crate::stencil::hooks::dims::LINE_STEP;
use crate::stencil::hooks::dims::form::{Form, LEVEL_WORDS};

/// The height of the first line of a baseline, and of the numbers of a multi-ordinate: the fourth handle.
const HEIGHT: &str = "Controls.Row_4.Y";

/// The height of the second line of a baseline: the fifth handle.
const SECOND_HEIGHT: &str = "Controls.Row_5.Y";

/// The place of the fifth handle: a step above the fourth, and a drag of it writes the step ([`LINE_STEP`]).
const SECOND_HEIGHT_PLACE: &str = "SETATREF(User.LineStep,SETATREFEVAL(SETATREFEXPR(0)-Controls.Row_4.Y))+Controls.Row_4.Y";

/// How far the levels of a baseline stand apart at its drop, in millimetres.
const STEP: f64 = 6.35;

/// The least that a handle stands past the end, in millimetres: one that was let go on the end does not.
const LEAST_PAST: f64 = 0.01;

/// The size of the numbers of a multi-ordinate, in points.
const ORDINATE_PT: f64 = 8.0;

/// The further dimensions, by the numbers of their handles.
static FURTHER: [Further; 3] = [
    further(1, ["Row_1", "Length2", "LengthText2", "Shows2", "Second number", "Sheet.5!User.LengthText2"]),
    further(2, ["Row_2", "Length3", "LengthText3", "Shows3", "Third number", "Sheet.5!User.LengthText3"]),
    further(3, ["Row_3", "Length4", "LengthText4", "Shows4", "Fourth number", "Sheet.5!User.LengthText4"]),
];

/// One of the further dimensions: how many steps above the first its line stands, the `Controls` row of its handle, its `User` rows, and the member that holds its number.
struct Further {
    steps: u8,
    handle: &'static str,
    length: &'static str,
    text: &'static str,
    shows: &'static str,
    member: &'static str,
    number: [FieldText; 1],
}

impl Further {
    /// The place of its end along the line, and its height there.
    fn end(&self) -> (String, String) {
        (format!("Controls.{}", self.handle), format!("Controls.{}.Y", self.handle))
    }

    /// The height of its line on a baseline: the distance between the first two levels is the distance of all.
    fn level(&self) -> String {
        if self.steps == 1 { SECOND_HEIGHT.to_owned() } else { format!("{HEIGHT}+({SECOND_HEIGHT}-{HEIGHT})*{}", self.steps) }
    }

    /// 1 while its handle stands past the end of the first dimension, on the way from the begin to the end, and else 0.
    fn is_past_the_end(&self) -> String {
        format!("IF({}>Width+{},1,0)", self.end().0, mm(LEAST_PAST))
    }

    /// `path`, one of its own, hidden while it does not show.
    fn own(&self, path: Path) -> Path {
        path.hidden_when(format!("User.{}=0", self.shows))
    }

    /// The member that holds its number, over the box `frame` (formulas of the group: the pin, the width and the height).
    fn number(&self, frame: [String; 4]) -> Member {
        let hidden = format!("Sheet.5!User.{}=0", self.shows);
        let mut member = words_member(self.member).cell("HideText", formula(&hidden).with_unit("BOOL")).cell("TextBkgnd", number(WHITE));
        member.paths = member.paths.into_iter().map(|path| path.hidden_when(hidden.clone())).collect();
        member.frame = Some(frame);
        member
    }
}

const fn further(steps: u8, [handle, length, text, shows, member, number]: [&'static str; 6]) -> Further {
    let number = [FieldText { formula: number, shown: "", char_row: 0, line_after: false }];
    Further { steps, handle, length, text, shows, member, number }
}

/// What every set holds besides its lines: the rows that measure the further dimensions along the set, the places of its handles, and that it is one thing to a click. Those of an ordinate have a sign,
/// less than 0 on the left of the begin or below it, where the set is mirrored.
fn hold(fig: &mut Figure, is_ordinate: bool) {
    let way = if is_ordinate { "IF(FlipX,-1,1)*" } else { "" };
    let text = if is_ordinate { signed_length_text } else { length_text };
    for (at, line) in FURTHER.iter().enumerate() {
        fig.pen.user(line.length, UserValue::Number(f(format!("{way}{}/(1 in)", line.end().0))));
        fig.pen.user(line.text, UserValue::Number(f(text(&format!("User.{}", line.length), "Prop.Precision"))));
        fig.pen.user(line.shows, UserValue::Number(f(line.is_past_the_end())));
        // Half way along the line until it is dragged.
        fig.pen.handle_at(at, w(0.5), Z);
    }
    let up = fig.places.get(3).map_or(0.0, |(_, up)| *up);
    fig.pen.handle_at(3, w(1.0), own_inches(up));
    fig.words_on_shape = true;
    // The ground of a number covers what is behind it, so the numbers stand before the lines.
    fig.pen.members_over();
    fig.cell("SelectMode", number(0.0));
    fig.cell("LockCalcWH", number(1.0));
}

/// A dimension line from the begin to `end` at the height `at`, with its two ends inside.
fn dimension_line(form: Form, end: &str, at: &str) -> [Path; 3] {
    [stroke(&[("0", at), (end, at)]), form.line_end(["0", at], -1.0, mm), form.line_end([end, at], 1.0, mm)]
}

/// One extension line at the begin, as high as the highest line that shows, and over it a dimension line to each end that shows, with an extension line there. The number of each stands above
/// the middle of its line, or on it, by the `form`, on a white ground.
pub(super) fn baseline(fig: &mut Figure, form: Form) {
    hold(fig, false);
    fig.pen.user(LINE_STEP, UserValue::Length(f(mm(STEP))));
    fig.pen.handle_at(4, Z, f(SECOND_HEIGHT_PLACE));
    // The fifth handle is seen while the second line shows: code 4 keeps its distance from the top, and 9 is 4 hidden.
    fig.handle_cells.push(("Row_5", "YCon", formula("IF(User.Shows2,4,9)")));
    let top: Vec<String> = FURTHER.iter().map(|line| format!("IF(User.{},{},{HEIGHT})", line.shows, line.level())).collect();
    let foot = fig.line_frame.map_or("0", LineFrame::foot_of_the_end);
    fig.pen.path(stroke(&[("0", "0"), ("0", &format!("MAX({HEIGHT},{})", top.join(",")))]));
    fig.pen.path(stroke(&[("Width", foot), ("Width", HEIGHT)]));
    for path in dimension_line(form, "Width", HEIGHT) {
        fig.pen.path(path);
    }
    number_block(fig, ["Width*0.5", HEIGHT], as_large_as_its_words("TxtWidth"), ["TxtWidth*0.5", &form.number_low("TxtHeight", inches)]);
    if form.is_level() {
        fig.pen.set("TxtAngle", formula(LEVEL_WORDS));
    }
    for line in &FURTHER {
        let ((end, foot), level) = (line.end(), line.level());
        fig.pen.path(line.own(stroke(&[(&end, &foot), (&end, &level)])));
        for path in dimension_line(form, &end, &level) {
            fig.pen.path(line.own(path));
        }
        let of_group = |text: &str| text.replace("Controls.", "Sheet.5!Controls.");
        let [wide, high] = as_large_as_its_words("Width");
        let low = formula(&form.number_low("Height", |inches| mm_member(inches * 25.4))).with_unit("IN");
        let mut member = line.number([format!("{}*0.5", of_group(&end)), of_group(&level), wide, high]).cell("LocPinY", low);
        if form.is_level() {
            member = member.cell("Angle", formula("GUARD(IF(Sheet.5!FlipX,Sheet.5!Angle,-Sheet.5!Angle))"));
        }
        fig.field_member_beside(member, &line.number);
    }
}

/// A leader for each end that shows, from the one height of the numbers to its own point ([`ordinate_leaders`]). Each number stands beside the place where its leader begins, on a white ground, and goes
/// on along the set: level on the page, or read from below.
pub(super) fn ordinates(fig: &mut Figure) {
    hold(fig, true);
    fig.text_pt = Some(ORDINATE_PT);
    let point = fig.line_frame.map_or("0", LineFrame::foot_of_the_end);
    let short = mm(ordinate_leaders::SHORT);
    fig.pen.path(ordinate_leaders::leader(&[("Width", HEIGHT)], ["Width", point], HEIGHT, &short));
    let edge = ordinate_leaders::edge_at_the_leader("", "TxtWidth", point, HEIGHT);
    number_block(fig, ["Width", HEIGHT], as_large_as_its_words("TxtWidth"), [&edge, "TxtHeight*0.5"]);
    for line in &FURTHER {
        let (end, point) = line.end();
        fig.pen.path(line.own(ordinate_leaders::leader(&[(&end, HEIGHT)], [&end, &point], HEIGHT, &short)));
        let of_group = |text: &str| format!("Sheet.5!{text}");
        let [wide, high] = as_large_as_its_words("Width");
        let edge = ordinate_leaders::edge_at_the_leader("Sheet.5!", "Width", &of_group(&point), &of_group(HEIGHT));
        let member = line.number([of_group(&end), of_group(HEIGHT), wide, high]).cell("LocPinX", formula(&edge).with_unit("IN"));
        fig.field_member_beside(member, &line.number);
    }
}

/// The size of a block that is as large as its words, whose width is the cell `wide`.
fn as_large_as_its_words(wide: &str) -> [String; 2] {
    ["TEXTWIDTH(TheText)".to_owned(), format!("TEXTHEIGHT(TheText,{wide})")]
}
