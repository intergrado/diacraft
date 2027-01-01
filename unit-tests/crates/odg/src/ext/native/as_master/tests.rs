use diacraft_doc::{CellExtra, CellName, ShapeType};

use super::*;
use crate::ext::names::Gone;
use crate::ext::native::{Frame, Native, gradient, reads_back as whole_reads_back, tier2_with};
use crate::ext::payload::MOST_ITEM_BYTES;
use crate::write::LeftSections;

const NATIVE: Native<'static> = Native {
    frame: Frame::TwoD { cx: 1.0, cy: 0.5, w: 2.0, h: 1.0, angle: 0.0, flip: (false, false) },
    style: &[],
    alt: None,
    geometry: false,
    outline_sections: 1,
    picture: false,
    connection: true,
    connector: false,
    object: false,
    route: None,
    glued: [None; 2],
    text: "",
    text_native: false,
    format: None,
    picture_bytes: None,
    expected: ShapeType::Unspecified,
    name: None,
    layer: None,
    outline: Some(Fp(7)),
    display: None,
};

fn cell(formula: Option<&str>, value: &str) -> Cell {
    Cell::read(formula, Some(value), Some("IN"), None, &mut 1_000)
}

/// A section of a flag and two rows, whose cells are given by `slot`: a formula for the flag and each `X`, and a constant for each `Y`.
fn section(ix: u32, slot: impl Fn(&'static str) -> Option<&'static str>, values: [&str; 3]) -> Section {
    let mut section = Section::new(GEOMETRY, Some(ix));
    section.cells.insert(CellName::new("NoShow"), cell(slot("FALSE"), values[0]));
    for (at, (kind, x)) in [("MoveTo", values[1]), ("LineTo", values[2])].into_iter().enumerate() {
        let mut row = Row { ix: Some(u32::try_from(at + 1).unwrap()), row_type: Some(Arc::from(kind)), ..Row::default() };
        row.cells.insert(CellName::new("X"), cell(slot("Width*0.5"), x));
        row.cells.insert(CellName::new("Y"), cell(None, "0"));
        section.rows.push(Arc::new(row));
    }
    section
}

fn theirs(ix: u32) -> Section {
    section(ix, Some, ["0", "0.1", "0.9"])
}

fn ours(ix: u32, values: [&str; 3]) -> Section {
    section(ix, |_| Some("Inh"), values)
}

fn shape(id: u32, sections: Vec<Section>) -> Arc<Shape> {
    let mut shape = Shape::new(id);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in [("Width", "2"), ("Height", "1")] {
        sheet.cells.insert(CellName::new(name), cell(None, value));
    }
    sheet.sections = sections.into_iter().map(Arc::new).collect();
    shape.master_shape = Some(6);
    Arc::new(shape)
}

/// The tier 2 of the shape 5 of page 1 with the sections `own`, which stands for a master's shape with `theirs` and leaves the sections `left` to it.
fn tier2_on(own: Vec<Section>, theirs: Vec<Section>, left: &[u32], n: &Native<'_>) -> Tier2 {
    let left: LeftSections = Arc::new(left.iter().map(|ix| (1, 5, Some(*ix))).collect());
    let (own, master) = (shape(5, own), shape(6, theirs));
    let mut outlines = MasterOutlines::default();
    let counterpart = Counterpart { shape: &master, page: 1, left: &left, outlines: &mut outlines };
    tier2_with(&own, n, gradient::Above::default(), (false, false), (&[], None), Some(counterpart)).0
}

fn tier2(own: Vec<Section>, theirs: Vec<Section>, left: &[u32]) -> Tier2 {
    tier2_on(own, theirs, left, &NATIVE)
}

/// The tokens for the sections of the item.
fn said(t: &Tier2) -> Option<String> {
    let text = t.as_master.as_ref()?.text()?;
    text.split_once(" z=2,1").map(|(_, tokens)| tokens.to_owned())
}

/// The numbers of the outlines carried whole.
fn whole(t: &Tier2) -> Vec<Option<u32>> {
    t.sections.iter().filter(|section| is_outline(section)).map(|section| section.ix).collect()
}

#[test]
fn a_section_that_is_the_masters_is_said_and_not_carried() {
    let t = tier2(vec![ours(0, ["0", "0.1", "0.9"])], vec![theirs(0)], &[]);
    assert_eq!((said(&t).as_deref(), whole(&t)), (Some(" c.0"), vec![]));
    assert_eq!(t.fps.get("fp-as-master"), Some(&Fp(7).text()), "the outline it was written with");
    // The values of the shape's own, in the order of the master's cells.
    let t = tier2(vec![ours(0, ["0", "0.2", "1.8"])], vec![theirs(0)], &[]);
    assert_eq!(said(&t).as_deref(), Some(" c.0=,0.2,,1.8"));
    // A cell that a resize worked out says no unit.
    let mut resized = ours(0, ["0", "0.2", "1.8"]);
    Arc::make_mut(resized.rows.first_mut().unwrap()).cells.get_mut("X").unwrap().unit = None;
    let t = tier2(vec![resized], vec![theirs(0)], &[]);
    assert_eq!(said(&t).as_deref(), Some(" c.0=,0.2,,1.8"));
    let stamp = master_geometry_fp(&shape(6, vec![theirs(0)]));
    assert_eq!(t.as_master.map(|item| item.stamp), Some(stamp));
}

/// What a shape does not hold is said so, and the sections of the markup that the shape has none of are not said to be gone: the item gives the outline.
#[test]
fn a_section_the_shape_leaves_to_its_master_is_said_so() {
    let t = tier2(vec![ours(2, ["0", "0.2", "1.8"]), ours(3, ["1", "0.1", "0.9"])], vec![theirs(2), theirs(3)], &[2]);
    assert_eq!((said(&t).as_deref(), whole(&t)), (Some(" i.2 c.3=1"), vec![]));
    assert!(t.gone.iter().all(|gone| !matches!(gone, Gone::Section(key) if key.name.as_str() == GEOMETRY)), "{:?}", t.gone);
}

/// Anything of the section, of a row or of a cell that a read of the item would not give back leaves the section whole beside the item for the other.
#[test]
fn a_section_that_differs_is_carried_whole_beside_the_item() {
    type Edit = fn(&mut Section);
    fn row(section: &mut Section, edit: fn(&mut Row)) {
        edit(Arc::make_mut(section.rows.first_mut().unwrap()));
    }
    fn x(row: &mut Row) -> &mut Cell {
        row.cells.get_mut("X").unwrap()
    }
    let edits: [(&str, Edit); 16] = [
        ("a formula of its own", |s| row(s, |r| *x(r) = cell(Some("Width*0.5"), "0.1"))),
        ("a constant over a formula", |s| row(s, |r| *x(r) = cell(None, "0.1"))),
        ("another constant", |s| row(s, |r| drop(r.cells.insert(CellName::new("Y"), cell(None, "1"))))),
        ("a constant that is inherited", |s| row(s, |r| drop(r.cells.insert(CellName::new("Y"), cell(Some("Inh"), "0"))))),
        ("another unit", |s| row(s, |r| x(r).unit = Some(Arc::from("MM")))),
        ("an error", |s| row(s, |r| x(r).error = Some(Arc::from("#DIV/0!")))),
        ("nodes in a cell", |s| row(s, |r| x(r).extra = Some(Arc::new(CellExtra { text: Some(Arc::from("t")), ..CellExtra::default() })))),
        ("a cell the master has not", |s| row(s, |r| drop(r.cells.insert(CellName::new("A"), cell(None, "1"))))),
        ("a cell too few", |s| row(s, |r| drop(r.cells.remove("X")))),
        ("an empty text", |s| row(s, |r| x(r).value = Some(Value::from_text("")))),
        ("another type of row", |s| row(s, |r| r.row_type = Some(Arc::from("ArcTo")))),
        ("another number of a row", |s| row(s, |r| r.ix = Some(9))),
        ("a deleted row", |s| row(s, |r| r.del = true)),
        ("a local name", |s| row(s, |r| r.local_name = Some(Arc::from("n")))),
        ("a row too many", |s| s.rows.push(Arc::new(Row { ix: Some(3), ..Row::default() }))),
        ("a deleted section", |s| s.del = true),
    ];
    for (what, edit) in edits {
        let mut own = ours(0, ["0", "0.1", "0.9"]);
        edit(&mut own);
        let t = tier2(vec![own, ours(1, ["0", "0.1", "0.9"])], vec![theirs(0), theirs(1)], &[]);
        assert_eq!((said(&t).as_deref(), whole(&t)), (Some(" c.1"), vec![Some(0)]), "{what}");
    }
}

/// A number that two sections have is the master's in neither, a section with no counterpart is the shape's own, and a value that is not there is said to be missing.
#[test]
fn what_has_no_one_counterpart_is_carried_whole() {
    let same = |ix| ours(ix, ["0", "0.1", "0.9"]);
    let t = tier2(vec![same(0), same(0), same(1)], vec![theirs(0), theirs(1)], &[]);
    assert_eq!((said(&t).as_deref(), whole(&t)), (Some(" c.1"), vec![Some(0), Some(0)]));
    let t = tier2(vec![same(0), same(1)], vec![theirs(0), theirs(0), theirs(1)], &[]);
    assert_eq!((said(&t).as_deref(), whole(&t)), (Some(" c.1"), vec![Some(0)]));
    let t = tier2(vec![same(0), same(7)], vec![theirs(0)], &[]);
    assert_eq!((said(&t).as_deref(), whole(&t)), (Some(" c.0"), vec![Some(7)]));
    let mut unsaved = same(0);
    unsaved.cells.get_mut("NoShow").unwrap().value = None;
    assert_eq!(said(&tier2(vec![unsaved], vec![theirs(0)], &[])).as_deref(), Some(" c.0=~"));
}

/// A line's outline and one written with another frame than the shape's say nothing of a size the values belong to, and an item past the bound is not written: the sections are carried whole.
#[test]
fn without_an_item_every_section_is_carried_whole() {
    let own = || vec![ours(0, ["0", "0.1", "0.9"])];
    let frames = [Frame::OneD, Frame::Segment, Frame::TwoD { cx: 1.0, cy: 0.5, w: 2.5, h: 1.0, angle: 0.0, flip: (false, false) }];
    for frame in frames {
        let t = tier2_on(own(), vec![theirs(0)], &[], &Native { frame, ..NATIVE });
        assert_eq!((said(&t), whole(&t)), (None, vec![Some(0)]), "{frame:?}");
    }
    let long = "9".repeat(MOST_ITEM_BYTES);
    let t = tier2(vec![ours(0, ["0", &long, "0.9"])], vec![theirs(0)], &[]);
    assert_eq!((said(&t), whole(&t)), (None, vec![Some(0)]));
    let t = tier2(vec![section(0, Some, ["0", "0.1", "0.9"])], vec![theirs(0)], &[]);
    assert_eq!((said(&t), whole(&t)), (None, vec![Some(0)]), "a shape with nothing of the master's");
}

/// Two shapes with one section are looked at once.
#[test]
fn equal_shapes_are_looked_at_once() {
    let (own, master) = (shape(5, vec![ours(0, ["0", "0.2", "1.8"])]), shape(6, vec![theirs(0)]));
    let left = LeftSections::default();
    let mut outlines = MasterOutlines::default();
    let mut spent = Vec::new();
    for _ in 0..3 {
        let counterpart = Counterpart { shape: &master, page: 1, left: &left, outlines: &mut outlines };
        let t = tier2_with(&own, &NATIVE, gradient::Above::default(), (false, false), (&[], None), Some(counterpart)).0;
        assert_eq!(said(&t).as_deref(), Some(" c.0=,0.2,,1.8"));
        spent.push(std::mem::take(&mut outlines.steps));
    }
    assert_eq!(spent, [7, 1, 1]);
}

/// The file made has to give each outline as the shape has it, and none it leaves to its master.
#[test]
fn the_file_made_is_held_to_the_outlines() {
    let sections = || vec![ours(0, ["0", "0.1", "0.9"]), ours(1, ["1", "0.1", "0.9"])];
    let t = tier2(sections(), vec![theirs(0), theirs(1)], &[1]);
    assert_eq!(said(&t).as_deref(), Some(" c.0 i.1"));
    let check = |sections: Vec<Section>| {
        let mut read = Shape::clone(&shape(5, sections));
        read.id = 5;
        whole_reads_back(&t, &read, 0.0, &mut 0)
    };
    assert_eq!(check(vec![ours(0, ["0", "0.1", "0.9"])]), Ok(()));
    let is_no_such = Err("an outline that is its master's");
    assert_eq!(check(vec![ours(0, ["0", "0.1", "0.8"])]), is_no_such, "another value");
    assert_eq!(check(vec![section(0, |_| None, ["0", "0.1", "0.9"])]), is_no_such, "constants");
    assert_eq!(check(vec![]), Err("an outline that is its master's, which is not in the file"));
    assert_eq!(check(sections()), Err("an outline the shape leaves to its master"));
    assert_eq!(check(vec![ours(0, ["0", "0.1", "0.9"]), ours(4, ["0", "0.1", "0.9"])]), is_no_such, "one that nothing says");
}

/// Every master whose shape an item can name is known before the items are made: the instance's own and, for a member, the shape's number. A shape with formulas of its own, a line and a shape
/// of no master name none.
#[test]
fn the_masters_that_items_may_name_are_known_before_them() {
    let of = |master: Option<u32>, master_shape: Option<u32>, section: Section, line: bool| {
        let mut shape = Shape::clone(&shape(5, vec![section]));
        (shape.master, shape.master_shape) = (master, master_shape);
        if line {
            Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("BeginX"), cell(None, "0"));
        }
        Arc::new(shape)
    };
    let inherited = || ours(0, ["0", "0.1", "0.9"]);
    let shapes = [
        of(Some(3), None, inherited(), false),
        of(None, Some(8), inherited(), false),
        of(Some(4), None, section(0, Some, ["0", "0.1", "0.9"]), false),
        of(Some(5), None, inherited(), true),
        of(None, None, inherited(), false),
    ];
    let mut outlines = MasterOutlines::default();
    outlines.may_name(shapes.iter());
    assert_eq!((outlines.named.instances, outlines.named.members), (HashSet::from([3]), HashSet::from([8])));
    assert!(outlines.steps > 0);
}

