//! What the finisher writes on the master of a part: its Shape Data, the `User` rows the rules and its own formulas read, its box, figure and
//! ends, its look and its size label.
//!
//! * **`User` rows**: the rules read `DiaCraftPart`, `Kind`, `N`, `M`, `SizeFrom`, `SizeTo`, `Swap`, `View`, `ShowSize` and `JoinEnd`,
//!   and never the master. The rest are the part's own: `SizeAt`, `BranchAt` and `SmallAt`, the places of the data's texts, -1 for a text the list
//!   does not have; `RunText`, `BranchText`, `SmallText` and `Sizes`, the words of the sizes; and its measures, each a row, so that no cell holds a
//!   long formula twice.
//! * **The frame**: `Width` and `Height` are guarded sums of the measures, so the size follows the data and no handle changes it.
//!   They, and the ends, follow `User.View`, and the sections of the views not shown are hidden.
//! * **The label** is a field that is empty while `ShowSize` is 0. It keeps to the horizontal however the part is turned or flipped.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Row, RowKey, Section, SectionKey, Shape, Sheet, Text, TextPart, Value, alt_text};

use super::figure::Figure;
use super::path::{End, chosen, formula, hide, points, section};
use super::{Branches, Part, menu, pipe, sizes};
use crate::stencil::build::put_cell;
use crate::stencil::dress::TEXT_FORMAT;
use crate::stencil::{Units, plain, put};

/// The line of every part.
const LINE_COLOR: &str = "RGB(40,40,40)";

/// The picture the length of a pipe is shown by: up to two decimals and the unit.
const LENGTH_FORMAT: &str = "0.## u";

/// The naming of the US masters and that of the metric ones.
static US: Naming = Naming { before: "", names: &sizes::US_NAMES, after: " in", unit: "IN" };
static METRIC: Naming = Naming { before: "DN ", names: &sizes::METRIC_NAMES, after: "", unit: "MM" };

/// How the masters of one kind of units write a nominal size: the words before and after its number, the numbers by their places, and the unit the
/// lengths are shown in.
pub(super) struct Naming {
    pub before: &'static str,
    pub names: &'static [&'static str; sizes::PLACES],
    pub after: &'static str,
    pub unit: &'static str,
}

impl Naming {
    /// The naming of the masters for a page of `units`.
    pub(super) fn of(units: Units) -> &'static Naming {
        match units {
            Units::Us => &US,
            Units::Metric => &METRIC,
        }
    }

    /// The sizes of the places `from` to `to`, each with its place and its text: `(3, "3 in")`, `(3, "DN 80")`.
    pub(super) fn texts(&self, from: usize, to: usize) -> Vec<(usize, String)> {
        let within = self.names.iter().enumerate().filter(|(at, _)| (from..=to).contains(at));
        within.map(|(at, name)| (at, format!("{}{name}{}", self.before, self.after))).collect()
    }

    /// The text of the size of the place `at`.
    fn text(&self, at: usize) -> String {
        self.texts(at, at).pop().map(|(_, text)| text).unwrap_or_default()
    }

    /// The items of a list of the places `from` to `to`, apart at semicolons.
    fn list(&self, from: usize, to: usize) -> String {
        let items: Vec<String> = self.texts(from, to).into_iter().map(|(_, text)| text).collect();
        items.join(";")
    }
}

