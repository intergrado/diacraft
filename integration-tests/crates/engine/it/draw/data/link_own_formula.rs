//! A sub-address that a person's own formula gives stays theirs: a rename of a shape and a change of the link's address write the reference anew only where the cell holds no
//! formula, a text, or the reference itself. The own formula follows by itself what it names.

use diacraft_doc::{Document, FormulaSlot, Owner, RowKey, SectionKey};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::sheetview::sheet_cross_pages::session_of;
use crate::{blank_session, check_session, run};

/// The page's name joined to a Shape Data value.
const OWN: &str = "Pages[Page-1]!ThePage!PAGENAME()&\"/\"&Prop.Row_1";

/// The text of the formula of the `SubAddress` cell of row `row` of shape `id` of page 1, if it has one of its own.
fn formula_of(d: &Document, id: u32, row: &str) -> Option<String> {
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).expect("the shape")).expect("the shape");
    let section = shape.sheet.section(&SectionKey::new("Hyperlink", None)).expect("the section");
    match &section.row(&RowKey::name(row)).expect("the row").cells.get("SubAddress")?.formula {
        FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    }
}

/// A rectangle and an ellipse, the ellipse with three links to the rectangle: `Row_1` a text, `Row_2` the reference, `Row_3` a formula of a person's own. → the session, the ellipse, the
/// rectangle.
fn linked() -> (Session, u32, u32) {
    let mut s = blank_session();
    let target = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let holder = drop_shape(&mut s, "ellipse", 6.0, 2.0);
    run(&mut s, "sheet.add_section", json!({"id": holder, "section": "Prop"}));
    run(&mut s, "sheet.set_cell", json!({"id": holder, "cell": "Prop.Row_1.Value", "formula": "=\"Rectangle\""}));
    let links = json!([{"sub_address": "Nowhere"}, {"sub_address": "Page-1/Rectangle"}, {"sub_address": "Nowhere"}]);
    run(&mut s, "hyperlink.set", json!({"id": holder, "links": links}));
    run(&mut s, "sheet.set_cell", json!({"id": holder, "cell": "Hyperlink.Row_1.SubAddress", "formula": "Page-1/Rectangle"}));
    run(&mut s, "sheet.set_cell", json!({"id": holder, "cell": "Hyperlink.Row_3.SubAddress", "formula": format!("={OWN}")}));
    (s, holder, target)
}

/// The sub-address each link of the shape `id` reads.
fn subs(s: &mut Session, id: u32) -> Vec<String> {
    let links = run(s, "hyperlink.list", json!({"id": id}))["links"].as_array().unwrap().clone();
    links.iter().map(|l| l["sub_address"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn a_rename_writes_the_id_into_the_text_and_the_reference_and_leaves_an_own_formula() {
    let (mut s, holder, target) = linked();
    assert_eq!(formula_of(doc(&s), holder, "Row_3").as_deref(), Some(OWN));
    assert_eq!(subs(&mut s, holder), ["Page-1/Rectangle"; 3]);
    run(&mut s, "shape.rename", json!({"id": target, "name": "Door"}));
    let reference = format!("Pages[Page-1]!ThePage!PAGENAME()&\"/Sheet.{target}\"");
    assert_eq!(formula_of(doc(&s), holder, "Row_1"), Some(reference.clone()), "the text link");
    assert_eq!(formula_of(doc(&s), holder, "Row_2"), Some(reference), "the reference");
    assert_eq!(formula_of(doc(&s), holder, "Row_3").as_deref(), Some(OWN), "a person's own formula");
    let by_id = format!("Page-1/Sheet.{target}");
    assert_eq!(subs(&mut s, holder), [by_id.clone(), by_id, "Page-1/Rectangle".to_owned()], "the own formula reads what it names");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_new_description_or_address_leaves_an_own_formula_alone() {
    let (mut s, holder, _) = linked();
    let changes: [Value; 3] = [
        json!({"name": "Row_3", "description": "Mine"}),
        json!({"name": "Row_3", "address": "https://example.org/a"}),
        json!({"name": "Row_3", "address": ""}),
    ];
    for change in changes {
        run(&mut s, "hyperlink.set", json!({"id": holder, "links": [{"name": "Row_1"}, {"name": "Row_2"}, change.clone()]}));
        assert_eq!(formula_of(doc(&s), holder, "Row_3").as_deref(), Some(OWN), "{change}");
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// The formula a master gives the row is the one the instance reads, and it is as much a person's own.
#[test]
fn an_own_formula_a_master_gives_stays_when_the_link_gains_an_address() {
    const GIVEN: &str = "\"Page-1/\"&\"Box\"";
    let shape = ShapeBuilder::new(5).row_cell("Hyperlink", None, RowKey::name("Row_1"), "Address", "").row_formula(
        "Hyperlink",
        None,
        RowKey::name("Row_1"),
        "SubAddress",
        GIVEN,
        "Page-1/Box",
    );
    let built = DocBuilder::new()
        .master(1, MasterBuilder::new().name("Linked").shape(shape))
        .page(1, PageBuilder::new().name("Page-1").shape(ShapeBuilder::new(10).master(1)))
        .build();
    let mut s = session_of(built);
    run(&mut s, "hyperlink.set", json!({"id": 10, "links": [{"name": "Row_1", "address": "https://example.org/a"}]}));
    let cell = run(&mut s, "sheet.cell", json!({"id": 10, "cell": "Hyperlink.Row_1.SubAddress"}));
    assert_eq!(cell["formula"], GIVEN, "{cell}");
    assert_eq!(check_session(&s), Ok(()));
}
