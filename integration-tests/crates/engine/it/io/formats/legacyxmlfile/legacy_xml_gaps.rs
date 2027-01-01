//! **The connection points of an old drawing are numbered without a gap when it is opened**: the rows, the list of connections and the
//! ends of the lines. A part number of the file means the row with that number, a cell alone means the place among the rows. The files are written here.

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{EndGlue, connector_info};
use serde_json::{Value, json};

use crate::io::formats::legacyxmlfile::legacy_xml_open::document;
use crate::io::formats::legacyxmlfile::legacy_xml_routes::{
    BEGIN, DYNAMIC, EMPTY, END, a_box, assert_near, drawing, ends_of, frame, number, open, page_of,
};
use crate::run;
use crate::support::native_common::Dir;

/// The rows 0, 1, 2, 3, 5 and 6 of a box 2 wide and 1 high, each (`IX`, x, y) in its frame: the row with the number 5 is the fifth, and no row has the number 4.
const GAPPED: [(u32, f64, f64); 6] = [(0, 0.0, 0.5), (1, 2.0, 0.5), (2, 1.0, 0.0), (3, 1.0, 1.0), (5, 0.0, 0.0), (6, 2.0, 1.0)];
/// Where the rows with the numbers 5 and 6 of box 2 are on the page.
const FIFTH_PLACE: (f64, f64) = (6.0, 1.5);
const SIXTH_PLACE: (f64, f64) = (8.0, 2.5);

fn connection_rows(points: &[(u32, f64, f64)]) -> String {
    points.iter().map(|(ix, x, y)| format!("<Connection IX='{ix}'><X>{x}</X><Y>{y}</Y></Connection>")).collect()
}

fn box_with(id: u32, at: (f64, f64), points: &[(u32, f64, f64)]) -> String {
    a_box(id, at).replace("</Shape>", &format!("{}</Shape>", connection_rows(points)))
}

/// Box 1 with a point in the middle of each side, box 2 with `points`.
fn boxes(points: &[(u32, f64, f64)]) -> String {
    box_with(1, (2.0, 5.0), &[(0, 0.0, 0.5), (1, 2.0, 0.5)]) + &box_with(2, (7.0, 2.0), points)
}

/// The row of the end of line 3 that names `to` of box 2.
fn end_row(to: &str) -> String {
    format!("<Connects><Connect FromSheet='3' FromCell='EndX' FromPart='12' ToSheet='2' {to}/></Connects>")
}

/// The connector 3 from [`BEGIN`] to [`END`] with the cells of its ends in `ends`, or with its ends as numbers.
fn connector(ends: &str) -> String {
    let ends = if ends.is_empty() { ends_of(BEGIN, END) } else { ends.to_owned() };
    format!("<Shape ID='3' Type='Shape'>{}{ends}{DYNAMIC}{EMPTY}</Shape>", frame(BEGIN, END))
}

fn file(points: &[(u32, f64, f64)], ends: &str, connects: &str) -> String {
    let connector = connector(ends);
    document(&format!("<Pages>{}</Pages>", page_of(1, "", &(boxes(points) + &connector), connects)))
}

fn opened(xml: &str) -> (Dir, Session, Value) {
    let dir = Dir::new();
    let (s, reply) = open(&dir, "a.vdx", xml);
    (dir, s, reply)
}

/// The numbers of the connection points that shape `id` of page 1 really has.
fn numbers(s: &Session, id: u32) -> Vec<u32> {
    let d = drawing(s);
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    let keys = Resolver::new(d).effective_row_keys(&sheet, &SectionKey::new("Connection", None)).unwrap_or_default();
    let mut numbers: Vec<u32> = keys
        .iter()
        .map(|row| match row.key {
            RowKey::Ix(ix) => ix,
            RowKey::Name(ref name) => panic!("a row named {name}"),
        })
        .collect();
    // The rows a shape holds itself stand after those of its master: their numbers say their order.
    numbers.sort_unstable();
    numbers
}

fn end_glue(s: &Session) -> Option<EndGlue> {
    connector_info(drawing(s), 1, 3).end
}

fn end_place(s: &Session) -> (f64, f64) {
    (number(drawing(s), 3, "EndX"), number(drawing(s), 3, "EndY"))
}

/// The `ToCell` and `ToPart` of the list row of the end of line 3.
fn end_of_list(s: &Session) -> (String, u32) {
    let rows = drawing(s).page(1).unwrap().connects.iter().filter(|c| c.from_sheet == 3 && c.to_sheet == 2).collect::<Vec<_>>();
    let [row] = rows[..] else { panic!("one row for the end: {}", rows.len()) };
    (row.to_cell.as_deref().unwrap_or("-").to_owned(), row.to_part.unwrap_or(0))
}