/// The item that a save into the file makes again for the shape 5 with the sections `own`, whose data in the file says `was`; and the tier 2 with it put in.
fn again(own: Vec<Section>, theirs: Vec<Section>, left: &[u32], was: &Tier2) -> Option<Tier2> {
    let left: LeftSections = Arc::new(left.iter().map(|ix| (1, 5, Some(*ix))).collect());
    let (own, master) = (shape(5, own), shape(6, theirs));
    let mut outlines = MasterOutlines::default();
    let item = Counterpart::found(&master, 1, &left, &mut outlines).said_again(&own, was)?;
    let mut t = was.clone();
    let mut gone = std::mem::take(&mut t.gone);
    item.put(&mut t, &own, &mut gone);
    t.gone = gone;
    Some(t)
}

/// The size and the values are those the shape has now. An outline that is no longer the master's is carried whole, one that is the master's again is said, and one the shape holds none of is left to
/// the master.
#[test]
fn the_item_of_a_shape_of_the_file_is_made_again() {
    let same = |ix| ours(ix, ["0", "0.1", "0.9"]);
    let was = tier2(vec![same(0), same(1)], vec![theirs(0), theirs(1)], &[]);
    let t = again(vec![ours(0, ["0", "0.2", "1.8"]), same(1)], vec![theirs(0), theirs(1)], &[], &was).unwrap();
    assert_eq!((said(&t).as_deref(), whole(&t)), (Some(" c.0=,0.2,,1.8 c.1"), vec![]));
    let t = again(vec![section(0, Some, ["0", "0.1", "0.9"]), same(1)], vec![theirs(0), theirs(1)], &[], &was).unwrap();
    assert_eq!((said(&t).as_deref(), whole(&t)), (Some(" c.1"), vec![Some(0)]), "a formula of its own");
    let t = again(vec![same(0), same(1)], vec![theirs(0), theirs(1)], &[], &t).unwrap();
    assert_eq!((said(&t).as_deref(), whole(&t)), (Some(" c.0 c.1"), vec![]), "the master's again");
    let t = again(vec![same(1)], vec![theirs(0), theirs(1)], &[], &t).unwrap();
    assert_eq!(said(&t).as_deref(), Some(" i.0 c.1"), "none of its own");
    let t = again(vec![same(0), same(1)], vec![theirs(0), theirs(1)], &[0], &t).unwrap();
    assert_eq!(said(&t).as_deref(), Some(" i.0 c.1"), "one that the copy of the shape holds for its values");
    // With every outline the shape's own there is nothing to say.
    let own = || vec![section(0, Some, ["0", "0.1", "0.9"]), section(1, Some, ["0", "0.1", "0.9"])];
    assert!(again(own(), vec![theirs(0), theirs(1)], &[], &was).is_none());
}

