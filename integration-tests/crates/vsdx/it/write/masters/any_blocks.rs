//! The master read back from a save has the form that `as_saved_alone` gives the one that was saved: any part of the seven cells of a text block, on any small master,
//! written from the model alone and saved into a file that does not hold the master yet (which is how a drop from a stencil reaches a file).

use diacraft_doc::{Document, Master};
use diacraft_testkit::package::{MasterSpec, NS_2012, NS_R, PageSpec, VsdxBuilder};
use diacraft_vsdx::{OriginalBytes, WriteOptions, as_saved_alone, write_with};
use proptest::prelude::*;

use crate::read_ok;

/// The seven cells of a text block.
const CELLS: [&str; 7] = ["TxtWidth", "TxtHeight", "TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtAngle"];

/// A shape of the master: whether it has a size, for each of [`CELLS`] whether it states it, and with a formula, and whether it holds a cell after a section, with the cells of
/// its block after that section (`true`) or before it. A save writes the cells it adds behind the last one.
#[derive(Clone, Debug)]
struct Node {
    sized: bool,
    tail: Option<bool>,
    cells: Vec<Option<bool>>,
}

/// The element of the shape `id` that states what `node` says, with `inside` in it.
fn element(id: u32, node: &Node, inside: &str) -> String {
    let size = if node.sized { "<Cell N=\"Width\" V=\"2\"/><Cell N=\"Height\" V=\"1\"/>" } else { "" };
    let stated: String = CELLS
        .iter()
        .zip(&node.cells)
        .filter_map(|(name, stated)| stated.map(|formula| (name, if formula { " F=\"Width*0.25\"" } else { "" })))
        .map(|(name, formula)| format!("<Cell N=\"{name}\" V=\"0.5\"{formula}/>"))
        .collect();
    let (kind, inside) = if inside.is_empty() { ("Shape", String::new()) } else { ("Group", format!("<Shapes>{inside}</Shapes>")) };
    let section = "<Section N=\"User\"><Row N=\"a\"><Cell N=\"Value\" V=\"1\"/></Row></Section><Cell N=\"LineWeight\" V=\"0.01\"/>";
    let cells = match node.tail {
        None => stated,
        Some(true) => format!("{section}{stated}"),
        Some(false) => format!("{stated}{section}"),
    };
    format!("<Shape ID=\"{id}\" Type=\"{kind}\">{size}{cells}{inside}</Shape>")
}

/// A stencil of one master whose shapes are numbered from `first`: the first holds the others when `grouped`.
fn file(first: u32, grouped: bool, nodes: &[Node]) -> Vec<u8> {
    let elements: Vec<String> = (first..).zip(nodes).map(|(id, node)| element(id, node, "")).collect();
    let shapes = match (grouped, nodes.split_first(), elements.split_first()) {
        (true, Some((outer, _)), Some((_, members))) => element(first, outer, &members.concat()),
        _ => elements.concat(),
    };
    let part = format!("<MasterContents xmlns=\"{NS_2012}\" xmlns:r=\"{NS_R}\"><Shapes>{shapes}</Shapes></MasterContents>");
    VsdxBuilder::new().master(MasterSpec::new(1, "Any").part(&part)).page(PageSpec::new(0, "Page-1")).build()
}

fn master() -> impl Strategy<Value = (u32, bool, Vec<Node>)> {
    let node = (any::<bool>(), prop::option::of(any::<bool>()), prop::collection::vec(prop::option::weighted(0.3, any::<bool>()), CELLS.len()))
        .prop_map(|(sized, tail, cells)| Node { sized, tail, cells });
    (prop_oneof![Just(1_u32), Just(5_u32)], any::<bool>(), prop::collection::vec(node, 1..=3))
}

/// The drawing of `doc` as it is written from the model alone.
fn written_new(doc: &Document) -> Document {
    let written = write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("the save: {e}"));
    read_ok(&written.bytes).0
}

/// A drawing opened from a file that has no master, with the master of `doc` added, and that drawing as it is saved into its file.
fn added_and_saved(doc: &Document) -> (Document, Document) {
    let bytes = VsdxBuilder::new().page(PageSpec::new(0, "Page-1")).build();
    let (empty, _) = read_ok(&bytes);
    let mut added = empty.clone();
    let mut master = Master::clone(doc.master(1).unwrap());
    master.leave_package();
    added.add_master(master).unwrap();
    let original = OriginalBytes { bytes: &bytes, baseline: Some(&empty) };
    let written = write_with(&added, Some(&original), &WriteOptions::default()).unwrap_or_else(|e| panic!("the save: {e}"));
    let back = read_ok(&written.bytes).0;
    (added, back)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn a_master_read_back_from_a_save_has_the_form_of_the_one_that_was_saved((first, grouped, nodes) in master()) {
        let (doc, _) = read_ok(&file(first, grouped, &nodes));
        let new = written_new(&doc);
        let (added, into) = added_and_saved(&doc);
        for (what, drawing, back) in [("written new", &doc, &new), ("saved into a file", &added, &into)] {
            let form = as_saved_alone(back, drawing.master(1).unwrap());
            let held = as_saved_alone(back, back.master(1).unwrap());
            prop_assert!(form.shapes == held.shapes && form.connects == held.connects, "{}: {:#?}", what, held.shapes);
            // The form of a master with the form is the master.
            prop_assert_eq!(&as_saved_alone(back, &held), &held, "{}", what);
        }
    }
}
