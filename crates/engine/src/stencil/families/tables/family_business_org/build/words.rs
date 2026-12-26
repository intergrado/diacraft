//! The words of a position (in `docs/commands/diagrams.md`): the block beside a shown picture, the family's span while the card shows none, and the name's
//! block, which stands from its top and grows down to hold its words, so that the title above it never moves. The rule some families draw under the name stays under it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Links, RowKey, Section, Shape, ShapeList, ShapeType, Sheet, Text, TextPart, Value};

use super::super::look::{Drawn, Figure, Fill, Member, Place, X};
use super::super::spec::{Block, Kind, Org};
use super::{GROUP, HIDDEN_ROW, colour, expr_of, figure_path, flag, formula, locks, paint, part_section, plain, points, put, row, string};
use crate::formatting::Rgb;
use crate::stencil::dress::TEXT_FORMAT;
use crate::stencil::hooks::org::{name_field, name_on_member};
use crate::stencil::{length, number_text};

/// The `User` row that holds the height the words of a sheet take at their block's width, which the block's height reads. The measure reads the sheet's `VerticalAlign`, so no formula of
/// that cell reads this row.
const TEXT_ROW: &str = "DiaCraftOrgTextHeight";

/// The `User` row of the group that holds how far the block of the name grew past its share, which moves the rule under the name down.
const GROWTH_ROW: &str = "DiaCraftOrgNameGrowth";

/// How much taller than its share the words must be before a block grows: the measure adds a small term to a text, so a line that fits its share reads a shade over it.
const SLACK: &str = "1.001";

