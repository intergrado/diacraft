use diacraft_doc::{Document, Owner, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::super::glue::WHOLE_SHAPE;
use super::*;
use crate::draw::connectors::TO_PART_BASE;

const RIGHT: Option<P> = Some((1.0, 0.0));
const UP: Option<P> = Some((0.0, 1.0));
const LEFT: Option<P> = Some((-1.0, 0.0));
const DOWN: Option<P> = Some((0.0, -1.0));

const AT: &str = r#"svg:x="3cm" svg:y="4cm""#;
const TURNED: &str = r#"draw:transform="rotate (0.785398163397448) translate (5cm 5cm)""#;

/// The middles of the bottom, the right, the top and the left side, as DiaCraft's Rectangle lists them, with the angles outwards; ids 4 to 7.
const LISTED: &str = r#"draw:glue-points="10800 21600 21600 10800 10800 0 0 10800" draw:glue-point-leaving-directions="90 0 270 180""#;

/// A flat drawing of a custom shape `inside` holds the glue points of, with `geometry` on its enhanced geometry and `place` for its place, 4 by 2 centimetres.
fn drawing(place: &str, geometry: &str, inside: &str) -> Document {
    let file = format!(
        concat!(
            r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
            r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
            r#"office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3"><office:body><office:drawing><draw:page draw:name="p">"#,
            r#"<draw:custom-shape draw:name="a" xml:id="a" draw:id="a" {} svg:width="4cm" svg:height="2cm">{}<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" "#,
            r#"draw:type="non-primitive" {} draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#,
            r#"<draw:connector draw:start-shape="a" draw:start-glue-point="1" svg:x1="7cm" svg:y1="5cm" svg:x2="12cm" svg:y2="10cm"/>"#,
            r#"</draw:page></office:drawing></office:body></office:document>"#
        ),
        place, inside, geometry
    );
    crate::odgfile::read_odg(file.as_bytes(), &diacraft_odg::Limits::default()).unwrap().0
}

/// The ways out of the row `row` of the shape: the standard one and its own.
fn ways(doc: &Document, row: u32) -> (Option<P>, Option<P>) {
    let begin = stand(doc, row).unwrap();
    (begin.standard_way, begin.own_way)
}

/// Where the connector stands when it begins at the row `row` of the shape.
fn stand(doc: &Document, row: u32) -> Option<OdgStand> {
    let page = doc.pages.get(0).unwrap();
    let place = |at: usize| ShapeRef::top(Owner::Page(page.id), u32::try_from(at).unwrap());
    let id = page.shapes.get(0).unwrap().id;
    let reader = Reader::new(doc);
    let paths = HashMap::from([(id, place(0))]);
    let [begin, end] = OdgStands::new(&reader, page.id, 1.0).of(&paths, &place(1), [Some((id, TO_PART_BASE + row)), None])?;
    assert_eq!(end, None);
    let begin = begin.unwrap();
    assert_eq!(begin.target, id);
    Some(begin)
}

/// Rows 0 to 3 are the middles of the top, the left, the bottom and the right side.
#[test]
fn a_standard_point_leaves_by_its_side_and_by_none_when_two_are_as_near() {
    let doc = drawing(AT, "", "");
    assert_eq!([0, 1, 2, 3].map(|row| ways(&doc, row).0), [UP, LEFT, DOWN, RIGHT]);
    let doc = drawing(TURNED, "", "");
    assert_eq!([0, 1, 2, 3].map(|row| ways(&doc, row).0), [None; 4]);
}

/// What a `draw:glue-point` says is a direction of the page, whatever the turn of the shape. One that says none, 5 cm right of the middle of the box, is left by its right side, and one that says
/// only an axis by either end of it.
#[test]
fn a_glue_point_leaves_by_the_direction_it_says() {
    let point = |way: &str| format!(r#"<draw:glue-point draw:id="4" svg:x="5cm" svg:y="1cm" {way}/>"#);
    let says = |way: &str| point(&format!(r#"draw:escape-direction="{way}""#));
    for place in [AT, TURNED] {
        for (inside, way) in [
            (says("right"), RIGHT),
            (says("up"), UP),
            (says("left"), LEFT),
            (says("auto"), RIGHT),
            (point(""), RIGHT),
            (says("horizontal"), None),
            (says("vertical"), None),
        ] {
            assert_eq!(ways(&drawing(place, "", &inside), 4), (None, way), "{place} {inside}");
        }
    }
}

/// A point beside the box, level with its upper half or its lower one: neither way up or down crosses the shape.
#[test]
fn a_glue_point_beside_the_shape_is_left_up_or_down_as_it_says() {
    for (place, y) in [(AT, "-2cm"), (AT, "2cm"), (TURNED, "-2cm"), (TURNED, "2cm")] {
        for (says, way) in [("up", UP), ("down", DOWN)] {
            let inside = format!(r#"<draw:glue-point draw:id="4" svg:x="6cm" svg:y="{y}" draw:escape-direction="{says}"/>"#);
            assert_eq!(ways(&drawing(place, "", &inside), 4), (None, way), "{place} {inside}");
        }
    }
}

/// A shape of DiaCraft's own, 4 by 2, whose connection points face into it or, in a drawing of DiaCraft 0.3.0 and before, out of it: `cells` are the directions of the middles of the bottom, the right,
/// the top and the left side.
fn with_directions(cells: [P; 4]) -> Document {
    let places = [(2.0, 0.0), (4.0, 1.0), (2.0, 2.0), (0.0, 1.0)];
    let mut shape = ShapeBuilder::new(1);
    for (name, value) in [("PinX", 4.0), ("PinY", 4.0), ("Width", 4.0), ("Height", 2.0), ("LocPinX", 2.0), ("LocPinY", 1.0)] {
        shape = shape.cell(name, &f64::to_string(&value));
    }
    for (row, ((x, y), (dx, dy))) in (0..).zip(places.into_iter().zip(cells)) {
        for (name, value) in [("X", x), ("Y", y), ("DirX", dx), ("DirY", dy)] {
            shape = shape.row_cell("Connection", None, RowKey::Ix(row), name, &f64::to_string(&value));
        }
    }
    let mut line = ShapeBuilder::new(2);
    for (name, value) in [("BeginX", 6.0), ("BeginY", 4.0), ("EndX", 9.0), ("EndY", 7.0), ("ObjType", 2.0), ("ShapeRouteStyle", 1.0)] {
        line = line.cell(name, &f64::to_string(&value));
    }
    DocBuilder::new().page(1, PageBuilder::new().shape(shape).shape(line)).build()
}

#[test]
fn a_point_of_a_built_in_shape_is_left_by_its_side_whether_it_faces_in_or_out() {
    let sides = [DOWN, RIGHT, UP, LEFT];
    for cells in [[(0.0, 1.0), (-1.0, 0.0), (0.0, -1.0), (1.0, 0.0)], [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)], [(0.0, 0.0); 4]] {
        let doc = with_directions(cells);
        assert_eq!([0, 1, 2, 3].map(|row| ways(&doc, row).1), sides, "{cells:?}");
    }
}

/// How far two places are from one another, in thousandths of a centimetre: the place of `stand` and one in centimetres on an A4 page, y down.
fn off(doc: &Document, stand: &OdgStand, (x, y): (f64, f64)) -> f64 {
    let page = doc.pages.get(0).unwrap();
    let high = page.sheet.cell("PageHeight").and_then(|cell| cell.value.as_ref()?.number()).unwrap();
    ((stand.at.0 * 2.54 - x).hypot((high - stand.at.1) * 2.54 - y) * 1000.0).round()
}

/// A listed point is left by the side of the shape's box on the page that it stands nearest to, and not by the angle listed for it.
#[test]
fn a_listed_point_leaves_by_the_nearest_side_and_not_by_its_angle() {
    let doc = drawing(AT, LISTED, "");
    assert_eq!([4, 5, 6, 7].map(|row| ways(&doc, row).1), [DOWN, RIGHT, UP, LEFT]);
    // Turned 60 degrees counterclockwise about its middle, (5, 5).
    let doc = drawing(r#"draw:transform="rotate (1.0471975511966) translate (3.134cm 6.2321cm)""#, LISTED, "");
    assert_eq!([4, 5, 6, 7].map(|row| ways(&doc, row).1), [RIGHT, UP, LEFT, DOWN], "V211");
    assert!(off(&doc, &stand(&doc, 5).unwrap(), (6.0, 3.268)) <= 2.0, "{:?}", stand(&doc, 5));
    let doc = drawing(AT, &format!(r#"draw:mirror-horizontal="true" {LISTED}"#), "");
    assert_eq!([4, 5, 6, 7].map(|row| ways(&doc, row).1), [DOWN, LEFT, UP, RIGHT], "V212");
    assert!(off(&doc, &stand(&doc, 5).unwrap(), (3.0, 5.0)) <= 1.0, "{:?}", stand(&doc, 5));
    let five = LISTED.replace("0 10800\"", "0 10800 7560 6480\"").replace("270 180", "270 180 0");
    let doc = drawing(AT, &five, "");
    assert_eq!(ways(&doc, 8).1, UP, "V213");
    assert!(off(&doc, &stand(&doc, 8).unwrap(), (4.4, 4.6)) <= 1.0, "{:?}", stand(&doc, 8));
}

/// Where the next side is less than 0.01 cm farther, LibreOffice goes by the route: a corner, half way between two sides, the middle, and the middle of a side turned by 45 degrees.
#[test]
fn a_point_as_near_to_two_sides_has_no_way() {
    let at = |x: u32, y: u32| ways(&drawing(AT, &format!(r#"draw:glue-points="{x} {y}""#), ""), 4).1;
    assert_eq!([at(0, 0), at(21600, 21600), at(5400, 10800)], [None; 3]);
    // The middle has not even a side the engine's own rule sees it from, so nothing is said of the connector.
    assert_eq!(stand(&drawing(AT, r#"draw:glue-points="10800 10800""#, ""), 4), None);
    // 0.5 cm from the top, and as far from the left side but for 0.009 and 0.011 cm.
    assert_eq!([at(2700 + 49, 5400), at(2700 + 60, 5400)], [None, UP]);
    let doc = drawing(TURNED, LISTED, "");
    assert_eq!([4, 5, 6, 7].map(|row| ways(&doc, row).1), [None; 4]);
}

#[test]
fn a_glue_of_another_kind_and_a_shape_that_is_not_there_have_no_place() {
    let doc = drawing(AT, "", "");
    let page = doc.pages.get(0).unwrap();
    let id = page.shapes.get(0).unwrap().id;
    let place = |at: u32| ShapeRef::top(Owner::Page(page.id), at);
    let reader = Reader::new(&doc);
    let mut stands = OdgStands::new(&reader, page.id, 1.0);
    let paths = HashMap::from([(id, place(0))]);
    for glue in [(id, 0), (id, TO_PART_BASE + 9), (id + 7, WHOLE_SHAPE)] {
        assert!(stands.of(&paths, &place(1), [Some(glue), None]).is_none(), "{glue:?}");
    }
    assert_eq!(stands.of(&paths, &place(1), [None, None]), Some([None, None]));
}
