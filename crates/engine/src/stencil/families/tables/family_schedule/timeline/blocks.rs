//! The words of a milestone or an interval: its date and its description, each a member of the group with a block of its own, one over the other as `User.DescriptionBelow` says.
//! The rows of the group that end in `High` hold how high the words of a block are, and `WordsLow` and `WordsPitch` where the lower block has its middle and how far over it the other one has its own.

use diacraft_doc::Cell;

use super::super::build::{Figure, words_member};
use super::{BULGE, GAP_MM};
use crate::stencil::MASTER_SHAPE_ID;
use crate::stencil::family_general::figure::{Member, mm, mm_member};

/// The least height of a block, in millimetres.
const HIGH_MM: f64 = 4.9754;

/// The free paper between the words in the box of an interval and its edges, in millimetres.
const CLEAR_MM: f64 = 0.3;

/// The least width of a block that stands at a stem or over an interval, in millimetres. It is as wide as its words on one line where they are wider.
const WIDE_MM: f64 = 25.0;

/// The width in millimetres that the description of a milestone breaks at.
const WIDEST_MM: f64 = 100.0;

/// The part of an interval's height that the strip for the part done takes: the rest holds two lines of words.
pub(super) const DONE: f64 = 0.2;

/// Whether both blocks show.
const BOTH: &str = "AND(User.ShowDate<>0,User.ShowDescription<>0)";

/// The two members, by their `ID`s in the group.
pub(super) struct Blocks {
    dates: usize,
    description: usize,
}

impl Blocks {
    /// The blocks that come after the members `fig` has.
    pub(super) fn after(fig: &Figure) -> Blocks {
        let first = fig.pen.members.len().saturating_add(1).saturating_add(usize::try_from(MASTER_SHAPE_ID).unwrap_or(0));
        Blocks { dates: first, description: first.saturating_add(1) }
    }

    /// The blocks of a milestone at its handle `(x, y)`: over it, `gap` millimetres from it, when it is over the `middle` of the marker, and hanging from it when it is under it.
    pub(super) fn at_a_handle(self, fig: &mut Figure, (x, y): (&str, &str), middle: &str, gap: f64) {
        let all = format!("({}+{})", shown("ShowDate", &block("DateHigh")), shown("ShowDescription", &block("CaptionHigh")));
        let gap = mm(gap);
        fig.rows.push(("WordsPitch", format!("IF({BOTH},{all}*0.5,0)")));
        fig.rows.push(("WordsLow", format!("IF({y}>={middle},{y}+{gap},{y}-{gap}-{all})+{}*0.5", lower(&block("DateHigh"), &block("CaptionHigh")))));
        let least = mm_member(WIDE_MM);
        let wide = [format!("MAX({least},TEXTWIDTH(TheText))"), format!("MAX({least},MIN({},TEXTWIDTH(TheText)))", mm_member(WIDEST_MM))];
        self.put(fig, &format!("Sheet.{MASTER_SHAPE_ID}!{x}"), wide);
    }

