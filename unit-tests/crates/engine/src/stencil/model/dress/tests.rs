use diacraft_doc::{Document, Owner, ShapeRef, SheetRef};

use super::*;
use crate::stencil::{MasterSpec, Outline, ensure_master};

static DATA: [FieldDef; 2] = [
    FieldDef { row: "Depth", label: "Depth", kind: FieldKind::Number, value: "1.5 m", prompt: "" },
    FieldDef { row: "Count", label: "Count", kind: FieldKind::Number, value: "1524", prompt: "" },
];
static DRESS: Dress = Dress { data: &DATA, ..Dress::NONE };
static MORE: More = More { dress: Some(&DRESS), hidden: false, brings: &[] };
static SPEC: MasterSpec =
    MasterSpec { id: "t.dress", name: "Dress", width: 1.0, height: 1.0, identity: (200, 90), outline: Outline::Ellipse, points: &[], more: &MORE };

#[test]
fn a_number_field_written_with_a_unit_shows_the_unit_and_one_without_is_as_before() {
    let mut doc = Document::new_blank();
    let id = ensure_master(&mut doc, &SPEC).unwrap();
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Master(id), 0));
    let listed = crate::draw::shapedata::read_sheet(&doc, &sheet).unwrap();
    let field = |row: &str| listed.fields.iter().find(|field| field.row == row).unwrap_or_else(|| panic!("no row {row}"));
    let depth = field("Depth");
    assert_eq!(depth.unit.as_deref(), Some("M"));
    assert_eq!(depth.shown, "1.5 m");
    assert!(depth.value.parse::<f64>().is_ok_and(|value| (value - 1.5 / 0.0254).abs() < 1.0e-9), "the value in inches: {}", depth.value);
    let count = field("Count");
    assert_eq!(count.unit, None);
    assert_eq!(count.shown, "1524");
    assert_eq!(count.value, "1524");
}