/// The master's stamp is the one it has now, and a size within the rounding of another program is as the file says it.
#[test]
fn the_stamp_is_the_masters_of_now_and_a_rounded_size_stays() {
    let same = || vec![ours(0, ["0", "0.1", "0.9"])];
    let was = tier2(same(), vec![theirs(0)], &[]);
    let edited = || section(0, |f| Some(if f == "Width*0.5" { "Width*0.25*2" } else { f }), ["0", "0.1", "0.9"]);
    let item = again(same(), vec![edited()], &[], &was).unwrap().as_master.unwrap();
    assert_eq!(item.stamp, master_geometry_fp(&shape(6, vec![edited()])));
    assert_ne!(Some(item.stamp), was.as_master.as_ref().map(|item| item.stamp));
    for (size, kept) in [((2.0003, 0.9998), true), ((2.001, 1.0), false), ((4.0, 1.0), false)] {
        let mut was = was.clone();
        was.as_master.as_mut().unwrap().size = size;
        let item = again(same(), vec![theirs(0)], &[], &was).unwrap().as_master.unwrap();
        assert_eq!(item.size == size, kept, "{size:?}: {:?}", item.size);
        assert!(kept || item.size == (2.0, 1.0));
    }
}

/// A file made before the item carries the outlines whole, and they stay so while the shape holds them as the file does: with formulas, or constants that are the master's. Once the shape holds
/// one as an instance does, it is said to be the master's.
#[test]
fn an_outline_the_file_carries_whole_stays_whole_until_the_shape_holds_another() {
    let constants = || section(1, |_| None, ["0", "0.1", "0.9"]);
    let own = || vec![section(0, Some, ["0", "0.1", "0.9"]), constants()];
    let masters = || vec![theirs(0), constants()];
    let was = Tier2 { sections: own().into_iter().map(Arc::new).collect(), ..Tier2::default() };
    assert!(again(own(), masters(), &[], &was).is_none());
    // The values of its formulas follow the size, which is no other outline.
    assert!(again(vec![section(0, Some, ["0", "0.2", "1.8"]), constants()], masters(), &[], &was).is_none());
    let t = again(vec![ours(0, ["0", "0.1", "0.9"]), constants()], masters(), &[], &was).unwrap();
    assert_eq!((said(&t).as_deref(), whole(&t)), (Some(" c.0"), vec![Some(1)]));
    // One that the file has with inherited cells is one that no item could say when it was written.
    let was = Tier2 { sections: vec![Arc::new(ours(0, ["0", "0.1", "0.9"]))], ..Tier2::default() };
    assert_eq!(said(&again(vec![ours(0, ["0", "0.1", "0.9"])], vec![theirs(0)], &[], &was).unwrap()).as_deref(), Some(" c.0"));
    // And one that nothing but the path says is no part of the data.
    assert!(again(vec![constants()], vec![constants()], &[], &Tier2::default()).is_none());
}
