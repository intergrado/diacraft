//! The sets of an outline that are painted one after the other, with the shade of each. Every outline is composed for
//! the test.

use diacraft_doc::{CellAddr, FACES_ROW, RowKey, SectionKey, Shape};

use crate::support::drawing::{Drawing, cell_at, num, only, text};

/// The outline: a box seen from its corner, its top and its right side, all in a view box of 100 by 100.
const BOX: &str = "M 0 20 L 20 0 100 0 100 80 80 100 0 100 Z N M 0 20 L 20 0 100 0 80 20 Z N M 80 100 L 80 20 100 0 100 80 Z N";

/// A square, and a smaller one inside it, each a set.
const TWO: &str = "M 0 0 L 100 0 100 100 0 100 Z N M 20 20 L 80 20 80 80 20 80 Z N";

/// A custom shape of 4 cm by 4 cm whose geometry has these attributes.
fn shape_of(attributes: &str) -> Drawing {
    Drawing::a4().page(&format!(r#"<draw:custom-shape svg:width="4cm" svg:height="4cm"><draw:enhanced-geometry {attributes}/></draw:custom-shape>"#))
}

fn outline(ty: &str, path: &str) -> Drawing {
    shape_of(&format!(r#"svg:viewBox="0 0 100 100" draw:type="{ty}" draw:enhanced-path="{path}""#))
}

/// The `Value` of the row of the faces.
fn row(shape: &Shape) -> Option<String> {
    cell_at(&shape.sheet, &CellAddr::in_row("User", None, RowKey::name(FACES_ROW), "Value")).map(|value| text(Some(value)).to_owned())
}

/// `NoFill` of each section of the outline.
fn no_fill(shape: &Shape) -> Vec<bool> {
    let sections = (0..).map_while(|ix| shape.sheet.section(&SectionKey::new("Geometry", Some(ix))));
    sections.map(|s| s.cells.get("NoFill").is_some_and(|c| num(Some(c)) == 1.0)).collect()
}

fn read(ty: &str, path: &str) -> (Option<String>, Vec<bool>) {
    let (doc, report) = outline(ty, path).read();
    assert_eq!(report.warnings, Vec::<String>::new());
    (row(only(&doc)), no_fill(only(&doc)))
}

fn said(text: &str, no_fill: &[bool]) -> (Option<String>, Vec<bool>) {
    (Some(text.to_owned()), no_fill.to_vec())
}

#[test]
fn v214_the_faces_of_a_box_lie_on_its_figure_and_have_the_shades_of_the_type() {
    let on = [false, true, true];
    assert_eq!(read("cube", BOX), said("1,0;2,20;3,-20", &on));
    assert_eq!(read("can", BOX), said("1,0;2,40;3,40", &on), "the last shade of a type goes on");
    assert_eq!(read("paper", BOX), said("1,0;2,-20;3,-20", &on));
    assert_eq!(read("flowchart-magnetic-disk", BOX), said("1,0;2,0;3,0", &on), "a type with no shades");
}

#[test]
fn v215_a_set_with_no_fill_has_no_number() {
    let front_open = BOX.replacen(" N", " F N", 1);
    assert_eq!(read("cube", &front_open), said("-;1,0;2,20", &[true, false, false]));
}

#[test]
fn the_shades_of_every_type_that_has_some() {
    let ten = "M 0 0 L 100 0 100 100 Z N ".repeat(10);
    let cases: [(&[&str], [i8; 10]); 13] = [
        (&["can"], [0, 40, 40, 40, 40, 40, 40, 40, 40, 40]),
        (&["cube"], [0, 20, -20, -20, -20, -20, -20, -20, -20, -20]),
        (
            &["paper", "smiley", "horizontal-scroll", "vertical-scroll", "mso-spt53", "mso-spt54", "mso-spt107", "mso-spt108"],
            [0, -20, -20, -20, -20, -20, -20, -20, -20, -20],
        ),
        (&["mso-spt102", "mso-spt103", "mso-spt104", "mso-spt105"], [0, -30, -30, -30, -30, -30, -30, -30, -30, -30]),
        (&["quad-bevel", "col-502ad400", "mso-spt189"], [0, 20, -40, -20, 40, 40, 40, 40, 40, 40]),
        (&["col-60da8460"], [0, -20, -40, -40, 20, 40, 40, 40, 40, 40]),
        (&["mso-spt190"], [0, 20, -40, -20, 40, -40, -20, -20, -20, -20]),
        (&["mso-spt191", "mso-spt195", "mso-spt196"], [0, 20, -40, -20, 40, -40, -40, -40, -40, -40]),
        (&["mso-spt192"], [0, 20, -40, -20, 40, -40, 50, 50, 50, 50]),
        (&["mso-spt193", "mso-spt194", "mso-spt197", "mso-spt199", "mso-spt200"], [0, 20, -40, -20, 40, -40, -40, -40, -40, -40]),
        (&["mso-spt198"], [0, 20, -40, -20, 40, -20, -40, -40, -40, -40]),
        (&["bevel", "octagon-bevel", "ring", "non-primitive", "mso-spt188", "mso-spt201", "ooxml-can"], [0; 10]),
        (&["Can", "cube "], [0; 10]),
    ];
    for (types, shades) in cases {
        let expected: Vec<String> = shades.iter().enumerate().map(|(n, shade)| format!("{},{shade}", n + 1)).collect();
        for ty in types {
            assert_eq!(read(ty, &ten).0, Some(expected.join(";")), "{ty}");
        }
    }
}

#[test]
fn an_outline_of_one_filled_set_has_no_row_and_its_subpaths_stay_one_fill() {
    let ring = "M 0 0 L 100 0 100 100 0 100 Z M 20 20 L 80 20 80 80 20 80 Z N";
    assert_eq!(read("ring", ring), (None, vec![false, false]), "a hole of the set itself");
    let edge = "M 0 0 L 100 0 100 100 0 100 Z N M 20 20 L 80 20 80 80 20 80 Z F N";
    assert_eq!(read("cube", edge), (None, vec![false, true]));
    // Two subpaths of a set are in it.
    let framed = "M 0 0 L 100 0 100 100 0 100 Z N M 10 10 L 90 10 90 90 10 90 Z M 20 20 L 80 20 80 80 20 80 Z N";
    assert_eq!(read("cube", framed), said("1,0;2,20;2,20", &[false, true, true]));
}

#[test]
fn only_a_set_that_lies_whole_on_one_before_it_is_given_no_fill() {
    // The way round says nothing: ODF paints set over set.
    let against = "M 0 0 L 100 0 100 100 0 100 Z N M 20 20 L 20 80 80 80 80 20 Z N";
    assert_eq!(read("non-primitive", against), said("1,0;2,0", &[false, true]));
    let standing_out = "M 0 0 L 50 0 50 50 0 50 Z N M 25 25 L 75 25 75 75 25 75 Z N";
    assert_eq!(read("cube", standing_out), said("1,0;2,20", &[false, false]));
    let inner_first = "M 20 20 L 80 20 80 80 20 80 Z N M 0 0 L 100 0 100 100 0 100 Z N";
    assert_eq!(read("cube", inner_first), said("1,0;2,20", &[false, false]));
    // In the hole of the set before it, and in the notch of one.
    let in_the_hole = "M 0 0 L 100 0 100 100 0 100 Z M 20 20 L 80 20 80 80 20 80 Z N M 40 40 L 60 40 60 60 40 60 Z N";
    assert_eq!(read("cube", in_the_hole), said("1,0;1,0;2,20", &[false, false, false]));
    let notch = "M 0 0 L 50 50 100 0 100 100 0 100 Z N M 0 0 L 100 0 50 50 Z N";
    assert_eq!(read("cube", notch), said("1,0;2,20", &[false, false]));
    // Curves: the ellipse on top of a drum.
    let drum = "M 0 15 Y 50 0 X 100 15 L 100 85 Y 50 100 X 0 85 Z N M 0 15 Y 50 0 X 100 15 Y 50 30 X 0 15 Z N";
    assert_eq!(read("can", drum), said("1,0;2,40", &[false, true]));
}

#[test]
fn v217_a_letter_shades_the_set_it_stands_in_for_the_types_that_have_letters() {
    for (letter, shade) in [("H", "-40"), ("I", "-20"), ("J", "40"), ("K", "20"), ("H I", "-20"), ("I H", "-40")] {
        let path = TWO.replace("80 Z N", &format!("80 Z {letter} N"));
        for ty in ["non-primitive", "ooxml-can"] {
            assert_eq!(read(ty, &path), said(&format!("1,0;2,{shade},letter"), &[false, true]), "{ty} {letter}");
        }
        assert_eq!(read("cube", &path), said("1,0;2,20", &[false, true]), "a type with shades of its own passes the letters over");
        let (doc, _) = shape_of(&format!(r#"svg:viewBox="0 0 100 100" draw:enhanced-path="{path}""#)).read();
        assert_eq!(row(only(&doc)).as_deref(), Some("1,0;2,0"), "and so does a shape with no type");
    }
    // The place in the set does not matter, and the set ends with it.
    let first = "M 0 0 L 100 0 H 100 100 0 100 Z N M 20 20 L 80 20 80 80 20 80 Z N";
    let (doc, _) = outline("non-primitive", first).read();
    assert!(row(only(&doc)).is_none(), "a letter takes no parameters: the path breaks the syntax");
    let first = "H M 0 0 L 100 0 100 100 0 100 Z N M 20 20 L 80 20 80 80 20 80 Z N";
    assert_eq!(read("non-primitive", first), said("1,-40,letter;2,0", &[false, true]));
}

#[test]
fn a_face_with_no_line_of_its_own_is_covered_and_not_hidden() {
    // The body, the lid on it and the line around both, as a preset of DrawingML is written: only the last set is stroked.
    let path = "M 0 0 L 100 0 100 100 0 100 Z S N M 20 20 L 80 20 80 80 20 80 Z J S N M 0 0 L 100 0 100 100 0 100 Z F N";
    let (doc, _) = outline("ooxml-can", path).read();
    let shape = only(&doc);
    assert_eq!(row(shape).as_deref(), Some("1,0;2,40,letter;-"));
    let flags = |ix: u32| {
        let section = shape.sheet.section(&SectionKey::new("Geometry", Some(ix))).unwrap();
        ["NoFill", "NoLine", "NoShow"].map(|name| section.cells.get(name).map(|c| num(Some(c))))
    };
    let on = Some(1.0);
    assert_eq!([flags(0), flags(1), flags(2)], [[None, on, None], [on, on, None], [on, None, None]]);
    // A set the file neither fills nor strokes is hidden, as with no faces.
    let (doc, _) = outline("cube", &BOX.replacen(" N", " F S N", 1)).read();
    let first = only(&doc).sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap().cells.clone();
    assert_eq!((first.contains_key("NoShow"), first.contains_key("NoFill"), first.contains_key("NoLine")), (true, false, false));
}

#[test]
fn the_points_compared_are_counted_and_bounded() {
    let steps = |ty: &str, path: &str| outline(ty, path).read().1.work.face_steps;
    assert!((1..200).contains(&steps("cube", BOX)), "{}", steps("cube", BOX));
    assert_eq!(steps("rectangle", "M 0 0 L 100 0 100 100 0 100 Z N"), 0, "an outline of one set is not looked at");
    // More sets than are compared: they are painted one after the other all the same.
    let many: String = (0..65).map(|n| format!("M {n} {n} L 100 {n} 100 100 {n} 100 Z N ")).collect();
    let (doc, report) = outline("cube", &many).read();
    assert_eq!((no_fill(only(&doc)), report.work.face_steps), (vec![false; 65], 0));
    assert!(row(only(&doc)).is_some_and(|text| text.ends_with(";65,-20")));
}

#[test]
fn a_preset_that_the_file_has_no_path_of_has_the_faces_of_the_gallery() {
    let (doc, _) = shape_of(r#"svg:viewBox="0 0 21600 21600" draw:type="ooxml-can""#).read();
    let (faces, no_fill) = (row(only(&doc)).unwrap(), no_fill(only(&doc)));
    // The body, and the lighter lid on it.
    assert_eq!((faces.as_str(), no_fill), ("1,0;2,40,letter", vec![false, true]));
}