/// Writes the `User` row `row` of a sheet as a length the formula `text` gives.
fn user_length(sheet: &mut Sheet, row: &str, text: &str) {
    let cell = Cell::with_formula(text, None).with_unit("IN");
    let written = sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

/// Writes the row that measures the words of a sheet at the width `width`.
fn measure_words(sheet: &mut Sheet, width: &str) {
    user_length(sheet, TEXT_ROW, &format!("TEXTHEIGHT(TheText,{width})"));
}

/// The words a Compact member holds: its block is its whole box, and grows past it as far as its words need. The name's block stands from its top and grows down; the title's stands on its foot
/// and grows up, so that neither ever reaches the other.
pub(super) fn member_words(sheet: &mut Sheet, part: &str) {
    measure_words(sheet, "Width");
    let grown = format!("IF(User.{TEXT_ROW}>Height*{SLACK},User.{TEXT_ROW},Height)");
    let pin = if part == "name" { "Height-TxtHeight*0.5" } else { "TxtHeight*0.5" };
    for (name, text) in [("TxtHeight", grown.as_str()), ("TxtPinY", pin), ("TxtLocPinY", "TxtHeight*0.5")] {
        put(&mut sheet.cells, name, formula(text));
    }
}

/// `LockMoveX`, `LockMoveY` and `LockRotate` 1 on the `name` member inside the band. The name holds no `LockTextEdit`, which
/// unlocks it for typing where the reference types it. The cells only; what a move or a text edit does with them is the engine's.
fn inner_band_locks(sheet: &mut Sheet) {
    locks(sheet, &["LockMoveX", "LockMoveY", "LockRotate"]);
}

/// The Hide rule on the text block of a sheet: `TxtPinX`, `TxtWidth` and `TxtLocPinX` are `IF(<flag>=1,<the words' span>,<the block as it is>)`, `flag` the reference of the
/// group's `User.DiaCraftOrgPictureHidden` (its own on the group, `Sheet.5!` on a member). The span is the family's while the card shows no picture ([`Place::wide`]):
/// the whole width, or the width less a side panel, read through `of` (the sheet whose `Width` and `Height` it is: `""` the group's own, `Sheet.5!` from a member). A cell the sheet
/// does not hold is left.
fn hide_rule(sheet: &mut Sheet, flag: &str, wide: (X, X), of: &str) {
    let (pin, width) = if wide == ((0.0, 0.0), (1.0, 0.0)) {
        ("Width*0.5".to_owned(), "Width".to_owned())
    } else {
        let (l, r) = wide;
        (expr_of(of, ((l.0 + r.0) * 0.5, (l.1 + r.1) * 0.5)), expr_of(of, (r.0 - l.0, r.1 - l.1)))
    };
    for (name, wide) in [("TxtPinX", pin), ("TxtWidth", width), ("TxtLocPinX", "TxtWidth*0.5".to_owned())] {
        let Some(shown) = sheet.cells.get(&diacraft_doc::CellName::new(name)).and_then(|c| c.formula.text()).map(str::to_owned) else { continue };
        put(&mut sheet.cells, name, formula(&format!("IF({flag}=1,{wide},{shown})")));
    }
}

/// The block of a position's words across the card beside a shown picture: M6's block, its edges brought in where the family's own drawing ends the words sooner
/// ([`Place::beside`]), read through `of` as in [`hide_rule`]. → the `TxtPinX`, `TxtWidth` and `TxtLocPinX` formulas: M6's own where nothing is brought in.
fn beside_block(block: &Block, beside: (Option<X>, Option<X>), of: &str) -> [String; 3] {
    let share = |name: &str, k: f64| if k == 1.0 { name.to_owned() } else { format!("{name}*{}", number_text(k)) };
    if beside == (None, None) {
        return [share("Width", block.x), share("Width", block.w), share("TxtWidth", block.loc.0)];
    }
    let left = block.x - block.loc.0 * block.w;
    let edge = |at: f64, bound: Option<X>, most: &str| {
        let own = expr_of(of, (at, 0.0));
        bound.map_or_else(|| own.clone(), |b| format!("{most}({own},{})", expr_of(of, b)))
    };
    let (l, r) = (edge(left, beside.0, "MAX"), edge(left + block.w, beside.1, "MIN"));
    let width = format!("MAX({r}-({l}),0)");
    [l, width, "TxtWidth*0".to_owned()]
}

/// The Staff's one line, on its group: a block of one line that stands from its top and grows down as far as its words need, so that they run over the foot and not past the head.
fn staff_line(place: &Place, sheet: &mut Sheet) {
    let (bottom, top) = place.name;
    let share = format!("Height*{}", number_text(top - bottom));
    measure_words(sheet, "TxtWidth");
    put(&mut sheet.cells, "VerticalAlign", plain(1.0));
    put(&mut sheet.cells, "TxtHeight", formula(&format!("IF(User.{TEXT_ROW}>{share}*{SLACK},User.{TEXT_ROW},{share})")));
    put(&mut sheet.cells, "TxtPinY", formula(&format!("Height*{}-(TxtHeight-{share})", number_text(bottom))));
    put(&mut sheet.cells, "TxtLocPinY", formula("TxtHeight*0"));
}

/// The words of a position's group or of its `name` member: the block beside a shown picture ([`beside_block`]), widened to the family's span while the card
/// shows none ([`hide_rule`]), and **centred while widened** (DiaCraft's choice: a card with no picture centres its words, against the reference's "No picture" layout),
/// M6's alignment beside a picture. On the group of a position with a `name` member, the title's block stands on the name's line, two lines high, its words at its foot, so a title of two
/// lines grows upward and never over the name. The Staff's one line is its name's block ([`staff_line`]). `of` is `""` on the group and `Sheet.5!` on the `name` member.
pub(super) fn position_words(org: &Org, place: &Place, sheet: &mut Sheet, of: &str) {
    if let Some(block) = org.block {
        let [pin, width, loc] = beside_block(&block, place.beside, of);
        for (name, text) in [("TxtPinX", pin), ("TxtWidth", width), ("TxtLocPinX", loc)] {
            put(&mut sheet.cells, name, formula(&text));
        }
    }
    let share = |k: f64| format!("Height*{}", number_text(k));
    if of.is_empty() && name_on_member(org.look, org.kind) {
        let (bottom, top) = place.title;
        put(&mut sheet.cells, "VerticalAlign", plain(2.0));
        put(&mut sheet.cells, "TxtHeight", formula(&share(top - bottom)));
        put(&mut sheet.cells, "TxtPinY", formula(&share(bottom)));
        put(&mut sheet.cells, "TxtLocPinY", formula("TxtHeight*0"));
    }
    let flag = format!("{of}User.{HIDDEN_ROW}");
    hide_rule(sheet, &flag, place.wide, of);
    // The Staff's one line in the middle of its card, clear of the family's bars and strips and above a rule.
    if of.is_empty() && org.kind == Kind::Staff && !name_on_member(org.look, org.kind) {
        staff_line(place, sheet);
    }
    if org.align.0 != 1 {
        let centred = Cell::with_formula(&format!("IF({flag}=1,1,{})", org.align.0), Some(Value::from_text("1")));
        for held in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Paragraph") {
            for one in Arc::make_mut(held).rows.iter_mut() {
                put(&mut Arc::make_mut(one).cells, "HorzAlign", centred.clone());
            }
        }
    }
}

