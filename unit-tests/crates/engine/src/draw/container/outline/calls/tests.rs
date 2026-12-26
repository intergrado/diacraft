//! The parts of a flowchart and of a pool as an earlier version drew them, and what they are once a theme has asked them.

use std::sync::Arc;

use super::*;
use crate::draw::page_mut;
use crate::stencil::container::{Side, container_shape, look};
use crate::stencil::swimlane::{Part, frame_shape, lane_shape, phase_shape, pool_frame_shape, pool_lane_shape};

const PAGE: u32 = 1;

fn part(side: Side, before: bool) -> Part<'static> {
    Part { id: 2, centre: (3.0, 3.0), size: (4.0, 2.0), side, band: 0.3, margin: 0.1, text: "Words", inch: 1.0, before }
}

/// A page with this shape and no other.
fn page_of(shape: Shape) -> Document {
    let mut doc = Document::new_blank();
    assert_eq!(doc.first_foreground_page().unwrap().id, PAGE);
    page_mut(&mut doc, PAGE).unwrap().push_shape(Arc::new(shape));
    doc
}

fn the_shape(doc: &Document) -> &Shape {
    doc.page(PAGE).unwrap().shapes.get(0).unwrap()
}

/// The formula of a cell, and its value where it has none.
fn holds(shape: &Shape, name: &str) -> String {
    let cell = shape.sheet.cell(name).unwrap_or_else(|| panic!("no {name}"));
    cell.formula.text().map_or_else(|| cell.value.as_ref().unwrap().text().to_owned(), str::to_owned)
}

fn sections(shape: &Shape) -> usize {
    shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").count()
}

