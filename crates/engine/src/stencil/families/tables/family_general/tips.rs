//! What each control handle of a built-in master is for, in DiaCraft's own words: the tip a person reads when the pointer rests on the handle (its row's `Prompt`).
//!
//! A family's own sentence of what a handle does ([`is_own`]) stays. Every other handle gets the words of its [`Tip`]: `tips.tsv` names the handles whose purpose is known (a master, a row and a tip), and a
//! handle the file does not name moves the label if the shape's words stand at it, and changes the shape otherwise.
//! The words belong to the drawing, so they are English in every language, as the names of masters are.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Value};

use crate::stencil::packed;

/// Defines the purposes and the words of each.
macro_rules! tips {
    ($($name:ident => $words:literal,)*) => {
        /// What a control handle is for.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(in crate::stencil) enum Tip {
            $($name,)*
        }

        impl Tip {
            /// What a person reads on the handle.
            pub(in crate::stencil) fn words(self) -> &'static str {
                match self {
                    $(Tip::$name => $words,)*
                }
            }

            /// The purpose named `name` in `tips.tsv`.
            fn named(name: &str) -> Option<Tip> {
                match name {
                    $(stringify!($name) => Some(Tip::$name),)*
                    _ => None,
                }
            }
        }
    };
}

tips! {
    AddRemove => "Add or take away parts",
    AddRoad => "Add a road that meets this one",
    AddText => "Put words here",
    Angle => "Change the angle",
    ArrowBody => "Change how thick the arrow's body is",
    ArrowHeadEnd => "Move the end of the arrowhead",
    ArrowHeadLength => "Change how long the arrowhead is",
    ArrowHeadShape => "Change the shape of the arrowhead",
    ArrowHeadSize => "Change the size of the arrowhead",
    ArrowMove => "Move the arrow",
    Basepoint => "Set the point it resizes from",
    BranchAngle => "Set the angle of the branch",
    Cardinality => "Move the cardinality text",
    CellSize => "Change the size of the cells",
    ChangeShape => "Change the shape",
    Circle => "Open or close the circle",
    ConnectShape => "Join it to another shape",
    CornerAngle => "Change the angle of the corner",
    CornerRadius => "Change how round the corner is",
    Curvature => "Change how much it curves",
    Cutaway => "Change the outline of the cut-away part",
    Depth => "Change how deep it is",
    Diameter => "Change the diameter",
    DimHeight => "Move the dimension line",
    Direction => "Change the direction",
    Divider => "Move the dividing line",
    HiddenLine => "Move where the line is hidden",
    Integrity => "Move the integrity rule text",
    JoinRoad => "Join it to a road",
    Joint => "Turn the limb at this joint",
    JunctionMask => "Set what the junction hides",
    LabelSize => "Change the size of the label",
    Lanes => "Set how many lanes there are",
    Leader => "Move the leader line",
    Length => "Make it longer or shorter",
    Level => "Move it to another level",
    Lifeline => "Make the lifeline longer or shorter",
    LineEnd => "Move the end of the line",
    LineSpacing => "Change the gap between the lines",
    ListWidth => "Change the width of the list",
    MeasurePoint => "Move the point that is measured",
    MenuEntry => "Pick the highlighted entry",
    MoveArm => "Move the arm",
    MoveBend => "Move the bend",
    MoveExtension => "Move the extension line",
    MoveInterface => "Move the interface",
    MoveLabel => "Move the label",
    MoveLine => "Move the line",
    MoveLines => "Move the lines",
    MoveMiddle => "Move a middle point of the line",
    MovePart => "Move this part",
    MovePoint => "Move the connection point",
    MoveReference => "Move the reference point",
    NewAssociation => "Draw a new association",
    Offset => "Change the offset",
    Opening => "Set how far it opens",
    Rating => "Set the rating",
    RoadWidth => "Change the width of the road",
    SizePart => "Change the size of this part",
    SizeShape => "Change the size of the shape",
    SlidePart => "Slide the part along",
    Spacing => "Change the spacing",
    Swing => "Set how far it swings",
    TailShape => "Change the shape of the tail",
    ThickEnd => "Change the thickness at the end",
    ThickStart => "Change the thickness at the start",
    Thickness => "Change the thickness",
    ThreadDepth => "Set how deep the thread runs",
    ThreadLength => "Set how long the thread is",
    TrackWidth => "Change the width of the track",
    Turn => "Turn this part",
    TurnStem => "Turn the stem",
    Wall => "Move this wall",
    Width => "Change the width",
}

