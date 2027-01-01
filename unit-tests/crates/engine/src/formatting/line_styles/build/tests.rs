use super::{BOX, guid, master, unique_id};
use crate::line_styles::{END_DESIGNS, EndDesign, outline};
use crate::stencil::prefix_key;

/// The number a cell of `sheet` holds, or 0 when it has none.
fn number(cell: Option<&diacraft_doc::Cell>) -> f64 {
    cell.and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(0.0)
}

/// The width of the box of `design`: [`BOX`] times its hindmost figure point in line widths, never less than [`BOX`].
fn wanted_width(design: &EndDesign) -> f64 {
    let mut back = 0.0_f64;
    for part in design.parts {
        for figure in part.shapes {
            let (points, _) = outline(figure);
            for (x, _) in points {
                back = back.max(-x);
            }
        }
    }
    BOX * (back / 2.0).max(1.0)
}

#[test]
fn each_line_end_master_has_its_box_as_wide_as_where_the_line_stops() {
    for design in &END_DESIGNS {
        let made = master(design, 1, design.name, "");
        let top = made.shapes.get(0).unwrap();
        let wanted = wanted_width(design);
        let page_w = number(made.sheet.cell("PageWidth"));
        let page_h = number(made.sheet.cell("PageHeight"));
        assert_eq!(page_h, BOX, "{}: the page is as high as the box", design.id);
        assert!((page_w - wanted).abs() < 1.0e-6, "{}: the page is {page_w} wide, wanted {wanted}", design.id);
        assert_eq!(number(top.sheet.cell("Height")), BOX, "{}: the box is as high as BOX", design.id);
        assert!(
            (number(top.sheet.cell("Width")) - wanted).abs() < 1.0e-6,
            "{}: the box is {} wide, wanted {wanted}",
            design.id,
            number(top.sheet.cell("Width"))
        );
        assert!((number(top.sheet.cell("PinX")) - wanted).abs() < 1.0e-6, "{}: the pin is at the front edge", design.id);
        assert!((number(top.sheet.cell("LocPinX")) - wanted).abs() < 1.0e-6, "{}: the local pin is at the front edge", design.id);
        assert_eq!(number(top.sheet.cell("PinY")), BOX * 0.5, "{}: the pin is halfway up", design.id);
        assert_eq!(number(top.sheet.cell("LocPinY")), BOX * 0.5, "{}: the local pin is halfway up", design.id);
    }
}

#[test]
fn each_line_end_master_marks_filled_parts_and_narrows_strokes_to_the_line() {
    let (mut parts, mut line_strokes, mut filled) = (0_usize, 0_usize, 0_usize);
    for design in &END_DESIGNS {
        let made = master(design, 1, design.name, "");
        let top = made.shapes.get(0).unwrap();
        for member in top.children.iter() {
            parts += 1;
            let line_pattern = number(member.sheet.cell("LinePattern"));
            let line_weight = number(member.sheet.cell("LineWeight"));
            let fill_pattern = number(member.sheet.cell("FillPattern"));
            assert!(
                !(line_pattern != 0.0 && line_weight != 0.0),
                "{} part {}: LinePattern {line_pattern} with LineWeight {line_weight}",
                design.id,
                member.id
            );
            if line_pattern != 0.0 {
                line_strokes += 1;
                assert_eq!(line_weight, 0.0, "{} part {}: a line-weight stroke has LineWeight 0", design.id, member.id);
            } else if fill_pattern != 0.0 {
                filled += 1;
            }
        }
    }
    assert_eq!(parts, 42, "the 30 ends have 42 parts");
    assert_eq!(line_strokes, 14, "fourteen strokes are as thick as the line");
    assert_eq!(filled, 28, "nineteen filled figures and nine bands are filled");
}

#[test]
fn the_trim_widths_of_the_13_hollow_ends_are_what_the_renderer_measures() {
    const CHECKS: [(&str, f64); 13] = [
        ("reed-window", 8.0),
        ("kelp-eye", 11.5),
        ("tide-halo", 8.25),
        ("pebble-nest", 9.38),
        ("salt-lantern", 10.5),
        ("mooring-pin", 10.5),
        ("shell-crescent", 7.0),
        ("lentil-pair", 13.5),
        ("cove-socket", 5.88),
        ("harbor-cleat", 4.5),
        ("pier-gate", 7.0),
        ("twill-knot", 14.5),
        ("slip-hook", 7.12),
    ];
    for (id, wanted) in CHECKS {
        let design = END_DESIGNS.iter().find(|design| design.id == id).unwrap();
        let made = master(design, 1, design.name, "");
        let width = number(made.sheet.cell("PageWidth")) / BOX;
        assert!((width - wanted).abs() <= 0.01, "{id}: the box is {width} line widths wide, wanted {wanted}");
    }
}

#[test]
fn each_line_end_has_a_unique_id_of_its_own_and_differs_from_its_base_id() {
    let mut prefixes = Vec::new();
    for design in &END_DESIGNS {
        let made = unique_id(design);
        assert!(made.starts_with('{') && made.ends_with('}') && made.len() == 38, "{}: {made}", design.id);
        assert_eq!(made.as_bytes().get(15), Some(&b'4'), "{}: a version 4 GUID: {made}", design.id);
        assert_ne!(made, guid(design), "{}: the UniqueID is not the BaseID", design.id);
        prefixes.push(prefix_key(&made));
    }
    let count = prefixes.len();
    prefixes.sort_unstable();
    prefixes.dedup();
    assert_eq!(prefixes.len(), count, "every design differs in its first three groups");
}