    /// The blocks of an interval at its handle `(x, y)`: in the box of a block or a cylinder that has room for a line each beside its ends, over the part done and beside the rings of a `synchronized`
    /// one. Where there is none, and over a bracket, they stand on the box, or on the handle where that is higher, and hang from a handle under the box. A description that stands there breaks at the
    /// width of the interval while `User.WrapText` is on, and is on one line while it is off.
    pub(super) fn in_a_box(self, fig: &mut Figure, (x, y): (&str, &str), synchronized: bool) {
        let is = |form: &str| format!("STRSAME(Prop.IntervalType,\"{form}\")");
        let bulge = format!("IF({},{BULGE},0)", is("Cylindrical"));
        let left = format!("MAX(2*{bulge},{})", if synchronized { "Height*1.5" } else { "0" });
        let dates = shown("ShowDate", &format!("TEXTWIDTH(Sheet.{}!TheText)", self.dates));
        let description = shown("ShowDescription", &format!("TEXTWIDTH(Sheet.{}!TheText)", self.description));
        let has_room = format!("AND(OR({},{}),User.WordsNeed<=User.WordsRoom)", is("Block"), is("Cylindrical"));
        let words = format!("({}+{})", shown("ShowDate", "User.DateHigh"), shown("ShowDescription", "User.CaptionHigh"));
        let blocks = format!("({}+{})", shown("ShowDate", &block("DateHigh")), shown("ShowDescription", &block("CaptionHigh")));
        let clear = mm(CLEAR_MM);
        let (low, high) = (format!("(IF(AND(User.ShowPercent<>0,Prop.PercentComplete>0),Height*{DONE},0)+{clear})"), format!("(Height-{clear})"));
        fig.rows.push(("WordsNeed", format!("MAX({dates},{description})")));
        fig.rows.push(("WordsRoom", format!("Width-{left}-{bulge}")));
        fig.rows.push((
            "WordsWide",
            format!("IF({has_room},User.WordsRoom,MAX({},{dates},IF(User.WrapText<>0,MIN(Width,{description}),{description})))", mm(WIDE_MM)),
        ));
        fig.rows.push(("WordsInside", format!("IF(AND({has_room},{x}>=0,{x}<=Width,{y}>=0,{y}<=Height,{words}<={high}-{low}),1,0)")));
        fig.rows.push(("WordsPitch", format!("IF({BOTH},IF(User.WordsInside<>0,MIN({blocks}*0.5,{high}-{low}-{words}*0.5),{blocks}*0.5),0)")));
        fig.rows.push(("WordsHalf", format!("IF({BOTH},(User.WordsPitch+{words}*0.5)*0.5,{words}*0.5)")));
        let inside =
            format!("MAX({low}+User.WordsHalf,MIN({high}-User.WordsHalf,{y}))-User.WordsHalf+{}*0.5", lower("User.DateHigh", "User.CaptionHigh"));
        let gap = mm(GAP_MM);
        let beside = format!("OR({x}-User.WordsNeed*0.5>Width,{x}+User.WordsNeed*0.5<0)");
        let outside =
            format!("IF({y}<0,{y}-{gap}-{blocks},MAX({y},IF({beside},0,Height))+{gap})+{}*0.5", lower(&block("DateHigh"), &block("CaptionHigh")));
        fig.rows.push(("WordsLow", format!("IF(User.WordsInside<>0,{inside},{outside})")));
        fig.rows.push(("WordsAt", format!("IF(User.WordsInside<>0,MAX({left}+User.WordsNeed*0.5,MIN(Width-{bulge}-User.WordsNeed*0.5,{x})),{x})")));
        let wide = format!("Sheet.{MASTER_SHAPE_ID}!User.WordsWide");
        self.put(fig, &format!("Sheet.{MASTER_SHAPE_ID}!User.WordsAt"), [wide.clone(), wide]);
    }

    /// Adds the two members with their middles at `x`, each `wide` wide, and the rows that say how high their words are.
    fn put(self, fig: &mut Figure, x: &str, wide: [String; 2]) {
        for (row, id) in [("DateHigh", self.dates), ("CaptionHigh", self.description)] {
            fig.rows.push((row, format!("TEXTHEIGHT(Sheet.{id}!TheText,Sheet.{id}!Width)")));
        }
        let g = format!("Sheet.{MASTER_SHAPE_ID}!User");
        let member = |name: &'static str, wide: String, high: &str, shows: &str, is_over: [u8; 2]| {
            let middle = format!("{g}.WordsLow+{g}.WordsPitch*IF({g}.DescriptionBelow<>0,{},{})", is_over[0], is_over[1]);
            let frame = [x.to_owned(), middle, wide, format!("MAX({},{g}.{high})", mm_member(HIGH_MM))];
            let hides = Cell::with_formula(&format!("{g}.{shows}=0"), None);
            Member { frame: Some(frame), ..words_member(name) }.cell("HideText", hides)
        };
        let [of_dates, of_description] = wide;
        fig.dates = Some(fig.pen.members.len());
        fig.pen.member(member("Date", of_dates, "DateHigh", "ShowDate", [1, 0]));
        fig.text_member(member("Caption", of_description, "CaptionHigh", "ShowDescription", [0, 1]));
        fig.alignment = Some(["1", "1"].map(str::to_owned));
    }
}

/// `value` where the row `row` of the menu is on, else 0.
fn shown(row: &str, value: &str) -> String {
    format!("IF(User.{row}<>0,{value},0)")
}

/// The height of the block whose words are as high as the row `row` says.
fn block(row: &str) -> String {
    format!("MAX({},User.{row})", mm(HIGH_MM))
}

/// The one of two values, of the dates and of the description, that belongs to the lower block of those that show.
fn lower(dates: &str, description: &str) -> String {
    format!("IF(User.DescriptionBelow<>0,IF(User.ShowDescription<>0,{description},{dates}),IF(User.ShowDate<>0,{dates},{description}))")
}