/// The rule under the name of a family that draws one: beside a shown picture it stands where [`look::position`](super::super::look::position) draws it, and while the card shows none
/// it runs across `across` (shares of the width), under the centred words. Writes the band's `PinX` and `Width` and → its left edge in the group, which the `name` member it holds subtracts.
pub(super) fn rule_across(band: &mut Shape, member: &Member, across: (f64, f64)) -> String {
    let flag = format!("{GROUP}User.{HIDDEN_ROW}");
    let (x0, _, x1, _) = member.region;
    let wide = |k: f64| expr_of(GROUP, (k, 0.0));
    // A cell the same in both states is the one expression.
    let either = |wide: String, shown: X| {
        let shown = expr_of(GROUP, shown);
        if wide == shown { wide } else { format!("IF({flag}=1,{wide},{shown})") }
    };
    let sheet = Arc::make_mut(&mut band.sheet);
    put(&mut sheet.cells, "PinX", formula(&either(wide((across.0 + across.1) * 0.5), ((x0.0 + x1.0) * 0.5, (x0.1 + x1.1) * 0.5))));
    put(&mut sheet.cells, "Width", formula(&either(wide(across.1 - across.0), (x1.0 - x0.0, x1.1 - x0.1))));
    either(wide(across.0), x0)
}

/// Moves a rule down as far as the block of the words above it grew, so that it stays under them. The group holds how far, in [`hold_growth`].
pub(super) fn rule_follows(band: &mut Shape, member: &Member) {
    let (_, y0, _, y1) = member.region;
    let pin = expr_of(GROUP, ((y0.0 + y1.0) * 0.5, (y0.1 + y1.1) * 0.5));
    put(&mut Arc::make_mut(&mut band.sheet).cells, "PinY", formula(&format!("{pin}-{GROUP}User.{GROWTH_ROW}")));
}

/// Writes how far the block of the name grew on the group, as the formula `grown` of its own cells or of the `name` member's says.
pub(super) fn hold_growth(sheet: &mut Sheet, grown: &str) {
    user_length(sheet, GROWTH_ROW, grown);
}

/// How far the block of the Staff's one line grew past its share, in the formulas of the group.
pub(super) fn staff_grown(place: &Place) -> String {
    let (bottom, top) = place.name;
    format!("TxtHeight-Height*{}", number_text(top - bottom))
}

/// Makes the band member a group that draws its own figure behind the `name` member it holds (Belt's Sheet.2): `DisplayMode` 1, a first click on
/// it then a second on its member (`SelectMode` 1), and no words of its own (`IsTextEditTarget` 0, the name being its member's).
pub(super) fn band_group(band: &mut Shape, name: Shape) {
    let sheet = Arc::make_mut(&mut band.sheet);
    for (cell, value) in [("DisplayMode", 1.0), ("SelectMode", 1.0), ("IsTextEditTarget", 0.0)] {
        put(&mut sheet.cells, cell, plain(value));
    }
    *band = Shape { kind: ShapeType::Group, children: ShapeList::from_vec(vec![Arc::new(name)]), ..band.clone() };
}

/// The block of the name's words: from the member's top down, as tall as its share and as much taller as the words need, down to the card's foot less the family's bars and strips. The words
/// stand at the top of the block, so that what is too long for it runs over the foot; a block of one line is as tall as its line, so its top and its middle are one.
fn name_block(place: &Place, sheet: &mut Sheet) {
    let (_, top) = place.name;
    let room = format!("{GROUP}Height*{}", number_text(top - place.foot));
    let words = format!("User.{TEXT_ROW}");
    measure_words(sheet, "TxtWidth");
    put(&mut sheet.cells, "VerticalAlign", plain(0.0));
    let height = format!("IF({words}>Height*{SLACK},MAX(Height,MIN({words},{room})),Height)");
    for (name, text) in [("TxtHeight", height.as_str()), ("TxtPinY", "Height-TxtHeight*0.5"), ("TxtLocPinY", "TxtHeight*0.5")] {
        put(&mut sheet.cells, name, formula(text));
    }
}