/// `tips.tsv`, deflated by `build.rs`.
static PACK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/handle-tips.bin"));

/// The table: a master's id, a row's name and a purpose, tabs between; a line that begins with `#` says what the table is.
static TABLE: LazyLock<String> = LazyLock::new(|| packed::table(PACK));

/// The purposes `tips.tsv` names, by master and row.
static KNOWN: LazyLock<HashMap<(&'static str, &'static str), Tip>> = LazyLock::new(|| {
    TABLE
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let (id, row, name) = (parts.next()?, parts.next()?, parts.next()?);
            Some(((id, row), Tip::named(name)?))
        })
        .collect()
});

/// Writes the tip of every `Control` row of the master `id`, on `shape` and on every shape inside it.
pub(in crate::stencil) fn put(id: &str, shape: &mut Shape) {
    write(id, shape, false);
    put_in_members(id, shape);
}

/// [`write`] on every shape inside `shape`; the depth is that of a built master.
fn put_in_members(id: &str, shape: &mut Shape) {
    for at in 0..shape.children.len() {
        if let Some(member) = shape.children.get_mut(at) {
            let member = Arc::make_mut(member);
            write(id, member, true);
            put_in_members(id, member);
        }
    }
}

/// Whether `words` are a sentence of a family's table that says what the handle does, as DiaCraft's families write them ("Moves the text block").
fn is_own(words: &str) -> bool {
    ["Changes ", "Moves ", "Raises ", "Resizes ", "Sets ", "Slides "].iter().any(|verb| words.starts_with(verb))
}

/// Writes the tip of every `Control` row of `shape`, a member of the group when `member` holds.
fn write(id: &str, shape: &mut Shape, member: bool) {
    let rows: Vec<RowKey> = shape
        .sheet
        .sections
        .iter()
        .filter(|section| section.name.as_str() == "Control")
        .flat_map(|section| section.rows.iter())
        .filter(|row| !row.cells.get("Prompt").and_then(|cell| cell.value.as_ref()).is_some_and(|words| is_own(words.text())))
        .filter_map(|row| row.name.as_deref().map(RowKey::name).or_else(|| row.ix.map(RowKey::Ix)))
        .collect();
    for row in rows {
        let name = match &row {
            RowKey::Name(name) => name.to_string(),
            RowKey::Ix(ix) => format!("Row_{ix}"),
        };
        let cell = Cell::constant(Value::from_text(purpose(id, &name, shape, member).words())).with_unit("STR");
        let written = Arc::make_mut(&mut shape.sheet).set_cell(&CellAddr::in_row("Control", None, row, "Prompt"), cell);
        if let Err(why) = written {
            log::warn!("the tip of handle {name} of {id} was refused: {why}");
        }
    }
}

/// What the handle of the row `row` of `shape` is for. A member's own handle that the words stand at moves the label, whatever the master's table says of the row of that name.
fn purpose(id: &str, row: &str, shape: &Shape, member: bool) -> Tip {
    let at_the_words = |cell: &str, formula: String| shape.sheet.cell(cell).and_then(|c| c.formula.text()) == Some(formula.as_str());
    let label =
        (at_the_words("TxtPinX", format!("Controls.{row}")) || at_the_words("TxtPinY", format!("Controls.{row}.Y"))).then_some(Tip::MoveLabel);
    // The table's keys are read with the lifetimes of `id` and `row`.
    let table: &HashMap<(&str, &str), Tip> = &KNOWN;
    let known = table.get(&(id, row)).copied();
    let by_name = (row == "TextPosition").then_some(Tip::MoveLabel);
    let first = if member { label.or(known) } else { known.or(label) };
    first.or(by_name).unwrap_or(Tip::ChangeShape)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_general/tips/tests.rs"]
mod tests;
