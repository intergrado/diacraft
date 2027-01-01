//! **A shape of a master that says its geometry is the master's**, read. Every file is written by hand from the vectors: a group that is an instance of
//! master 1, whose shape 6 has one `Geometry` section, and members that stand for that shape. The stamps are those of the build ([`stamps`]).

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, FormulaSlot, Owner, Resolver, Row, Section, SectionKey, Shape, ShapeRef, SheetRef, Value};
use diacraft_odg::test_support::stamps;
use diacraft_odg::{Limits, ReadReport, WriteError, WriteOptions, read, read_partial, write_with};
use diacraft_testkit::door::{Outcome, engine_door};

use crate::ext::docfile_cost::file_of;
use crate::support::drawing::{Drawing, num, shape, without_package};
use crate::write::plan::write_core::{move_by, open, open_bytes, part, real};

const PATH: &str = "DiaCraft/document.xml";

pub(crate) const VIEW_BOX: &str = "0 0 21600 21600";

/// The outline of the member of V172: a line along its lower edge, from a tenth of its width to nine tenths.
pub(crate) const LINE: &str = "M 2160 21600 L 19440 21600 N";

/// The outline of a member with two sections.
pub(crate) const TWO_LINES: &str = "M 2160 21600 L 19440 21600 N M 0 0 L 21600 0 N";

/// The formula of the second `X` of the master's section.
pub(crate) const FORMULA: &str = "Width*0.9";

/// The width and the height of the members, inches.
const SIZE: (f64, f64) = (1.0, 0.75);

/// What a member's own style says of it beside its `ID` and the shape of the master it stands for.
#[derive(Clone)]
pub(crate) struct Member {
    /// The value of `as-master`.
    pub(crate) item: String,
    pub(crate) path: &'static str,
    pub(crate) size: (f64, f64),
    /// Where the left edge is, inches.
    pub(crate) x: f64,
    /// More attributes of the style.
    pub(crate) more: String,
    /// The outline the fingerprints are of.
    pub(crate) written: &'static str,
}

/// The `Geometry` section `ix` of a master's shape: a move to `X` 0.1 and a line whose `X` has the formula `formula`.
pub(crate) fn section(ix: u32, formula: &str) -> String {
    format!(
        r#"<diacraft:Section N="Geometry" IX="{ix}"><diacraft:Cell N="NoShow" V="0"/><diacraft:Row T="MoveTo" IX="1"><diacraft:Cell N="X" V="0.1" F="Width*0.1"/><diacraft:Cell N="Y" V="0"/></diacraft:Row><diacraft:Row T="LineTo" IX="2"><diacraft:Cell N="X" V="0.9" F="{formula}"/><diacraft:Cell N="Y" V="0"/></diacraft:Row></diacraft:Section>"#
    )
}

/// Master 1: a group whose member 6 has the sections `sections`.
pub(crate) fn master(sections: &str) -> String {
    format!(
        r#"<diacraft:master id="1" name="Box"><diacraft:shape id="5" type="Group"><diacraft:shape id="6" type="Shape"><diacraft:sheet><diacraft:Cell N="Width" V="1"/><diacraft:Cell N="Height" V="0.75"/>{sections}</diacraft:sheet></diacraft:shape></diacraft:shape></diacraft:master>"#
    )
}