/// The `name` member `id`, held by the band whose lower left corner in the group is `band`: words only, across the card's whole width and one line high,
/// on the name's line under the title's block ([`Place::name`]), posed by the group's size less the band's place in the group; its text the field
/// `Sheet.5!Prop.Name` in bold in the family's first ink; its text block the group's in width, widened by the same Hide rule (DiaCraft's reading), and grown down to hold its words.
/// Its formulas name the group's sheet only: a reference to the band's would make every recalculation map each instance's members.
pub(super) fn name_member(id: u32, band: &(String, String), org: &Org, place: &Place, ink: Rgb) -> Shape {
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    // The name's line, just below the title's block.
    let (y0, y1) = place.name;
    let less = |at: String, by: &str| if by == "0" { at } else { format!("{at}-({by})") };
    let mut pin_y = less(format!("{GROUP}Height*{}", number_text((y0 + y1) * 0.5)), &band.1);
    // A rule's band moves down as the words grow: the name stays where it is.
    if place.rule.is_some() {
        pin_y.push_str("+TxtHeight-Height");
    }
    let cells = [
        ("PinX", less(format!("{GROUP}Width*0.5"), &band.0)),
        ("PinY", pin_y),
        ("Width", format!("{GROUP}Width")),
        ("Height", format!("{GROUP}Height*{}", number_text(y1 - y0))),
        ("LocPinX", "Width*0.5".to_owned()),
        ("LocPinY", "Height*0.5".to_owned()),
    ];
    for (name, text) in cells {
        put(&mut sheet.cells, name, formula(&text));
    }
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(&mut sheet.cells, flat, plain(0.0));
    }
    let blank = Drawn { paths: vec![figure_path(Figure::Rect, false, false)], fill: Fill::None, line: None, shadow: None, text: (ink, ink) };
    paint(&blank, &mut sheet);
    put(&mut sheet.cells, "FillPattern", plain(0.0));
    // The words: one line in the width of the group's block, the whole width while the picture is hidden.
    for (name, pt) in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].into_iter().zip(org.margins) {
        put(&mut sheet.cells, name, points(pt));
    }
    let mut characters = Section::new("Character", None);
    characters.append_row(row(0, None, vec![("Size", length(org.text_pt / 72.0)), ("Style", flag(true)), ("Color", colour(ink))]));
    sheet.insert_section(usize::MAX, Arc::new(characters));
    let mut paragraph = Section::new("Paragraph", None);
    paragraph.append_row(row(0, None, vec![("HorzAlign", plain(f64::from(org.align.0)))]));
    sheet.insert_section(usize::MAX, Arc::new(paragraph));
    sheet.insert_section(usize::MAX, Arc::new(part_section("name")));
    // The words in the group's width, beside a picture and widened while the card shows none, then the block that holds them.
    position_words(org, place, &mut sheet, GROUP);
    name_block(place, &mut sheet);
    let (field, shown) = name_field(org.kind, GROUP);
    let mut fields = Section::new("Field", None);
    fields.append_row(row(
        0,
        None,
        vec![
            ("Value", Cell::with_formula(&field, Some(Value::from_text(&shown))).with_unit("STR")),
            ("Format", string(TEXT_FORMAT)),
            ("Type", plain(0.0)),
        ],
    ));
    sheet.insert_section(usize::MAX, Arc::new(fields));
    inner_band_locks(&mut sheet);
    let text = Text { parts: vec![TextPart::Cp(0), TextPart::Fld { ix: 0, text: Arc::from(shown.as_str()) }], ..Text::default() };
    let name: Arc<str> = Arc::from("name");
    Shape {
        id,
        name: Some(Arc::clone(&name)),
        name_u: Some(name),
        kind: ShapeType::Shape,
        sheet: Arc::new(sheet),
        text: Some(Arc::new(text)),
        ..Shape::new(id)
    }
}