fn formula(s: &Session, name: &str) -> Option<String> {
    let d = drawing(s);
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), 3).unwrap());
    let cell = Resolver::new(d).resolve(&sheet, &CellAddr::direct(name)).and_then(|found| found.formula.cell);
    cell.and_then(|cell| cell.formula.text()).map(str::to_owned)
}

fn assert_sixth(what: &str, s: &Session) {
    assert_eq!(numbers(s, 2), [0, 1, 2, 3, 4, 5], "{what}: the points are numbered without a gap");
    assert_eq!(end_glue(s), Some(EndGlue::Point { shape: 2, index: 5 }), "{what}: the end is glued to the point");
    assert_eq!(end_of_list(s), ("Connections.X6".to_owned(), 105), "{what}: the list names it");
    assert_near(end_place(s), SIXTH_PLACE, what);
}

#[test]
fn a_part_number_of_the_list_means_the_row_with_that_number() {
    let (_dir, s, reply) = opened(&file(&GAPPED, "", &end_row("ToPart='106'")));
    assert_sixth("a part number", &s);
    let without_gap: Vec<(u32, f64, f64)> = (0u32..).zip(GAPPED).map(|(ix, (_, x, y))| (ix, x, y)).collect();
    let (_other, _, same) = opened(&file(&without_gap, "", &end_row("ToPart='105'")));
    assert_eq!(reply["imported"], same["imported"], "the open counts nothing for the numbering");
}

#[test]
fn a_cell_of_the_list_means_the_place_among_the_rows() {
    let (_dir, s, _) = opened(&file(&GAPPED, "", &end_row("ToCell='Connections.X6'")));
    assert_sixth("a cell alone", &s);
}

#[test]
fn a_formula_of_the_file_is_left_and_the_part_number_beside_it_follows() {
    let glued = "<XForm1D><EndX F='PAR(PNT(Sheet.2!Connections.X5,Sheet.2!Connections.Y5))'>6</EndX>\
                 <EndY F='PAR(PNT(Sheet.2!Connections.X5,Sheet.2!Connections.Y5))'>1.5</EndY></XForm1D>";
    let (_dir, s, _) = opened(&file(&GAPPED, glued, &end_row("ToCell='Connections.X5' ToPart='105'")));
    assert_eq!(numbers(&s, 2), [0, 1, 2, 3, 4, 5]);
    assert_eq!(formula(&s, "EndX").as_deref(), Some("PAR(PNT(Sheet.2!Connections.X5,Sheet.2!Connections.Y5))"), "the fifth in order");
    assert_eq!(end_of_list(&s), ("Connections.X5".to_owned(), 104));
    assert_near(end_place(&s), FIFTH_PLACE, "the fifth");
}

#[test]
fn a_part_number_that_names_no_row_names_none_after_the_numbering() {
    let (_dir, s, _) = opened(&file(&GAPPED, "", &end_row("ToPart='104'")));
    assert_eq!(numbers(&s, 2), [0, 1, 2, 3, 4, 5]);
    assert_eq!(end_glue(&s), None, "no row had the number 4, and the row that has it now is not meant");
}

#[test]
fn the_points_a_shape_takes_from_its_master_are_numbered_on_the_shape() {
    let rows = connection_rows(&GAPPED);
    let master = format!(
        "<Masters><Master ID='4' NameU='Box' Name='Box'><Shapes><Shape ID='5' Type='Shape'><XForm><PinX>1</PinX><PinY>1</PinY><Width>2</Width>\
         <Height>1</Height><LocPinX>1</LocPinX><LocPinY>0.5</LocPinY></XForm>{rows}</Shape></Shapes></Master></Masters>"
    );
    let instance = "<Shape ID='2' Master='4' Type='Shape'><XForm><PinX>7</PinX><PinY>2</PinY><Width>2</Width><Height>1</Height><LocPinX>1</LocPinX>\
                    <LocPinY>0.5</LocPinY></XForm></Shape>";
    let shapes = box_with(1, (2.0, 5.0), &[(0, 0.0, 0.5), (1, 2.0, 0.5)]) + instance + &connector("");
    let xml = document(&format!("{master}<Pages>{}</Pages>", page_of(1, "", &shapes, &end_row("ToPart='106'"))));
    let (_dir, s, _) = opened(&xml);
    assert_sixth("a master's rows", &s);
}

#[test]
fn a_drawing_saved_after_the_open_is_numbered_without_a_gap_and_keeps_the_glue() {
    let (dir, mut s, _) = opened(&file(&GAPPED, "", &end_row("ToPart='106'")));
    let path = dir.path("saved.vsdx");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": path }));
    assert_sixth("saved and opened again", &again);
}
