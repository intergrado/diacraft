//! What the summary of a draw.io save says of a file that was opened and saved with no edit (M-OUT-WARN): a shape that goes back by
//! its library name is counted only for the rows and locks of its own sheet, since its master's were never in the file and an open brings them again.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, RowKey, Shape, Value};
use diacraft_mxfile::library;
use diacraft_testkit::mxfile::{mxfile, plain_page};

use crate::io::formats::drawiofile::drawio_save_group_1d::counted;
use crate::io::formats::drawiofile::drawio_save_shapes::{box_geometry, boxed, letter, one_page, reopen};

const BEHAVIOUR: &str = "drawio_write_behaviour_dropped";
const LOCK: &str = "drawio_write_lock_dropped";

/// The style of the shape a row of the key table is drawn by: its name, the icon it names with the key that holds it, and what meets its condition.
fn style_of_row(row: &library::Row) -> String {
    let (name, icon) = row.key.split_once('|').map_or((row.key, None), |(name, icon)| (name, Some(icon)));
    let mut style = format!("shape={name};");
    if let Some(icon) = icon {
        let key = if name.ends_with("productIcon") || name.contains("kubernetes") || name.ends_with("hexIcon") {
            "prIcon"
        } else if name.contains(".group") {
            "grIcon"
        } else {
            "resIcon"
        };
        style.push_str(&format!("{key}={icon};"));
    }
    for (key, value) in row.written() {
        style.push_str(&format!("{key}={value};"));
    }
    style
}

/// Whether the row is one of the cloud, Kubernetes, BPMN or flowchart libraries.
fn is_of_the_four(row: &library::Row) -> bool {
    row.target.starts_with("cloud")
        || ["mxgraph.kubernetes.", "mxgraph.bpmn.", "mxgraph.flowchart."].iter().any(|library| row.key.starts_with(library))
}

/// A file of one cell for each master of the four libraries' rows, with no words and no look of its own, in rows of ten.
fn one_of_each() -> (String, usize) {
    let mut seen = BTreeSet::new();
    let mut cells = String::new();
    for row in library::rows().iter().filter(|row| row.kind == library::Kind::Master && is_of_the_four(row)) {
        if !seen.insert(row.target) {
            continue;
        }
        let n = seen.len();
        let (x, y) = ((n % 10) * 100 + 20, (n / 10) * 100 + 20);
        cells.push_str(&format!(
            "<mxCell id=\"c{n}\" style=\"{}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"60\" height=\"60\" as=\"geometry\"/></mxCell>",
            style_of_row(row)
        ));
    }
    (mxfile(&[plain_page("Page-1", &cells)]), seen.len())
}

fn top_shapes(doc: &Document) -> Vec<Arc<Shape>> {
    doc.pages.get(0).map(|p| p.shapes.iter().cloned().collect()).unwrap_or_default()
}

#[test]
fn icons_that_were_opened_and_saved_with_no_edit_lost_no_behaviour_and_no_protection() {
    let (xml, masters) = one_of_each();
    let doc = reopen(&xml);
    let instances = top_shapes(&doc).into_iter().filter(|shape| shape.master.is_some()).count();
    assert_eq!(instances, masters, "every shape opens as its master's instance");
    assert_eq!(counted(&doc, BEHAVIOUR), 0);
    assert_eq!(counted(&doc, LOCK), 0);
}

/// Sets the cell at `addr` of the shape at `at` of the first page, as a person's own edit does.
fn edit(doc: &mut Document, at: usize, addr: &CellAddr, cell: Cell) {
    let page = Arc::make_mut(doc.pages.get_mut(0).expect("a page"));
    let shape = Arc::make_mut(page.shapes.get_mut(at).expect("the shape"));
    Arc::make_mut(&mut shape.sheet).set_cell(addr, cell).expect("the cell is set");
}

fn one() -> Cell {
    Cell::constant(Value::from_number(1.0).expect("a number"))
}

#[test]
fn a_persons_own_protection_and_action_row_are_counted_once() {
    let cells = |id: &str, x: u32| {
        format!(
            "<mxCell id=\"{id}\" style=\"shape=mxgraph.aws4.resourceIcon;resIcon=mxgraph.aws4.lambda;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"20\" width=\"60\" height=\"60\" as=\"geometry\"/></mxCell>"
        )
    };
    let xml = mxfile(&[plain_page("Page-1", &format!("{}{}", cells("a", 20), cells("b", 120)))]);
    let mut doc = reopen(&xml);
    assert_eq!((counted(&doc, BEHAVIOUR), counted(&doc, LOCK)), (0, 0), "before the edit");
    edit(&mut doc, 0, &CellAddr::direct("LockFormat"), one());
    edit(&mut doc, 1, &CellAddr::in_row("Actions", None, RowKey::name("Mine"), "Menu"), Cell::constant(Value::from_text("Mine")));
    assert_eq!(counted(&doc, LOCK), 1);
    assert_eq!(counted(&doc, BEHAVIOUR), 1);
}

/// A shape of DiaCraft's own with a handle goes back by its outline, and its handle is counted as before.
#[test]
fn a_shape_of_our_own_with_a_handle_is_counted_as_before() {
    let shape = box_geometry(boxed(1, 4.0, 4.0, 2.0, 1.0), 2.0, 1.0).row_cell("Control", None, RowKey::name("row_1"), "X", "1");
    let doc = one_page(letter().shape(shape));
    assert_eq!(counted(&doc, BEHAVIOUR), 1);
}
