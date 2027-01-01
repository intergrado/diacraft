use super::*;
use crate::ext::payload::MOST_ITEM_BYTES;

/// The formulas of a master's shape: one for each cell but the flips.
const THEIRS: [Told<'static>; 7] = [
    ("PinX", Some("Sheet.6!Width-0.3"), "1.7"),
    ("PinY", Some("Sheet.5!Height-0.3"), "0.7"),
    ("LocPinX", Some("Width*0.5"), "0.1"),
    ("LocPinY", Some("Height*0"), "0"),
    ("Width", Some("GUARD(0.2)"), "0.2"),
    ("Height", Some("GUARD(0.2)"), "0.2"),
    ("Angle", Some("GUARD(30 deg)"), "0.5"),
];

/// A cell by its name, its formula and its value.
type Told<'t> = (&'t str, Option<&'t str>, &'t str);

fn cell(formula: Option<&str>, value: &str) -> Cell {
    Cell::read(formula, Some(value), None, None, &mut 1_000)
}

fn shape(id: u32, cells: &[Told<'_>]) -> Arc<Shape> {
    let mut shape = Shape::new(id);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, formula, value) in cells {
        sheet.cells.insert(CellName::new(name), cell(*formula, value));
    }
    Arc::new(shape)
}

/// A shape that has every cell from the master, with these in the place of its own.
fn ours(others: &[Told<'_>]) -> Arc<Shape> {
    let mut cells: Vec<Told<'_>> = THEIRS.iter().map(|(name, _, value)| (*name, Some("Inh"), *value)).collect();
    cells.retain(|(name, _, _)| others.iter().all(|other| other.0 != *name));
    cells.extend_from_slice(others);
    shape(11, &cells)
}

fn found(own: &Shape) -> Option<FrameOfMaster> {
    FrameOfMaster::of(&own.sheet, &shape(7, &THEIRS), &mut MasterOutlines::default())
}

/// The cells that the item of `own` names, where the data carries the cells `carried` of it.
fn said(own: &Shape, carried: &[&str], turn: PageTurn, was: Option<&FrameAsMaster>) -> (Option<String>, Tier2) {
    let mut t = Tier2::default();
    for name in carried {
        t.cells.insert(CellName::new(name), own.sheet.cells.get(*name).unwrap().clone());
    }
    found(own).unwrap().put(&mut t, &own.sheet, turn, was);
    let text = t.frame_as_master.as_ref().map(|item| item.text().unwrap());
    (text.map(|text| text.splitn(3, ' ').nth(2).unwrap_or_default().to_owned()), t)
}

#[test]
fn a_cell_is_the_masters_where_it_inherits_a_formula() {
    let every = found(&ours(&[])).unwrap().cells;
    assert!(THEIRS.iter().all(|(name, _, _)| every.holds(FrameCell::of(name).unwrap())) && !every.holds(FrameCell::FlipX));
    let own: [(&str, Cell); 5] = [
        ("a number", cell(None, "0.2")),
        ("the text of the master's, typed", cell(Some("GUARD(0.2)"), "0.2")),
        ("no formula", cell(Some("No Formula"), "0.2")),
        ("an error", Cell { error: Some(Arc::from("#DIV/0!")), ..cell(Some("Inh"), "0.2") }),
        (
            "nodes",
            Cell { extra: Some(Arc::new(diacraft_doc::CellExtra { text: Some(Arc::from("t")), ..Default::default() })), ..cell(Some("Inh"), "0.2") },
        ),
    ];
    for (what, cell) in own {
        let mut other = Shape::clone(&ours(&[]));
        Arc::make_mut(&mut other.sheet).cells.insert(CellName::new("Width"), cell);
        let cells = found(&other).unwrap().cells;
        assert!(!cells.holds(FrameCell::Width) && cells.holds(FrameCell::Height), "{what}");
    }
    // A cell that the master has none of, or as a number.
    assert!(!found(&ours(&[("FlipX", Some("Inh"), "0")])).unwrap().cells.holds(FrameCell::FlipX));
    // A turn in another unit than the master's, which is the one it is read in.
    let mut turned = Shape::clone(&ours(&[]));
    Arc::make_mut(&mut turned.sheet).cells.get_mut("Angle").unwrap().unit = Some(Arc::from("DEG"));
    assert!(!found(&turned).unwrap().cells.holds(FrameCell::Angle));
    // A shape with two ends, and one that has nothing from the master.
    assert!(found(&ours(&[("BeginX", None, "1")])).is_none());
    assert!(found(&shape(11, &[("Width", None, "1")])).is_none());
}

/// The place of the pin is judged by the formula itself, by which the reader works the pin out; every other cell goes on inheriting.
#[test]
fn the_place_of_the_pin_is_judged_by_the_masters_formula() {
    let own = ours(&[]);
    let judged = found(&own).unwrap().judged(&own).unwrap();
    let text = |name: &str| judged.sheet.cells.get(name).unwrap().formula.text().map(str::to_owned);
    assert_eq!(
        (text("LocPinX").as_deref(), text("LocPinY").as_deref(), text("Width")),
        (Some("Width*0.5"), Some("Height*0"), Some("Inh".to_owned()))
    );
    let numbers = ours(&[("LocPinX", None, "0.1"), ("LocPinY", None, "0")]);
    assert!(found(&numbers).unwrap().judged(&numbers).is_none());
}

/// With one cell that the reader does not give, the item names each that is the master's, so that the reader can tell what another program changed.
#[test]
fn the_item_names_every_cell_of_the_masters_or_none() {
    let own = ours(&[("Height", None, "0.25")]);
    assert_eq!(said(&own, &[], PageTurn::NONE, None).0, None);
    let (text, t) = said(&own, &["PinX", "Height"], PageTurn::NONE, None);
    assert_eq!(text.as_deref(), Some("c.PinX=1.7 c.PinY=0.7 c.LocPinX=0.1 c.LocPinY=0 c.Width=0.2 c.Angle=0.5"));
    assert_eq!(t.cells.keys().map(CellName::as_str).collect::<Vec<_>>(), ["Height"], "what is the shape's own is carried");
}

/// A turn is said as the page shows it. The pin is where it is in the frame of the group.
#[test]
fn a_turn_is_said_as_the_page_shows_it() {
    let turn = PageTurn { angle: 0.25, flips: (-1.0, 1.0) };
    let (text, _) = said(&ours(&[]), &["Angle"], turn, None);
    assert_eq!(text.as_deref(), Some("c.PinX=1.7 c.PinY=0.7 c.LocPinX=0.1 c.LocPinY=0 c.Width=0.2 c.Height=0.2 c.Angle=-0.25"));
}

/// 13 digits, and the text that the file has for a value that is the same length. A value that is no number is its text, and none is `~`.
#[test]
fn a_value_keeps_the_text_that_the_file_has() {
    let own = ours(&[("Width", Some("Inh"), "0.30000000000000004"), ("PinY", Some("Inh"), "word"), ("Angle", None, "0")]);
    let (text, t) = said(&own, &["Width"], PageTurn::NONE, None);
    assert_eq!(text.as_deref(), Some("c.PinX=1.7 c.PinY=word c.LocPinX=0.1 c.LocPinY=0 c.Width=0.3 c.Height=0.2"));
    let mut was = t.frame_as_master.unwrap();
    for held in &mut was.cells {
        if held.cell == FrameCell::Width {
            held.value = Some("3.0000000000001E-1".to_owned());
        }
    }
    let (text, _) = said(&own, &["Width"], PageTurn::NONE, Some(&was));
    assert!(text.unwrap().contains(" c.Width=3.0000000000001E-1 "));
    let mut none = Shape::clone(&own);
    Arc::make_mut(&mut none.sheet).cells.get_mut("PinX").unwrap().value = None;
    assert!(said(&none, &["Width"], PageTurn::NONE, None).0.unwrap().starts_with("c.PinX=~ "));
}

/// A value that the item has no room for leaves the cells where they were.
#[test]
fn a_value_that_is_too_long_leaves_the_cells() {
    let long = "x".repeat(MOST_ITEM_BYTES);
    let (text, t) = said(&ours(&[("Width", Some("Inh"), &long)]), &["Width"], PageTurn::NONE, None);
    assert_eq!((text, t.cells.len()), (None, 1));
}

#[test]
fn a_changed_slot_or_value_is_an_edit_of_the_item() {
    let was = ours(&[]);
    let moved = |others: &[Told<'_>]| is_moved(&was.sheet, &ours(others).sheet);
    assert!(!moved(&[]) && !moved(&[("Width", Some("Inh"), "0.20000000000000004")]));
    assert!(moved(&[("Width", Some("Inh"), "0.21")]) && moved(&[("Width", None, "0.2")]) && moved(&[("Width", Some("GUARD(0.2)"), "0.2")]));
    // The reader of the markup gives the middle its formula, and the shape may have it from its master as well.
    assert!(!moved(&[("LocPinX", Some("Width*0.5"), "0.1")]));
    assert!(moved(&[("LocPinX", Some("Width*0.5"), "0.2")]) && moved(&[("LocPinX", Some("Width*0.4"), "0.1")]) && moved(&[("LocPinX", None, "0.1")]));
    // A cell that is the shape's own in both is no part of the item.
    let own = |value: &str| ours(&[("Width", None, value)]);
    assert!(!is_moved(&own("0.2").sheet, &own("0.9").sheet));
}

/// The cells that the item names follow the drawing as those of `cells` do, and so does one that the shape has from its master since. One that the read left out is not taken for the drawing's.
#[test]
fn an_opened_item_is_among_the_cells_that_follow_the_drawing() {
    let own = ours(&[]);
    let (now, item) = (found(&own), said(&ours(&[("Height", None, "1")]), &["Width"], PageTurn::NONE, None).1.frame_as_master);
    let names = |t: &Tier2| t.cells.keys().map(|name| name.as_str().to_owned()).collect::<Vec<_>>();
    let mut t =
        Tier2 { frame_as_master: item.clone(), gone: vec![Gone::Cell("PinX".to_owned()), Gone::Cell("LineCap".to_owned())], ..Tier2::default() };
    assert_eq!(open(&mut t, now.as_ref(), &own.sheet, &[]), item);
    let mut all: Vec<_> = THEIRS.iter().map(|told| told.0).filter(|name| *name != "LocPinX").collect();
    all.sort_unstable();
    let mut opened = names(&t);
    opened.sort();
    assert_eq!((opened, t.gone.len()), (all.into_iter().map(str::to_owned).collect(), 1));
    // With no master now, what the item named is still looked at, but for what the read left out.
    let mut t = Tier2 { frame_as_master: item, ..Tier2::default() };
    open(&mut t, None, &own.sheet, &[Key::Cell("PinX".to_owned())]);
    let opened = names(&t);
    assert!(opened.iter().any(|name| name == "Width") && opened.iter().all(|name| name != "PinX" && name != "Height"), "{opened:?}");
}
