//! The raise of a master's shape numbers on any small master, saved into its file and written from the model alone.

use diacraft_doc::{Document, Master, SectionKey};
use diacraft_testkit::package::{MasterSpec, NS_2012, NS_R, PageSpec, VsdxBuilder};
use diacraft_vsdx::{OriginalBytes, WriteOptions, numbered_as_saved, write_with};
use proptest::prelude::*;

use crate::{direct, read_ok};

/// The number of the group on the page, an instance of the master. Its members follow it.
const INSTANCE: u32 = 100;

/// The `ID` of a shape that has no number.
const NO_NUMBERS: [&str; 3] = [" ID=\"4x\"", " ID=\"\"", ""];

/// A shape of the master.
#[derive(Clone, Debug)]
struct Node {
    /// Its number, or the `ID` of one that has none.
    id: Result<u32, &'static str>,
    /// The place of the shape that holds it: one before it, or none.
    within: Option<usize>,
    /// The number its formula names, that of its `User` row, and that of the member of the instance that stands for it.
    names: [u32; 3],
}

/// The number that the file says, or the text it has in place of one.
fn id_attribute(id: Result<u32, &'static str>) -> String {
    id.map_or_else(str::to_owned, |id| format!(" ID=\"{id}\""))
}

/// The element of the shape at `at` with those in it.
fn element(nodes: &[Node], at: usize) -> String {
    let (node, [formula, row, _]) = (&nodes[at], nodes[at].names);
    let inside: String = (0..nodes.len()).filter(|&other| nodes[other].within == Some(at)).map(|other| element(nodes, other)).collect();
    let (kind, inside) = if inside.is_empty() { ("Shape", inside) } else { ("Group", format!("<Shapes>{inside}</Shapes>")) };
    format!(
        "<Shape{} Type=\"{kind}\"><Cell N=\"Width\" V=\"1\"/><Cell N=\"Height\" V=\"1\" F=\"Sheet.{formula}!Width*2\"/>\
         <Section N=\"User\"><Row N=\"Follows\"><Cell N=\"Value\" V=\"{row}\"/></Row></Section>{inside}</Shape>",
        id_attribute(node.id)
    )
}

/// A file with a master of these shapes, connects of the first two numbers that each shape names, and an instance with a member for each shape.
fn file(nodes: &[Node]) -> Vec<u8> {
    let shapes: String = (0..nodes.len()).filter(|&at| nodes[at].within.is_none()).map(|at| element(nodes, at)).collect();
    let connects: String = nodes
        .iter()
        .map(|node| format!("<Connect FromSheet=\"{}\" FromCell=\"BeginX\" ToSheet=\"{}\" ToCell=\"PinX\"/>", node.names[0], node.names[1]))
        .collect();
    let part =
        format!("<MasterContents xmlns=\"{NS_2012}\" xmlns:r=\"{NS_R}\"><Shapes>{shapes}</Shapes><Connects>{connects}</Connects></MasterContents>");
    let members: String = (INSTANCE + 1..).zip(nodes).map(|(id, node)| format!("<Shape ID=\"{id}\" MasterShape=\"{}\"/>", node.names[2])).collect();
    let instance = format!("<Shape ID=\"{INSTANCE}\" Type=\"Group\" Master=\"1\"><Shapes>{members}</Shapes></Shape>");
    VsdxBuilder::new().master(MasterSpec::new(1, "Any").part(&part)).page(PageSpec::new(0, "Page-1").shapes(&instance)).build()
}

/// The places of the shapes of `nodes` within `group` in the order of the file, a group before its members.
fn order(nodes: &[Node], group: Option<usize>) -> Vec<usize> {
    let held = (0..nodes.len()).filter(|&at| nodes[at].within == group);
    held.flat_map(|at| [vec![at], order(nodes, Some(at))].concat()).collect()
}

/// The numbers of the shapes of the master, a group before its members. That of a shape with no number is read as 0.
fn ids(master: &Master) -> Vec<u32> {
    master.shapes.walk().map(|(shape, _)| shape.id).collect()
}

/// The place in [`ids`] of the shape that each number names which the master or an instance holds: those of the formulas and the rows, of the connects, and of the members.
fn named(doc: &Document) -> Vec<Option<usize>> {
    let master = doc.master(1).unwrap();
    let mut numbers = Vec::new();
    for (shape, _) in master.shapes.walk() {
        let formula = direct(&shape.sheet, "Height").formula.text().unwrap_or_default().to_owned();
        numbers.push(formula.strip_prefix("Sheet.").and_then(|rest| rest.split_once('!')).unwrap().0.parse().unwrap());
        let row = shape.sheet.section(&SectionKey::new("User", None)).unwrap().rows.iter().next().unwrap();
        numbers.push(row.cells.get("Value").unwrap().value.as_ref().unwrap().text().parse().unwrap());
    }
    numbers.extend(master.connects.iter().flat_map(|connect| [connect.from_sheet, connect.to_sheet]));
    numbers.extend(doc.pages.iter().flat_map(|page| page.shapes.walk()).filter_map(|(shape, _)| shape.master_shape));
    numbers.into_iter().map(|number: u32| ids(master).iter().position(|id| *id == number)).collect()
}