fn string(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

/// A formula of a text or a number with no value yet, which the build of the master works out.
fn worked(text: &str) -> Cell {
    Cell::with_formula(text, None)
}

/// A place of the list of sizes as a cell holds it.
fn place(at: usize) -> Cell {
    Cell::constant(Value::from_text(&at.to_string()))
}

/// Writes a cell of a Shape Data row the dress made.
fn set_data(sheet: &mut Sheet, row: &str, cell: &str, value: Cell) {
    put_cell(sheet, &CellAddr::in_row("Property", None, RowKey::name(row), cell), value);
}

/// The Shape Data of the part: its lists of sizes in the words of the units, what it starts at, and the two rows it works out.
fn data(part: &Part, naming: &Naming, sheet: &mut Sheet) {
    for size in std::iter::once(part.size_row()).chain(part.second_row()) {
        set_data(sheet, size.row, "Format", string(&naming.list(size.from, size.to)));
        set_data(sheet, size.row, "Value", string(&naming.text(size.start)));
    }
    set_data(sheet, "Service", "Value", string(part.service));
    set_data(sheet, "Type", "Value", string(part.name));
    set_data(sheet, "Part", "Value", worked("User.Sizes&\" \"&Prop.Type&\", \"&Prop.Material").with_unit("STR"));
    if part.is_pipe() {
        set_data(sheet, "Length", "Value", formula("GUARD(Width/User.K)", naming.unit));
        set_data(sheet, "Length", "Format", string(LENGTH_FORMAT));
    }
}

/// The place of a text of the data in the whole list, or the part's own where its list, from `from` to `to`, does not have it.
fn listed(at: &str, from: &str, to: &str, start: usize) -> String {
    format!("IF(AND(User.{at}>={from},User.{at}<={to}),User.{at},{start})")
}

/// The words of the sizes: the run's alone; where a branch is smaller the run's twice and then each branch's; on a reducer the large end
/// and the small one.
fn size_words(part: &Part, naming: &Naming) -> String {
    let before = if naming.before.is_empty() { String::new() } else { format!("\"{}\"&", naming.before) };
    let after = if naming.after.is_empty() { String::new() } else { format!("&\"{}\"", naming.after) };
    let branches = match part.branches {
        Branches::None => return format!("{before}User.RunText{after}"),
        Branches::Small => return format!("{before}User.RunText&\" x \"&User.SmallText{after}"),
        Branches::One => "&\" x \"&User.BranchText",
        Branches::Two => "&\" x \"&User.BranchText&\" x \"&User.BranchText",
    };
    format!("{before}User.RunText&IF(User.M<User.N,\" x \"&User.RunText{branches},\"\"){after}")
}

/// Appends the `User` row `name` with the cell `value`.
fn user(section: &mut Section, name: &str, value: Cell) {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    put(&mut row.cells, "Value", value);
    section.append_row(Arc::new(row));
}

/// The `User` rows, after the word of the part that the dress wrote.
fn rows(part: &Part, naming: &Naming, figure: Option<&Figure>, sheet: &mut Sheet) {
    // The name is one of the model's own, so the sheet finds or makes the section.
    let Ok(rows) = sheet.section_mut(&SectionKey::new("User", None)) else { return };
    user(rows, "Kind", string(part.kind()));
    user(rows, "SizeFrom", place(part.from));
    user(rows, "SizeTo", place(part.to));
    let whole = naming.list(0, sizes::PLACES - 1);
    let numbers = naming.names.join(";");
    user(rows, "SizeAt", worked(&format!("LOOKUP(Prop.Size,\"{whole}\")")));
    user(rows, "N", worked(&listed("SizeAt", "User.SizeFrom", "User.SizeTo", part.start)));
    user(rows, "RunText", worked(&format!("INDEX(User.N,\"{numbers}\")")).with_unit("STR"));
    if let Some(second) = part.second_row() {
        // A branch is never larger than its run, and the small end of a reducer is smaller than its large end.
        let (at, words, most, from, to) = if part.branches == Branches::Small {
            ("SmallAt", "SmallText", "User.N-1", second.from.to_string(), second.to.to_string())
        } else {
            ("BranchAt", "BranchText", "User.N", "User.SizeFrom".to_owned(), "User.SizeTo".to_owned())
        };
        user(rows, at, worked(&format!("LOOKUP(Prop.{},\"{whole}\")", second.row)));
        user(rows, "M", worked(&format!("MIN({most},{})", listed(at, &from, &to, second.start))));
        user(rows, words, worked(&format!("INDEX(User.M,\"{numbers}\")")).with_unit("STR"));
    }
    user(rows, "Sizes", worked(&size_words(part, naming)).with_unit("STR"));
    user(rows, "Swap", plain(0.0));
    user(rows, "View", plain(0.0));
    user(rows, "ShowSize", plain(f64::from(u8::from(part.is_pipe()))));
    user(rows, "JoinEnd", plain(0.0));
    user(rows, alt_text::TITLE_ROW, worked("Prop.Part").with_unit("STR"));
    user(rows, "K", worked("IF(DropOnPageScale>0,DropOnPageScale,1)"));
    let Some(figure) = figure else {
        for (name, text) in pipe::measures() {
            user(rows, name, formula(&text, naming.unit));
        }
        return;
    };
    for (name, text) in &figure.measures {
        user(rows, name, formula(text, naming.unit));
    }
    for (at, (name, side)) in ["BoxLeft", "BoxDown", "BoxRight", "BoxUp"].into_iter().zip(&figure.side.reach).enumerate() {
        let seen: Vec<String> = figure.views.iter().filter_map(|look| look.reach.get(at).cloned()).collect();
        user(rows, name, formula(&chosen(side, &seen), naming.unit));
    }
    // The place of `J` in the box, and the side the figure looks to.
    user(rows, "JX", formula("IF(User.Swap,User.BoxRight,User.BoxLeft)", naming.unit));
    user(rows, "JY", formula("User.BoxDown", naming.unit));
    user(rows, "Side", worked("IF(User.Swap,-1,1)"));
}

/// The formula that hides the sections of the view `view` of a part with `views` views beside its side; `None` for a part seen from the side alone.
fn hidden(view: u32, views: usize) -> Option<String> {
    if views == 0 {
        return None;
    }
    if view != 0 {
        return Some(format!("User.View<>{view}"));
    }
    // The side view is shown for any number that is no view of the part.
    let others: Vec<String> = (1..=views).map(|at| format!("User.View={at}")).collect();
    Some(match others.as_slice() {
        [one] => one.clone(),
        _ => format!("OR({})", others.join(",")),
    })
}

/// The box, the outline and the strokes of each view, and the ends of a fitting, in place of those of the generic build.
fn draw(figure: &Figure, unit: &'static str, sheet: &mut Sheet) {
    put(&mut sheet.cells, "Width", formula("GUARD(User.BoxLeft+User.BoxRight)", unit));
    put(&mut sheet.cells, "Height", formula("GUARD(User.BoxDown+User.BoxUp)", unit));
    sheet.remove_sections(|held| matches!(held.name.as_str(), "Geometry" | "Connection"));
    let looks = std::iter::once(&figure.side).chain(&figure.views);
    let mut at = 0;
    for (view, look) in (0_u32..).zip(looks) {
        let mut outline = section(2 * view, true, &look.outline, unit);
        let mut across = section(2 * view + 1, false, &look.strokes, unit);
        if let Some(formula) = hidden(view, figure.views.len()) {
            hide(&mut outline, &formula);
            hide(&mut across, &formula);
        }
        for held in [outline, across] {
            at = sheet.insert_section(at, Arc::new(held)) + 1;
        }
    }
    let ends: Vec<&[End]> = figure.views.iter().map(|look| look.ends.as_slice()).collect();
    sheet.insert_section(at, Arc::new(points(&figure.side.ends, &ends, unit)));
}

/// The thickness and the ends of a pipe, whose outline is the generic build's.
fn lay(unit: &'static str, sheet: &mut Sheet) {
    put(&mut sheet.cells, "Height", pipe::thickness(unit));
    for (ix, _) in (0_u32..).zip(&pipe::POINTS) {
        put_cell(sheet, &CellAddr::in_row("Connection", None, RowKey::Ix(ix), "Type"), plain(2.0));
    }
}

/// The size label: the field, and its block in the middle of the box, as wide as its words, turned back against the part's own turn.
fn label(unit: &'static str, sheet: &mut Sheet) {
    let mut field = Row { ix: Some(0), ..Row::default() };
    put(&mut field.cells, "Value", worked("IF(User.ShowSize,User.Sizes,\"\")").with_unit("STR"));
    put(&mut field.cells, "Format", string(TEXT_FORMAT));
    put(&mut field.cells, "Type", plain(0.0));
    let mut fields = Section::new("Field", None);
    fields.append_row(Arc::new(field));
    sheet.insert_section(usize::MAX, Arc::new(fields));
    put(&mut sheet.cells, "TxtWidth", formula("MAX(TEXTWIDTH(TheText),Width)", unit));
    put(&mut sheet.cells, "TxtHeight", formula("TEXTHEIGHT(TheText,TxtWidth)", unit));
    // Under one flip the text block turns the other way.
    put(&mut sheet.cells, "TxtAngle", formula("IF(BITXOR(FlipX,FlipY),Angle,-Angle)", "DEG"));
}

/// What the finisher writes on the master of `part` for a page of `units`.
pub(super) fn finish(part: &Part, units: Units, shape: &mut Shape) {
    // The values the generic build wrote beside its formulas are those of the listed size: each is worked out again from the part's own box.
    crate::stencil::meta::forget_values(shape);
    let naming = Naming::of(units);
    let figure = part.figure();
    let sheet = Arc::make_mut(&mut shape.sheet);
    data(part, naming, sheet);
    rows(part, naming, figure.as_ref(), sheet);
    put(&mut sheet.cells, "LineColor", worked(LINE_COLOR));
    match &figure {
        Some(figure) => draw(figure, naming.unit, sheet),
        None => lay(naming.unit, sheet),
    }
    label(naming.unit, sheet);
    menu::write(part, naming, sheet);
    let shown = if part.is_pipe() { naming.text(part.start) } else { String::new() };
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Fld { ix: 0, text: Arc::from(shown) }], ..Text::default() }));
}