/// The shape of today and the older one of the same part.
fn pair(make: impl Fn(&Part<'_>) -> Shape, side: Side) -> [Shape; 2] {
    [false, true].map(|before| make(&part(side, before)))
}

/// A phase, the frame of a pool and its lane: an earlier version left the heading open, with no section for it. Asked, the part is what DiaCraft draws today, cell for cell and row for row.
#[test]
fn a_heading_that_an_earlier_version_left_open_becomes_the_one_of_today() {
    for side in Side::AROUND {
        let kinds: [(&str, [Shape; 2]); 3] = [
            ("a phase", pair(phase_shape, side)),
            ("the frame of a pool", pair(|part| if part.before { older_pool_frame(part) } else { pool_frame_shape(part) }, side)),
            ("a lane of a pool", pair(|part| pool_lane_shape(part, 9), side)),
        ];
        for (name, [today, older]) in kinds {
            assert!(!is_from_before(&today) && is_from_before(&older), "{name}");
            assert_eq!(sections(&today), sections(&older) + 1, "{name} has a section for its heading");
            let mut doc = page_of(older);
            assert!(take(&mut doc, PAGE, &[vec![0]]).unwrap(), "{name}");
            let asked = the_shape(&doc);
            assert_eq!(asked.sheet.cells, today.sheet.cells, "{name}, its heading on {side:?}: the cells");
            for section in today.sheet.sections.iter().filter(|section| matches!(section.name.as_str(), "Geometry" | "Character")) {
                assert!(asked.sheet.sections.contains(section), "{name}, its heading on {side:?}: {section:?}");
            }
            assert_eq!(own_text(asked, STYLE_ROW), own_text(&today, STYLE_ROW), "{name}");
            assert!(!take(&mut doc, PAGE, &[vec![0]]).unwrap(), "{name} is asked once");
        }
    }
}

/// The frame of a pool as an earlier version drew it.
fn older_pool_frame(part: &Part<'_>) -> Shape {
    let mut shape = pool_frame_shape(part);
    let drawn = look(find_style("strip-centre").unwrap(), part.side, part.size, part.band);
    {
        let mut sheet = shape.counted_sheet();
        // (The weight of the line is the pool's own.)
        for (name, cell) in drawn.cells.into_iter().filter(|(name, _)| *name != "LineWeight") {
            sheet.set_cell(&CellAddr::direct(name), cell).unwrap();
        }
        let place = sheet.sheet.sections.iter().position(|section| section.name.as_str() == "Geometry").unwrap();
        sheet.retain_sections(|section| section.name.as_str() != "Geometry");
        for (n, section) in drawn.geometry.into_iter().enumerate() {
            sheet.insert_section(place + n, Arc::new(section));
        }
        let row = CellAddr::in_row("User", None, RowKey::name(STYLE_ROW), "Value");
        sheet.set_cell(&row, crate::stencil::text_cell("strip-centre")).unwrap();
    }
    swimlane::as_before(&mut shape);
    shape
}

#[test]
fn a_lane_the_frame_and_a_container_take_the_calls_and_their_numbers() {
    let older = |shape: Shape| {
        let mut shape = shape;
        swimlane::as_before(&mut shape);
        shape
    };
    for (name, shape) in [
        ("a lane", older(lane_shape(&part(Side::Left, false), 9))),
        ("the frame", older(frame_shape(&part(Side::Top, false)))),
        ("a container", older(gallery("frame"))),
        ("a tinted one", older(gallery("tint-strip"))),
    ] {
        let mut doc = page_of(shape);
        assert_eq!(holds(the_shape(&doc), "LineColor"), "RGB(89,89,89)", "{name}");
        assert!(take(&mut doc, PAGE, &[vec![0]]).unwrap(), "{name}");
        assert_eq!(holds(the_shape(&doc), "LineColor"), "THEMEVAL(\"LineColor\",RGB(89,89,89))", "{name}");
        assert_eq!(holds(the_shape(&doc), FILL_NUMBER), "102", "{name}");
        assert_eq!(the_shape(&doc).sheet.cell(GRADIENT).is_some(), name == "a tinted one", "{name}: a tint takes no gradient of a theme");
    }
}

fn gallery(style: &str) -> Shape {
    container_shape(&crate::stencil::container::Made {
        id: 2,
        centre: (3.0, 3.0),
        size: (4.0, 2.0),
        style: find_style(style).unwrap(),
        side: Side::Top,
        band: 0.3,
        margin: 0.1,
        resize: 0,
        heading: "Words",
    })
}

/// A part that a person coloured, filled or whose words a person moved keeps that, and takes what is left.
#[test]
fn what_a_person_changed_on_an_older_part_stays() {
    let red = || crate::stencil::container::colour(Rgb(255, 0, 0));
    let changed = |cells: &[(&str, Cell)]| {
        let mut shape = phase_shape(&part(Side::Top, true));
        for (name, cell) in cells {
            shape.counted_sheet().set_cell(&CellAddr::direct(name), cell.clone()).unwrap();
        }
        let mut doc = page_of(shape);
        let any = take(&mut doc, PAGE, &[vec![0]]).unwrap();
        (any, doc)
    };
    let (any, doc) = changed(&[("LineColor", red())]);
    assert!(!any && holds(the_shape(&doc), "LineColor") == "RGB(255,0,0)", "an edge of another colour, and nothing else is ours");
    for (what, cells) in
        [("a fill", vec![("FillPattern", number_cell(1.0)), ("FillForegnd", red())]), ("words moved", vec![("TxtPinX", number_cell(1.0))])]
    {
        let (any, doc) = changed(&cells);
        assert!(any, "{what}");
        assert_eq!(sections(the_shape(&doc)), sections(&phase_shape(&part(Side::Top, true))), "{what}: the heading stays as it is");
        for (name, cell) in &cells {
            assert_eq!(the_shape(&doc).sheet.cell(name), Some(cell), "{what}");
        }
    }
}

#[test]
fn a_shape_that_is_no_part_of_a_structure_and_an_instance_of_a_master_are_not_asked() {
    let mut plain = Shape::new(2);
    plain.kind = ShapeType::Shape;
    assert!(!is_from_before(&plain));
    let mut of_a_master = lane_shape(&part(Side::Left, true), 9);
    assert!(is_from_before(&of_a_master));
    of_a_master.master = Some(4);
    assert!(!is_from_before(&of_a_master));
}