/// A number of a shape: a low one more often than not, one that another shape gets by the raise, or one near the largest.
fn number() -> impl Strategy<Value = u32> {
    prop_oneof![8 => 0..14u32, 1 => u32::MAX - 8..u32::MAX]
}

/// Masters of up to six shapes, each with a number of its own or with none.
fn master() -> impl Strategy<Value = Vec<Node>> {
    let shape = (0..12usize, prop::option::of(any::<prop::sample::Index>()), [number(), number(), number()]);
    let numbers = prop::collection::hash_set(number(), 6).prop_map(|numbers| numbers.into_iter().collect::<Vec<_>>()).prop_shuffle();
    (numbers, prop::collection::vec(shape, 1..=6)).prop_map(|(numbers, shapes)| {
        let node = |(at, (odd, within, names)): (usize, (usize, Option<prop::sample::Index>, [u32; 3]))| {
            let id = NO_NUMBERS.get(odd).map_or(Ok(numbers[at]), |text| Err(*text));
            Node { id, within: within.filter(|_| at > 0).map(|within| within.index(at)), names }
        };
        shapes.into_iter().enumerate().map(node).collect()
    })
}

/// The drawing of the file as it is saved into, and as it is written from the model alone, read again.
fn saved(doc: &Document, bytes: &[u8]) -> [Document; 2] {
    let original = OriginalBytes { bytes, baseline: Some(doc) };
    let options = WriteOptions::default();
    [Some(&original), None].map(|original| {
        let written = write_with(doc, original, &options).unwrap_or_else(|e| panic!("the save: {e}"));
        read_ok(&written.bytes).0
    })
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 512,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    /// A save raises all the numbers of a master by one amount where one is under 4, so that none is under 5, and none of them where one is too large for that. A shape with no number stays without.
    /// The master that a caller asks for is the one of the file, and the next save raises nothing.
    #[test]
    fn a_save_raises_the_numbers_of_a_master_by_one_amount(nodes in master()) {
        let bytes = file(&nodes);
        let (doc, _) = read_ok(&bytes);
        let numbers = || nodes.iter().filter_map(|node| node.id.ok());
        let raise = numbers().min().filter(|low| *low < 4).map(|low| if low == 0 { 5 } else { 4 });
        let raise = raise.filter(|raise| numbers().all(|id| id < u32::MAX - raise));
        let wanted: Vec<u32> = order(&nodes, None).into_iter().map(|at| nodes[at].id.map_or(0, |id| id + raise.unwrap_or(0))).collect();
        let master = doc.master(1).unwrap();
        let given = numbered_as_saved(master);
        prop_assert_eq!(given.is_some(), raise.is_some());
        let given = given.as_ref().unwrap_or(master);
        for back in saved(&doc, &bytes) {
            let held = back.master(1).unwrap();
            prop_assert_eq!(&ids(held), &wanted);
            prop_assert_eq!((&held.shapes, &held.connects), (&given.shapes, &given.connects));
            prop_assert!(numbered_as_saved(held).is_none());
        }
    }

    /// What a formula, a `User` row, a connect and a member of an instance name is the same shape in the file, or none where they named none, whatever numbers the shapes are given.
    #[test]
    fn a_number_names_the_same_shape_after_the_save_or_none(nodes in master()) {
        // Beside a shape numbered 0, one with no number is read as 0 too, and the first of them is the one that is named.
        prop_assume!(nodes.iter().all(|node| node.id != Ok(0)) || nodes.iter().all(|node| node.id.is_ok()));
        let bytes = file(&nodes);
        let (doc, _) = read_ok(&bytes);
        for back in saved(&doc, &bytes) {
            prop_assert_eq!(named(&back), named(&doc));
        }
    }
}

/// A master of the group 1 with the members 2 and 3, where the last names a shape 5 in each way that a number can name one. The save gives the group the number 5, and what named none names the
/// number 9, which no shape has.
#[test]
fn what_names_no_shape_of_the_master_names_none_after_the_save() {
    let member = |id, names| Node { id: Ok(id), within: Some(0), names };
    let bytes = file(&[Node { id: Ok(1), within: None, names: [2, 3, 1] }, member(2, [3, 1, 2]), member(3, [5, 5, 5])]);
    let (doc, _) = read_ok(&bytes);
    let of_the_last = [4, 5, 10, 11, 14];
    assert_eq!(of_the_last.map(|at| named(&doc)[at]), [None; 5], "before the save");
    for back in saved(&doc, &bytes) {
        let master = back.master(1).unwrap();
        assert_eq!(ids(master), [5, 6, 7]);
        let last = master.shapes.walk().last().unwrap().0;
        assert_eq!(direct(&last.sheet, "Height").formula.text(), Some("Sheet.9!Width*2"));
        assert_eq!(named(&back), named(&doc));
        assert_eq!(of_the_last.map(|at| named(&back)[at]), [None; 5], "a formula, a row, both ends of a connect and a member");
    }
}