/// The entry that makes the group of the page an instance of `master`.
pub(crate) fn instance(master: u32) -> String {
    format!(r#"<diacraft:group page="page1" name="Box" nth="1" master="{master}"/>"#)
}

/// The document file with the master and the instance of it.
pub(crate) fn file() -> String {
    file_of(&(master(&section(0, FORMULA)) + &instance(1)))
}

/// The stamp of the geometry of shape 6 of the master a document file holds.
pub(crate) fn stamp_of(file: &str) -> String {
    let mut drawing = Drawing::a4().page("");
    drawing.files.push((PATH.to_owned(), file.as_bytes().to_vec()));
    let (doc, _) = drawing.read();
    let master = doc.masters.get(0).unwrap();
    stamps::master_geometry(master.shapes.get(0).unwrap().children.get(0).unwrap())
}

/// The value of the item for the master, with the size and the tokens given.
pub(crate) fn item(size: &str, tokens: &str) -> String {
    format!("1 m.{} z={size} {tokens}", stamp_of(&file()))
}

/// The member of V172, with `item` as its item.
pub(crate) fn member(item: String) -> Member {
    Member { item, path: LINE, size: SIZE, x: 1.0, more: String::new(), written: LINE }
}

/// The group with the members, on a page, with the document file.
pub(crate) fn drawing(members: &[Member], file: &str) -> Drawing {
    let (mut styles, mut shapes) = (String::new(), String::new());
    for (at, m) in members.iter().enumerate() {
        let id = at + 10;
        let fp = stamps::custom_outline(m.written, VIEW_BOX, "non-primitive");
        styles.push_str(&format!(
            r#"<style:style style:name="gr{id}" style:family="graphic"><style:graphic-properties draw:fill="none" diacraft:version="1" diacraft:id="{id}" diacraft:master-shape="6" diacraft:as-master="{}" diacraft:fp-master="{fp}" diacraft:fp-as-master="{fp}"{}/></style:style>"#,
            m.item, m.more
        ));
        shapes.push_str(&format!(
            r#"<draw:custom-shape draw:style-name="gr{id}" svg:x="{}in" svg:y="2in" svg:width="{}in" svg:height="{}in"><text:p/><draw:enhanced-geometry svg:viewBox="{VIEW_BOX}" draw:type="non-primitive" draw:enhanced-path="{}"/></draw:custom-shape>"#,
            m.x, m.size.0, m.size.1, m.path
        ));
    }
    let mut drawing = Drawing::a4().auto(&styles).page(&format!(r#"<draw:g draw:name="Box">{shapes}</draw:g>"#));
    drawing.files.push((PATH.to_owned(), file.as_bytes().to_vec()));
    drawing
}

/// A member's shape at the top of the page: an instance of a master with one shape, whose geometry is the master's.
pub(crate) fn instance_at_the_top() -> Drawing {
    let one = master(&section(0, FORMULA)).replace(r#"<diacraft:shape id="5" type="Group">"#, "").replacen("</diacraft:shape>", "", 1);
    let mut drawing = drawing(&[member(item("1,0.75", "c.0"))], &file_of(&one));
    drawing.pages = drawing.pages.replace(r#"<draw:g draw:name="Box">"#, "").replace("</draw:g>", "");
    drawing.auto = drawing.auto.replace(r#"diacraft:master-shape="6""#, r#"diacraft:master="1""#);
    drawing
}

/// `n` members that say the same of the master's geometry, each at a place of its own.
pub(crate) fn equal(n: usize) -> Drawing {
    let item = item("1,0.75", "c.0");
    drawing(&(0..n).map(|k| Member { x: (k % 1000) as f64 / 100.0, ..member(item.clone()) }).collect::<Vec<_>>(), &file())
}

/// `n` members with a value of its own each, so that no two hold one geometry.
#[cfg(target_os = "linux")]
pub(crate) fn with_values(n: usize) -> Drawing {
    let head = item("1,0.75", "c.0=,0.");
    drawing(&(0..n).map(|k| member(format!("{head}{}", 100_001 + k))).collect::<Vec<_>>(), &file())
}

/// The first member of the group of the page.
pub(crate) fn first(doc: &Document) -> &Shape {
    member_at(doc, 0)
}

pub(crate) fn member_at(doc: &Document, at: usize) -> &Shape {
    shape(doc, 0, 0).children.get(at).unwrap()
}

pub(crate) fn geometry(shape: &Shape, ix: u32) -> Option<&Arc<Section>> {
    shape.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(ix))
}

/// The text of the formula and of the value of each cell of a section, in the order of the item's lists.
pub(crate) fn cells_of(section: &Section) -> Vec<(Option<&str>, Option<&str>)> {
    let said = |cell: &Cell| -> (Option<&'static str>, Option<String>) {
        let formula = match &cell.formula {
            FormulaSlot::Inherit => Some("Inh"),
            FormulaSlot::Local(_) => Some("a formula"),
            FormulaSlot::NoFormula => Some("No Formula"),
            FormulaSlot::Absent => None,
        };
        (formula, cell.value.as_ref().map(|v| v.text().to_owned()))
    };
    let all = section.cells.values().chain(section.rows.iter().flat_map(|row| row.cells.values()));
    all.map(|cell| (said(cell).0, cell.value.as_ref().map(Value::text))).collect()
}

/// The cells: what a member that takes the master's geometry holds.
pub(crate) fn the_masters() -> Vec<(Option<&'static str>, Option<&'static str>)> {
    vec![(None, Some("0")), (Some("Inh"), Some("0.1")), (None, Some("0")), (Some("Inh"), Some("0.9")), (None, Some("0"))]
}

/// That the shape has the outline of its markup alone: the line as a path gives it, with its end `end` inches from the left (or that share of the width, for a member an inch wide).
pub(crate) fn assert_the_path_stands(shape: &Shape, end: f64) {
    let rows = &geometry(shape, 0).expect("the outline of the markup").rows;
    assert_eq!(rows.len(), 2);
    let x = |at: usize| rows.get(at).and_then(|row| row.cells.get("X")).unwrap();
    assert!(!matches!(x(0).formula, FormulaSlot::Inherit) && !matches!(x(1).formula, FormulaSlot::Inherit), "nothing of it is the master's");
    let last = num(Some(x(1)));
    assert!((last - end).abs() < 1e-3, "{last}");
}

/// The numbers of the two warnings an item can give.
pub(crate) fn warned(report: &ReadReport) -> (u64, u64) {
    let of = |class: &str| report.warning_counts.get(class).copied().unwrap_or(0);
    (of("diacraft_stale"), of("diacraft_tier2_unreadable"))
}

/// V172.
#[test]
fn a_member_takes_its_masters_geometry_as_inherited_cells() {
    let (doc, report) = drawing(&[member(item("1,0.75", "c.0"))], &file()).read();
    let m = first(&doc);
    assert_eq!((m.id, m.master_shape), (10, Some(6)));
    let held = geometry(m, 0).expect("the section");
    assert_eq!(cells_of(held), the_masters());
    let types: Vec<_> = held.rows.iter().map(|row| (row.row_type.as_deref(), row.ix)).collect();
    assert_eq!(types, [(Some("MoveTo"), Some(1)), (Some("LineTo"), Some(2))]);
    assert_eq!(m.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count(), 1);
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
}

/// An instance at the top of the page names its master itself, and stands for the master's one top-level shape.
#[test]
fn an_instance_takes_the_geometry_of_its_masters_one_shape() {
    let (doc, report) = instance_at_the_top().read();
    let m = shape(&doc, 0, 0);
    assert_eq!(m.master, Some(1));
    assert_eq!(cells_of(geometry(m, 0).expect("the section")), the_masters());
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
}

/// The file leaves a number at its default out, so a `master` element with no `id` is the master numbered 0. An instance of it takes its outline as one of any other master does.
#[test]
fn a_master_with_no_id_is_the_master_numbered_zero() {
    let numbered_zero = file().replace(r#"<diacraft:master id="1" "#, "<diacraft:master ").replace(r#"master="1""#, r#"master="0""#);
    assert!(numbered_zero.contains(r#"<diacraft:master name="Box">"#), "{numbered_zero}");
    let stamp = stamp_of(&numbered_zero);
    let (doc, report) = drawing(&[member(format!("1 m.{stamp} z=1,0.75 c.0"))], &numbered_zero).read();
    assert_eq!(doc.masters.get(0).unwrap().id, 0);
    assert_eq!(cells_of(geometry(first(&doc), 0).expect("the section")), the_masters());
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
}

/// V173, and a member that holds no section of its own.
#[test]
fn values_that_differ_stand_over_the_masters() {
    let wide = Member { size: (2.0, 0.75), ..member(item("2,0.75", "c.0=,0.2,,1.8")) };
    let (doc, report) = drawing(&[wide], &file()).read();
    let mut expected = the_masters();
    (expected[1].1, expected[3].1) = (Some("0.2"), Some("1.8"));
    assert_eq!(cells_of(geometry(first(&doc), 0).unwrap()), expected);
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
    // A cell with no value, and a value with bytes that are escaped.
    let (doc, _) = drawing(&[member(item("1,0.75", "c.0=,~,,a_20b"))], &file()).read();
    let mut expected = the_masters();
    (expected[1].1, expected[3].1) = (None, Some("a b"));
    assert_eq!(cells_of(geometry(first(&doc), 0).unwrap()), expected);
    // A member that holds none shows the master's, and the outline of the markup is not made its own.
    let (doc, report) = drawing(&[member(item("1,0.75", "i.0"))], &file()).read();
    assert!(geometry(first(&doc), 0).is_none());
    assert_eq!(first(&doc).master_shape, Some(6));
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
}

/// One number of the path is another, and the link to the master goes with the item.
#[test]
fn a_path_changed_elsewhere_stands_and_the_item_goes() {
    let changed = Member { path: "M 2160 21600 L 10800 21600 N", ..member(item("1,0.75", "c.0")) };
    let (doc, report) = drawing(&[changed], &file()).read();
    assert_eq!(first(&doc).master_shape, None);
    assert_the_path_stands(first(&doc), 0.5);
    assert_eq!(warned(&report), (1, 0), "{:?}", report.warnings);
}

/// A move changes nothing of the item. At a size that is not the one the values belong to, a cell with a formula has no value of its own. One the master has a value for would read as the
/// master's, which is that of another size, so the outline of the markup stands for that shape, with the link to the master.
#[test]
fn a_moved_and_a_resized_member_keeps_the_item() {
    let moved = Member { x: 3.0, ..member(item("1,0.75", "c.0=,0.15")) };
    let (doc, report) = drawing(&[moved], &file()).read();
    assert_eq!(cells_of(geometry(first(&doc), 0).unwrap())[1], (Some("Inh"), Some("0.15")));
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
    for size in [(2.0, 0.75), (1.0, 1.0)] {
        let resized = Member { size, ..member(item("1,0.75", "c.0=,0.15")) };
        let (doc, report) = drawing(&[resized], &file()).read();
        assert_the_path_stands(first(&doc), 0.9 * size.0);
        assert_eq!(first(&doc).master_shape, Some(6), "the link stays");
        assert_eq!(warned(&report), (1, 0), "{:?}", report.warnings);
    }
    // Formulas the master has no value for are worked out on each shape, and constants are what they are.
    let unsaved = file().replace(r#" V="0.1""#, "").replace(r#" V="0.9""#, "");
    let resized = Member { size: (2.0, 0.75), ..member(format!("1 m.{} z=1,0.75 c.0=,0.15", stamp_of(&unsaved))) };
    let (doc, report) = drawing(&[resized], &unsaved).read();
    let mut expected = the_masters();
    (expected[1].1, expected[3].1) = (None, None);
    assert_eq!(cells_of(geometry(first(&doc), 0).unwrap()), expected);
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
    // Two roundings of another program's grid are no resize.
    let rounded = Member { size: (1.0005, 0.7495), ..member(item("1,0.75", "c.0")) };
    let (doc, _) = drawing(&[rounded], &file()).read();
    assert_eq!(cells_of(geometry(first(&doc), 0).unwrap()), the_masters());
}

/// The master is not in the file, or its geometry is another. The outline of the markup stands, and the link to the master where it is.
#[test]
fn a_missing_master_and_another_master_leave_the_path() {
    let one = [member(item("1,0.75", "c.0"))];
    let another = file_of(&(master(&section(0, "Width*0.8")) + &instance(1)));
    for file in [file_of(&instance(1)), another, file_of(&(master(&section(0, FORMULA)) + &instance(2)))] {
        let (doc, report) = drawing(&one, &file).read();
        assert_the_path_stands(first(&doc), 0.9);
        assert_eq!(first(&doc).master_shape, Some(6), "the link stays");
        assert_eq!(warned(&report), (1, 0), "{:?}", report.warnings);
    }
}

/// An item whose outline has no fingerprint is not one the outline can be judged by, and the outline stands.
#[test]
fn an_item_with_no_fingerprint_leaves_the_path() {
    let mut drawing = drawing(&[member(item("1,0.75", "c.0"))], &file());
    drawing.auto = drawing.auto.replace("diacraft:fp-as-master=", "diacraft:fp-later=");
    let (doc, report) = drawing.read();
    assert_the_path_stands(first(&doc), 0.9);
    assert_eq!(warned(&report), (1, 0), "{:?}", report.warnings);
}

/// Section 1 has a formula of its own, and is carried whole beside the item. One the item names too wins over it.
#[test]
fn a_section_of_its_own_stands_beside_the_item() {
    let file = file_of(&(master(&(section(0, FORMULA) + &section(1, FORMULA))) + &instance(1)));
    let own = "&lt;Sheet&gt;&lt;Section N=&quot;Geometry&quot; IX=&quot;1&quot;&gt;&lt;Row T=&quot;MoveTo&quot; IX=&quot;1&quot;&gt;&lt;Cell N=&quot;X&quot; V=&quot;0.3&quot; F=&quot;Width*0.3&quot;/&gt;&lt;/Row&gt;&lt;/Section&gt;&lt;/Sheet&gt;";
    let fp = stamps::custom_outline(TWO_LINES, VIEW_BOX, "non-primitive");
    for tokens in ["c.0", "c.0 c.1"] {
        let m = Member {
            path: TWO_LINES,
            written: TWO_LINES,
            more: format!(r#" diacraft:s-Geometry-1="{own}" diacraft:fp-s-Geometry-1="{fp}""#),
            ..member(format!("1 m.{} z=1,0.75 {tokens}", stamp_of(&file)))
        };
        let (doc, report) = drawing(&[m], &file).read();
        assert_eq!(cells_of(geometry(first(&doc), 0).unwrap()), the_masters());
        assert_eq!(cells_of(geometry(first(&doc), 1).unwrap()), [(Some("a formula"), Some("0.3"))], "{tokens}");
        assert_eq!(first(&doc).sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count(), 2);
        assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
    }
}

/// The items a read of `n` equal members spends.
fn equal_members(n: usize) -> (Document, u64) {
    let (doc, report) = drawing(&vec![member(item("1,0.75", "c.0")); n], &file()).read();
    (doc, report.work.items)
}

#[test]
fn five_hundred_equal_members_hold_one_geometry() {
    let (doc, items) = equal_members(500);
    let held = geometry(first(&doc), 0).unwrap();
    for at in 0..500 {
        assert!(Arc::ptr_eq(held, geometry(member_at(&doc, at), 0).unwrap()), "member {at}");
    }
    let (_, half) = equal_members(250);
    assert!(items * 10 < half * 2 * 12, "{items} items for 500 members, {half} for 250");
    // Their geometry is no part of what each costs: a member whose outline is read costs its rows and cells more.
    let own = Member { path: "M 2160 21600 L 10800 21600 N", ..member(item("1,0.75", "c.0")) };
    let (_, report) = drawing(&vec![own; 500], &file()).read();
    assert!(items + 500 * 20 < report.work.items, "{items} items with the master's geometry, {} without", report.work.items);
}

/// The outline of a member is looked through once for its fingerprint, and its text is held once for all the members that have it: a member with a long one is charged that look alone.
#[test]
fn a_long_outline_that_members_repeat_is_charged_its_look_alone() {
    const N: u64 = 200;
    let each = |path: &'static str| {
        let items = |n: u64| {
            let members = vec![Member { path, written: path, ..member(item("1,0.75", "c.0")) }; usize::try_from(n).unwrap()];
            drawing(&members, &file()).read().1.work.items
        };
        (items(2 * N) - items(N)) / N
    };
    let long: &'static str = Box::leak(format!("M 2160 21600 {}N", "L 19440 21600 ".repeat(500)).into_boxed_str());
    let (short, long, look) = (each(LINE), each(long), long.len() as u64 / 64);
    assert!(long - short <= look + 4, "{} items a member more for a path whose look costs {look}", long - short);
}

/// A list of units is of the lengths the markup gives. The master's cells keep the master's units, so members with a list of units each still hold one geometry.
#[test]
fn units_beside_the_item_leave_the_masters_cells() {
    let unit = |k: usize| format!(r#" diacraft:units="FT Geometry.0.*.X=U{k} Geometry.0.1.Y=MM""#);
    let members: Vec<Member> = (0..3).map(|k| Member { more: unit(k), ..member(item("1,0.75", "c.0")) }).collect();
    let (doc, report) = drawing(&members, &file()).read();
    let held = geometry(first(&doc), 0).unwrap();
    assert!(held.rows.iter().flat_map(|row| row.cells.values()).all(|cell| cell.unit.is_none()), "{held:?}");
    for at in 0..3 {
        assert!(Arc::ptr_eq(held, geometry(member_at(&doc, at), 0).unwrap()), "member {at}");
        assert_eq!(member_at(&doc, at).sheet.cell("Width").unwrap().unit.as_deref(), Some("FT"));
    }
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
}

/// V177, and the bounds of item 9: each value is left out, and the outline of the markup stands.
#[test]
fn a_value_that_does_not_read_leaves_the_path() {
    let m = stamp_of(&file());
    let head = format!("1 m.{m} z=1,0.75");
    let many = |n: usize| (0..n).map(|k| format!(" i.{k}")).collect::<String>();
    let values = [
        format!("{head} c.0 c.0"),
        format!("{head} c.0 i.0"),
        format!("{head} c.0=,0.2,,1.8,,7"),
        format!("{head} c.7"),
        format!("2 m.{m} z=1,0.75 c.0"),
        format!("{head}  c.0"),
        format!("{head} c.0=,0.2,"),
        format!("{head} c.0=,a b"),
        format!("{head} c.0=,_41"),
        format!("{head} c.0=,_4"),
        // The master's constant is not the shape's to change.
        format!("{head} c.0=1"),
        format!("{head} x.0"),
        format!("{head} c.00"),
        format!("1 m.{m} z=1 c.0"),
        format!("1 m.{m} z=nan,1 c.0"),
        format!("1 m.{} z=1,0.75 c.0", m.to_uppercase() + "0"),
        format!("{head}{}", many(8_193)),
        String::new(),
    ];
    for value in values {
        let (doc, report) = drawing(&[member(value.clone())], &file()).read();
        let shown: String = value.chars().take(80).collect();
        assert_the_path_stands(first(&doc), 0.9);
        assert_eq!(first(&doc).master_shape, Some(6), "{shown}");
        assert_eq!(warned(&report), (0, 1), "{shown}: {:?}", report.warnings);
    }
}

/// A value of 512 KiB is read, and one byte more is left out before it is looked at.
#[test]
fn a_value_past_the_bound_leaves_the_path() {
    let value = |len: usize| {
        let head = item("1,0.75", "c.0=,");
        let fill = "7".repeat(len - head.len());
        head + &fill
    };
    let (doc, report) = drawing(&[member(value(512 * 1024))], &file()).read();
    assert_eq!(cells_of(geometry(first(&doc), 0).unwrap())[1].0, Some("Inh"));
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
    let (doc, report) = drawing(&[member(value(512 * 1024 + 1))], &file()).read();
    assert_the_path_stands(first(&doc), 0.9);
    assert_eq!(warned(&report), (0, 1), "{:?}", report.warnings);
}

/// `MasterShape` names no shape of the master, or is no number at all.
#[test]
fn a_master_shape_that_names_no_shape_leaves_the_path() {
    for name in ["7", "x"] {
        let mut drawing = drawing(&[member(item("1,0.75", "c.0"))], &file());
        drawing.auto = drawing.auto.replace(r#"diacraft:master-shape="6""#, &format!(r#"diacraft:master-shape="{name}""#));
        let (doc, report) = drawing.read();
        assert_the_path_stands(first(&doc), 0.9);
        assert_eq!(warned(&report), (1, 0), "{:?}", report.warnings);
    }
}

/// A copy another program made of a shape is read from its markup alone: none of the item, and no word of it.
#[test]
fn an_item_on_a_copy_is_not_read() {
    let mut drawing = drawing(&[member(item("1,0.75", "c.0")), member(item("1,0.75", "c.0"))], &file());
    drawing.auto = drawing.auto.replace(r#"diacraft:id="11""#, r#"diacraft:id="10""#);
    let (doc, report) = drawing.read();
    assert_eq!(cells_of(geometry(first(&doc), 0).unwrap()), the_masters());
    assert_the_path_stands(member_at(&doc, 1), 0.9);
    assert_eq!(member_at(&doc, 1).master_shape, None);
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
}

/// The drawing as one flat document.
pub(crate) fn flat_document(drawing: &Drawing) -> String {
    let inner = |xml: &str, name: &str| {
        let (open, close) = (format!("<{name}>"), format!("</{name}>"));
        xml.split_once(&open).unwrap().1.rsplit_once(&close).unwrap().0.to_owned()
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document {} office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.graphics"><office:automatic-styles>{}{}</office:automatic-styles><office:master-styles>{}</office:master-styles><office:body>{}</office:body></office:document>"#,
        drawing.ns,
        drawing.styles_auto,
        drawing.auto,
        drawing.masters,
        inner(&drawing.content_xml(), "office:body")
    )
}

/// A flat drawing holds no masters (item 10).
#[test]
fn a_flat_drawing_leaves_the_path() {
    let flat = flat_document(&drawing(&[member(item("1,0.75", "c.0"))], &file()));
    let (doc, report) = read(flat.as_bytes(), &Limits::default()).unwrap();
    assert_the_path_stands(first(&doc), 0.9);
    assert_eq!(warned(&report), (1, 0), "{:?}", report.warnings);
}

/// Twenty thousand members with a list of their own each, over a master of a thousand rows: refused by the cap on items, in words.
#[test]
fn members_with_a_list_each_are_refused_by_the_cap() {
    let rows: String = (1..=1_000)
        .map(|ix| {
            format!(r#"<diacraft:Row T="LineTo" IX="{ix}"><diacraft:Cell N="X" V="0" F="Width*0"/><diacraft:Cell N="Y" V="0"/></diacraft:Row>"#)
        })
        .collect();
    let file = file_of(&(master(&format!(r#"<diacraft:Section N="Geometry" IX="0">{rows}</diacraft:Section>"#)) + &instance(1)));
    let m = stamp_of(&file);
    let members: Vec<Member> = (0..20_000).map(|k| member(format!("1 m.{m} z=1,0.75 c.0={k}"))).collect();
    let (result, report) = read_partial(&drawing(&members, &file).bytes(), &Limits::default());
    let refused = result.expect_err("the drawing is refused");
    assert_eq!(refused.class(), "too_many_items", "{refused}");
    assert!(!refused.to_string().is_empty());
    assert!(report.work.items <= Limits::default().max_items as u64, "nothing is made past the cap: {}", report.work.items);
}

/// The number a reader of cells has for the second `X` of a member, or that it works the formula out on the member.
fn read_as(doc: &Document) -> (Option<f64>, bool) {
    let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(doc.pages.get(0).unwrap().id), path: vec![0, 0] });
    let rows = Resolver::new(doc).effective_rows(&sheet, &SectionKey::new("Geometry", Some(0))).unwrap();
    let (_, x) = rows.get(1).unwrap().cells.iter().find(|(name, _)| name.as_str() == "X").unwrap();
    (x.value.cell.map(|cell| num(Some(cell))), x.holds_unsaved_formula())
}

/// What the picture, the pointer and a save read of a member of another size. A formula with no value anywhere is worked out by each of them. A cell with no value of its own whose master has one
/// reads as the master's, for the master's size, so such a member has the outline of the markup, which is right at any size.
#[test]
fn a_member_of_another_size_is_drawn_and_saved_at_its_own_size() {
    let resized = |file: &str| {
        let item = format!("1 m.{} z=1,0.75 c.0", stamp_of(file));
        drawing(&[Member { size: (2.0, 0.75), ..member(item) }], file)
    };
    let unsaved = file().replace(r#" V="0.1""#, "").replace(r#" V="0.9""#, "");
    let (doc, _) = resized(&unsaved).read();
    assert_eq!(read_as(&doc), (None, true));
    let (mut doc, _) = resized(&file()).read();
    let (end, worked) = read_as(&doc);
    assert!((end.unwrap() - 1.8).abs() < 1e-3 && !worked, "{end:?}");
    // The reason: with the sections of the item, the cell would read as the master's.
    let (small, _) = drawing(&[member(item("1,0.75", "c.0"))], &file()).read();
    let mut held = geometry(first(&small), 0).unwrap().as_ref().clone();
    Arc::make_mut(held.rows.get_mut(1).unwrap()).cells.get_mut("X").unwrap().value = None;
    let group = Arc::make_mut(Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(0).unwrap());
    let member = Arc::make_mut(group.children.get_mut(0).unwrap());
    Arc::make_mut(&mut member.sheet).sections = vec![Arc::new(held)];
    assert_eq!(read_as(&doc), (Some(0.9), false));
    // The engine opens, draws, moves and saves each of them, and opens what it wrote.
    for file in [unsaved, file()] {
        match engine_door(&resized(&file).bytes(), "odg", 0) {
            Outcome::Passed(passed) => assert!(passed.drawn && passed.saved == 3 && passed.reopened == 3, "{passed:?}"),
            other => panic!("{other:?}"),
        }
    }
}

/// A save of a moved instance keeps its geometry the master's.
#[test]
fn a_save_of_a_moved_instance_keeps_its_geometry() {
    let opened = open(&instance_at_the_top());
    let mut moved = opened.doc.clone();
    move_by(&mut moved, 0, 10, 1.0, 0.0);
    let saved = real(&moved, &opened.bytes, &opened.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let again = open_bytes(saved.bytes);
    let m = shape(&again.doc, 0, 0);
    assert_eq!((m.id, m.master), (10, Some(1)));
    assert_eq!(cells_of(geometry(m, 0).unwrap()), the_masters());
}

/// A save that writes the data of a member anew says again which of its geometry is the master's, and that a member holds none of its own: the file reads back as the model was.
#[test]
fn a_save_keeps_the_geometry_of_a_member() {
    let opened = open(&drawing(&[member(item("1,0.75", "c.0")), member(item("1,0.75", "i.0"))], &file()));
    let mut noted = opened.doc.clone();
    let page = Arc::make_mut(noted.pages.get_mut(0).unwrap());
    let group = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    for at in 0..2 {
        let member = Arc::make_mut(group.children.get_mut(at).unwrap());
        Arc::make_mut(&mut member.sheet).cells.insert(CellName::new("Comment"), Cell::constant(Value::from_text("kept")));
    }
    let saved = real(&noted, &opened.bytes, &opened.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let content = part(&saved.bytes, "content.xml");
    for tokens in ["c.0", "i.0"] {
        assert_eq!(content.matches(&format!(r#"diacraft:as-master="{}""#, item("1,0.75", tokens))).count(), 1, "{tokens}: {content}");
    }
    assert!(!content.contains("diacraft:s-Geometry-0="), "{content}");
    let again = open_bytes(saved.bytes);
    assert_eq!(cells_of(geometry(first(&again.doc), 0).unwrap()), the_masters());
    assert!(geometry(member_at(&again.doc, 1), 0).is_none(), "a member that shows the master's goes on showing it");
    assert_eq!((first(&again.doc).master_shape, member_at(&again.doc, 1).master_shape), (Some(6), Some(6)));
}

/// A drawing written from its model says again that the outline is the master's, and the file gives it back.
#[test]
fn a_drawing_written_from_its_model_says_the_geometry_is_the_masters() {
    let doc = without_package(&instance_at_the_top().read().0);
    let saved = write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("not saved: {e}"));
    let content = part(&saved.bytes, "content.xml");
    assert!(content.contains("diacraft:as-master=") && !content.contains("diacraft:s-Geometry-0="), "{content}");
    assert_eq!(cells_of(geometry(shape(&open_bytes(saved.bytes).doc, 0, 0), 0).unwrap()), the_masters());
}

/// A reader reads the master of such a shape ahead of the pages and again with the masters. A file whose items hold one of the two reads and not both is refused for its document file, before
/// a shape is written.
#[test]
fn a_document_file_past_the_items_of_its_second_read_is_refused_for_it() {
    let mut doc = without_package(&instance_at_the_top().read().0);
    let master = Arc::make_mut(doc.masters.get_mut(0).unwrap());
    let mut user = Section::new("User", None);
    for at in 0..4_000 {
        let mut row = Row { name: Some(Arc::from(format!("Row{at}"))), ..Row::default() };
        row.cells.insert(CellName::new("Value"), Cell::constant(Value::from_text("1")));
        user.rows.push(Arc::new(row));
    }
    Arc::make_mut(&mut Arc::make_mut(master.shapes.get_mut(0).unwrap()).sheet).sections.push(Arc::new(user));
    let save = |max_items: usize| {
        let limits = Limits { max_items, ..Limits::default() };
        write_with(&doc, None, &WriteOptions { limits, ..WriteOptions::default() })
    };
    let saved = save(Limits::default().max_items).unwrap_or_else(|e| panic!("not saved: {e}"));
    let work = read(&saved.bytes, &Limits::default()).unwrap().1.work;
    match save(usize::try_from(work.items - work.docfile_items / 4).unwrap()) {
        Err(WriteError::Limit { what, .. }) => assert!(what.contains("items to read DiaCraft's document file with"), "{what}"),
        other => panic!("{:?}", other.map(|written| written.bytes.len())),
    }
}
