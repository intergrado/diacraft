//! **The glue that a page's list of `Connects` names and no formula makes**: which rows are glue, the cells the open gives an end, and that a save
//! keeps it. The files are written here.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{EndGlue, connector_info};
use serde_json::{Value, json};

use crate::io::formats::legacyxmlfile::legacy_xml_open::document;
use crate::io::formats::legacyxmlfile::legacy_xml_routes::{
    BEGIN, DYNAMIC, EMPTY, END, a_box, assert_bent, assert_near, drawing, ends_of, frame, line, number, open, page_of, path,
};
use crate::run;
use crate::support::native_common::Dir;

const FROMS: [From; 3] = [From::Both, From::Cell, From::Part];
const TOS: [To; 6] = [To::Point, To::PointCell, To::PointPart, To::Whole, To::WholeCell, To::WholePart];

/// The line of a file's own, from the begin of the frame to its end.
const OWN_PATH: &str = "<Geom IX='0'><MoveTo IX='1'><X>0</X><Y>0</Y></MoveTo><LineTo IX='2'><X>3</X><Y>-3</Y></LineTo></Geom>";

const BEGIN_PAR: &str = "PAR(PNT(Sheet.1!Connections.X2,Sheet.1!Connections.Y2))";
const END_PAR: &str = "PAR(PNT(Sheet.2!Connections.X1,Sheet.2!Connections.Y1))";

const POINTS: [Option<EndGlue>; 2] = [Some(EndGlue::Point { shape: 1, index: 1 }), Some(EndGlue::Point { shape: 2, index: 0 })];
const WHOLES: [Option<EndGlue>; 2] = [Some(EndGlue::Whole { shape: 1 }), Some(EndGlue::Whole { shape: 2 })];

/// The rows 0, 1, 2, 3, 5 and 6 of a box: the row with the number 5 is the fifth, and no row has the number 4.
const GAPPED_ROWS: [(u32, f64, f64); 6] = [(0, 0.0, 0.5), (1, 2.0, 0.5), (2, 1.0, 0.0), (3, 1.0, 1.0), (5, 0.0, 0.0), (6, 2.0, 1.0)];

/// How the side of the row that names the end of the line is written: by its cell, its part number, or both.
#[derive(Clone, Copy, Debug, PartialEq)]
enum From {
    Both,
    Cell,
    Part,
}

/// How the side that names the shape is written.
#[derive(Clone, Copy, Debug, PartialEq)]
enum To {
    Point,
    PointCell,
    PointPart,
    Whole,
    WholeCell,
    WholePart,
}

/// A box with the connection points `points`, each (`IX`, x, y) in the box's frame.
fn box_with(id: u32, at: (f64, f64), points: &[(u32, f64, f64)]) -> String {
    let rows: String = points.iter().map(|(ix, x, y)| format!("<Connection IX='{ix}'><X>{x}</X><Y>{y}</Y></Connection>")).collect();
    a_box(id, at).replace("</Shape>", &format!("{rows}</Shape>"))
}

/// A box with a point in the middle of its left side (row 0) and of its right side (row 1).
fn pointed_box(id: u32, at: (f64, f64)) -> String {
    box_with(id, at, &[(0, 0.0, 0.5), (1, 2.0, 0.5)])
}

/// The boxes 1 and 2: the right point of box 1 is at [`BEGIN`], the left point of box 2 at [`END`].
fn boxes() -> String {
    pointed_box(1, (2.0, 5.0)) + &pointed_box(2, (7.0, 2.0))
}

/// The row of the `begin` or the end of line 3, that ties it to box `to`.
fn row(begin: bool, from: From, to_form: To, to: u32) -> String {
    let (cell, part, index) = if begin { ("BeginX", 9, 1) } else { ("EndX", 12, 0) };
    let from_side = match from {
        From::Both => format!("FromCell='{cell}' FromPart='{part}'"),
        From::Cell => format!("FromCell='{cell}'"),
        From::Part => format!("FromPart='{part}'"),
    };
    let point = format!("Connections.X{}", index + 1);
    let number = 100 + index;
    let to_side = match to_form {
        To::Point => format!("ToCell='{point}' ToPart='{number}'"),
        To::PointCell => format!("ToCell='{point}'"),
        To::PointPart => format!("ToPart='{number}'"),
        To::Whole => "ToCell='PinX' ToPart='3'".to_owned(),
        To::WholeCell => "ToCell='PinX'".to_owned(),
        To::WholePart => "ToPart='3'".to_owned(),
    };
    format!("<Connect FromSheet='3' {from_side} ToSheet='{to}' {to_side}/>")
}

/// The list of both ends, the begin to box 1 and the end to box 2.
fn list(from: From, to: To) -> String {
    format!("<Connects>{}{}</Connects>", row(true, from, to, 1), row(false, from, to, 2))
}

/// The page of `shapes` with `connects`.
fn page(shapes: &str, connects: &str) -> String {
    document(&format!("<Pages>{}</Pages>", page_of(1, "", shapes, connects)))
}

/// The boxes and line 3 between them: a connector with no path, or a plain line with one.
fn file(connector: bool, connects: &str) -> String {
    let more = if connector { format!("{DYNAMIC}{EMPTY}") } else { OWN_PATH.to_owned() };
    page(&(boxes() + &line(3, BEGIN, END, &more)), connects)
}

fn opened(xml: &str) -> (Dir, Session, Value) {
    let dir = Dir::new();
    let (s, reply) = open(&dir, "a.vdx", xml);
    (dir, s, reply)
}

/// What the ends of line 3 are glued to, the begin first.
fn glued(s: &Session) -> [Option<EndGlue>; 2] {
    let info = connector_info(drawing(s), 1, 3);
    [info.begin, info.end]
}

fn ends(s: &Session) -> [(f64, f64); 2] {
    let d = drawing(s);
    [(number(d, 3, "BeginX"), number(d, 3, "BeginY")), (number(d, 3, "EndX"), number(d, 3, "EndY"))]
}

/// The formulas of the begin and the end of line 3, and of its triggers.
fn formulas(s: &Session) -> [Option<String>; 6] {
    let d = drawing(s);
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), 3).unwrap());
    let resolver = Resolver::new(d);
    ["BeginX", "BeginY", "EndX", "EndY", "BegTrigger", "EndTrigger"].map(|name| {
        let cell = resolver.resolve(&sheet, &CellAddr::direct(name)).and_then(|found| found.formula.cell);
        cell.and_then(|cell| cell.formula.text()).map(str::to_owned)
    })
}

/// The rows of the list of page 1: (`FromSheet`, `FromCell`, `FromPart`, `ToSheet`, `ToCell`, `ToPart`), an absent one as `-`.
fn rows_of_drawing(s: &Session) -> Vec<String> {
    let text = |found: Option<&str>| found.unwrap_or("-").to_owned();
    let number = |found: Option<u32>| found.map_or_else(|| "-".to_owned(), |n| n.to_string());
    drawing(s)
        .page(1)
        .unwrap()
        .connects
        .iter()
        .map(|c| {
            format!(
                "{} {} {} {} {} {}",
                c.from_sheet,
                text(c.from_cell.as_deref()),
                number(c.from_part),
                c.to_sheet,
                text(c.to_cell.as_deref()),
                number(c.to_part)
            )
        })
        .collect()
}

fn classes(reply: &Value) -> Vec<(String, u64)> {
    let notes = reply["imported"]["notes"].as_array().unwrap();
    notes.iter().map(|note| (note["class"].as_str().unwrap().to_owned(), note["count"].as_u64().unwrap())).collect()
}

fn move_box(s: &mut Session, id: u32) {
    run(s, "shape.move", json!({"ids": [id], "dx": 0, "dy": -1}));
}

/// Each form of a row, on a connector and on a plain line: what it glues, the cells and the row of the glue, what the open tells, and that the line follows.
#[test]
fn every_form_of_a_row_glues_what_it_says_and_no_more() {
    for connector in [true, false] {
        for from in FROMS {
            for to in TOS {
                let what = format!("connector: {connector}, from: {from:?}, to: {to:?}");
                let point = matches!(to, To::Point | To::PointCell | To::PointPart);
                let whole = connector && matches!(to, To::Whole | To::WholeCell);
                let (_, mut s, reply) = opened(&file(connector, &list(from, to)));
                let (want, rows) = if point {
                    (POINTS, vec!["3 BeginX 9 1 Connections.X2 101", "3 EndX 12 2 Connections.X1 100"])
                } else if whole {
                    (WHOLES, vec!["3 BeginX 9 1 PinX 3", "3 EndX 12 2 PinX 3"])
                } else {
                    ([None, None], Vec::new())
                };
                assert_eq!(glued(&s), want, "{what}");
                assert_eq!(rows_of_drawing(&s), rows, "{what}: the list");
                let [begin_x, begin_y, end_x, end_y, begin_trigger, end_trigger] = formulas(&s);
                if point {
                    assert_eq!([begin_x, begin_y], [Some(BEGIN_PAR.to_owned()), Some(BEGIN_PAR.to_owned())], "{what}");
                    assert_eq!([end_x, end_y], [Some(END_PAR.to_owned()), Some(END_PAR.to_owned())], "{what}");
                } else if whole {
                    assert!(begin_x.is_some_and(|f| f == "_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)") && begin_y.is_some(), "{what}");
                    assert!(end_x.is_some_and(|f| f == "_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)") && end_y.is_some(), "{what}");
                    assert_eq!(begin_trigger.as_deref(), Some("_XFTRIGGER(Sheet.1!EventXFMod)"), "{what}");
                    assert_eq!(end_trigger.as_deref(), Some("_XFTRIGGER(Sheet.2!EventXFMod)"), "{what}");
                } else {
                    assert_eq!([begin_x, begin_y, end_x, end_y, begin_trigger, end_trigger], [None, None, None, None, None, None], "{what}");
                }
                assert_eq!(ends(&s), [BEGIN, END], "{what}: the ends at the open");
                assert_eq!(number(drawing(&s), 3, "ConFixedCode"), 0.0, "{what}: the open writes no reroute setting");
                let class = if want == [None, None] { "vdx_glue_loose" } else { "vdx_glue_unset" };
                assert_eq!(classes(&reply), [(class.to_owned(), 2)], "{what}: the words of the open");
                assert!(!s.is_dirty(), "{what}: an open is no edit");
                assert_eq!(reply["history"], json!({"undo": 0, "redo": 0}), "{what}");
                let before = ends(&s)[1];
                move_box(&mut s, 2);
                let after = ends(&s)[1];
                assert_eq!(after != before, want != [None, None], "{what}: the end follows its box, {before:?} {after:?}");
                assert_eq!(glued(&s), want, "{what}: after the move");
            }
        }
    }
}

/// Two boxes side by side and a level connector between them with no path and no formula, tied by the list alone: it opens glued and straight from box to box, so
/// an arrowhead at its end points along it.
#[test]
fn a_level_connector_with_no_path_opens_straight_between_the_boxes_it_is_tied_to() {
    let (begin, end) = ((3.0, 5.0), (6.0, 5.0));
    let boxed = pointed_box(1, (2.0, 5.0)) + &pointed_box(2, (7.0, 5.0));
    for (to, want) in [(To::PointPart, POINTS), (To::Whole, WHOLES)] {
        for no_path in [EMPTY, ""] {
            let what = format!("{to:?}, path: {no_path:?}");
            let more = format!("<Line><EndArrow>4</EndArrow></Line>{DYNAMIC}{no_path}");
            let (_, s, _) = opened(&page(&(boxed.clone() + &line(3, begin, end, &more)), &list(From::Part, to)));
            assert_eq!(glued(&s), want, "{what}");
            assert_eq!(number(drawing(&s), 3, "EndArrow"), 4.0, "{what}");
            let way = path(drawing(&s), 1, 3);
            assert_eq!(way.len(), 2, "{what}: one straight run, {way:?}");
            assert_near(way[0], begin, &format!("{what}: the begin"));
            assert_near(way[1], end, &format!("{what}: the end"));
        }
    }
}

/// The list that ties the begin of line 3 to box 1 by `to`.
fn begin_to(to: &str) -> String {
    format!("<Connects><Connect FromSheet='3' FromPart='9' ToSheet='1' {to}/></Connects>")
}

/// A part number names the row with that number and goes before the cell; a cell alone counts the rows in their order, or names the row by its number; the rows
/// are those of the shape and of its master together.
#[test]
fn a_number_names_its_row_and_a_cell_alone_counts_in_order() {
    let connector = line(3, BEGIN, END, &format!("{DYNAMIC}{EMPTY}"));
    let of_the_master = box_with(5, (2.0, 5.0), &GAPPED_ROWS[..4]);
    let master = format!("<Masters><Master ID='4' NameU='Six' Name='Six'><Shapes>{of_the_master}</Shapes></Master></Masters>");
    let more: String = GAPPED_ROWS[4..].iter().map(|(ix, x, y)| format!("<Connection IX='{ix}'><X>{x}</X><Y>{y}</Y></Connection>")).collect();
    let instance = format!("<Shape ID='1' Master='4' Type='Shape'>{}{more}</Shape>", frame((1.0, 4.5), (3.0, 5.5)));
    let own = box_with(1, (2.0, 5.0), &GAPPED_ROWS);
    let fifth = Some(("3 BeginX 9 1 Connections.X5 104", (1.0, 4.5), 4));
    let sixth = Some(("3 BeginX 9 1 Connections.X6 105", (3.0, 5.5), 5));
    let cases = [
        ("ToPart='105'", fifth),
        ("ToPart='106'", sixth),
        ("ToPart='104'", None),
        ("ToPart='107'", None),
        ("ToCell='Connections.X5'", fifth),
        ("ToCell='Connections.X6'", sixth),
        ("ToCell='Connections.X7'", None),
        ("ToCell='Connections.X6' ToPart='105'", fifth),
        ("ToCell='Connections.X5' ToPart='106'", sixth),
        ("ToCell='Connections.X2' ToPart='104'", None),
        ("ToCell='Connections.Row_5.X'", fifth),
        ("ToCell='Connections.Row_4.X'", None),
        ("ToCell='Connections.Row_1.X' ToPart='105'", fifth),
    ];
    for (what, boxed, masters) in [("rows of the shape", own, ""), ("rows of the master and the shape", instance, master.as_str())] {
        for (to, want) in cases {
            let pages = format!("<Pages>{}</Pages>", page_of(1, "", &(boxed.clone() + &connector), &begin_to(to)));
            let (_, s, reply) = opened(&document(&format!("{masters}{pages}")));
            let told = classes(&reply);
            match want {
                Some((row, at, index)) => {
                    assert_eq!(glued(&s), [Some(EndGlue::Point { shape: 1, index }), None], "{what}, {to}");
                    assert_eq!(rows_of_drawing(&s), [row], "{what}, {to}");
                    assert_near(ends(&s)[0], at, &format!("{what}, {to}"));
                    assert_eq!(told, [("vdx_glue_unset".to_owned(), 1)], "{what}, {to}: {reply}");
                }
                None => {
                    assert_eq!(glued(&s), [None, None], "{what}, {to}: no row");
                    assert!(rows_of_drawing(&s).is_empty(), "{what}, {to}");
                    assert_eq!(ends(&s)[0], BEGIN, "{what}, {to}");
                    assert_eq!(told, [("vdx_glue_loose".to_owned(), 1)], "{what}, {to}: {reply}");
                }
            }
        }
    }
}

/// A cell counts the rows in the order of their numbers, in whatever order the file writes them.
#[test]
fn a_cell_counts_the_rows_in_the_order_of_their_numbers() {
    let boxed = box_with(1, (2.0, 5.0), &[(2, 1.0, 0.0), (0, 0.0, 0.5), (1, 2.0, 0.5)]);
    let connector = line(3, BEGIN, END, &format!("{DYNAMIC}{EMPTY}"));
    let (_, s, _) = opened(&page(&(boxed + &connector), &begin_to("ToCell='Connections.X3'")));
    assert_eq!(glued(&s), [Some(EndGlue::Point { shape: 1, index: 2 }), None]);
    assert_near(ends(&s)[0], (2.0, 4.5), "the row with the number 2");
}

/// Rows that the file gives an `ID` or a name are counted as rows that have a number: by the number after `Row_`, else in their order.
#[test]
fn a_row_with_a_name_is_named_by_a_number_or_its_place() {
    let by_id = "<Connection ID='0'><X>0</X><Y>0</Y></Connection><Connection ID='1'><X>2</X><Y>1</Y></Connection>";
    let by_name = "<Connection NameU='Low'><X>0</X><Y>0</Y></Connection><Connection NameU='High'><X>2</X><Y>1</Y></Connection>";
    let connector = line(3, BEGIN, END, &format!("{DYNAMIC}{EMPTY}"));
    for (rows, to) in [
        (by_id, "ToPart='101'"),
        (by_id, "ToCell='Connections.Row_1.X'"),
        (by_id, "ToCell='Connections.X2'"),
        (by_name, "ToPart='101'"),
        (by_name, "ToCell='Connections.High.X'"),
        (by_name, "ToCell='Connections.X2'"),
    ] {
        let boxed = a_box(1, (2.0, 5.0)).replace("</Shape>", &format!("{rows}</Shape>"));
        let (_, mut s, _) = opened(&page(&(boxed + &connector), &begin_to(to)));
        assert_eq!(glued(&s), [Some(EndGlue::Point { shape: 1, index: 1 }), None], "{to}");
        assert_near(ends(&s)[0], (3.0, 5.5), to);
        move_box(&mut s, 1);
        assert_near(ends(&s)[0], (3.0, 4.5), &format!("{to}: the end follows"));
    }
}

/// The row of the file's list of page 1 as a saved VSDX file holds it.
fn saved_rows(bytes: &[u8]) -> Vec<String> {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).expect("a package");
    let name = package.parts().find(|part| part.ends_with("/pages/page1.xml")).expect("the first page").to_owned();
    let text = String::from_utf8(package.part(&name).expect("the part").to_vec()).expect("text");
    text.match_indices("<Connect ").map(|(at, _)| text[at..].split_inclusive("/>").next().unwrap_or_default().to_owned()).collect()
}

/// A save to a VSDX type and to our own formats keeps the glue: the rows have both halves, the ends their formulas, and the line follows its box.
#[test]
fn a_saved_drawing_keeps_the_glue_the_list_made() {
    for (to, want) in [(To::PointPart, POINTS), (To::WholeCell, WHOLES)] {
        for extension in ["vsdx", "diacraft", "odg"] {
            let what = format!("{to:?}, {extension}");
            let (dir, mut s, _) = opened(&file(true, &list(From::Part, to)));
            let (formulas_at_open, ends_at_open) = (formulas(&s), ends(&s));
            let saved = dir.path(&format!("a.{extension}"));
            run(&mut s, "file.save_as", json!({"path": saved}));
            if extension == "vsdx" {
                let both = if to == To::PointPart {
                    [("BeginX", 9, 1, "Connections.X2", 101), ("EndX", 12, 2, "Connections.X1", 100)]
                } else {
                    [("BeginX", 9, 1, "PinX", 3), ("EndX", 12, 2, "PinX", 3)]
                };
                let both: Vec<String> = both
                    .iter()
                    .map(|(from, part, shape, cell, number)| {
                        format!("<Connect FromSheet=\"3\" FromCell=\"{from}\" FromPart=\"{part}\" ToSheet=\"{shape}\" ToCell=\"{cell}\" ToPart=\"{number}\"/>")
                    })
                    .collect();
                assert_eq!(saved_rows(&dir.read("a.vsdx")), both, "{what}");
            }
            let mut again = Session::isolated();
            run(&mut again, "file.open", json!({"path": saved}));
            assert_eq!(glued(&again), want, "{what}");
            assert_eq!(formulas(&again)[..4], formulas_at_open[..4], "{what}: the formulas");
            assert_near(ends(&again)[0], ends_at_open[0], &what);
            assert_near(ends(&again)[1], ends_at_open[1], &what);
            let before = ends(&again)[1];
            move_box(&mut again, 2);
            assert!(ends(&again)[1].1 < before.1 - 0.5, "{what}: the end followed");
        }
    }
}

/// An end that the file puts off its point goes to it at the open, and the path of the file's own still runs from end to end with its legs square.
#[test]
fn a_path_follows_the_end_that_the_open_moves() {
    let off = (3.5, 5.25);
    let path_of_file = "<Geom IX='0'><MoveTo IX='1'><X>0</X><Y>0</Y></MoveTo><LineTo IX='2'><X>1</X><Y>0</Y></LineTo>\
         <LineTo IX='3'><X>1</X><Y>-3.25</Y></LineTo><LineTo IX='4'><X>2.5</X><Y>-3.25</Y></LineTo></Geom>";
    let shape = line(3, off, END, &format!("{DYNAMIC}{path_of_file}"));
    let connects = format!("<Connects>{}{}</Connects>", row(true, From::Part, To::PointPart, 1), row(false, From::Part, To::PointPart, 2));
    let (_, s, _) = opened(&page(&(boxes() + &shape), &connects));
    let [begin, end] = ends(&s);
    assert_near(begin, BEGIN, "the begin went to its point");
    assert_near(end, END, "the end was on its point");
    let way = path(drawing(&s), 1, 3);
    assert_bent(&way, BEGIN, END, "the path");
    assert_near(way[1], (4.5, BEGIN.1), "the corner next to the begin moved across the first leg");
}

/// A plain line keeps the rows of its path when its box moves: the end cells follow, nothing is routed, and a path of plain numbers stays as it is drawn.
#[test]
fn a_plain_line_keeps_its_path_when_its_box_moves() {
    let (_, mut s, _) = opened(&file(false, &list(From::Part, To::PointPart)));
    assert_eq!(path(drawing(&s), 1, 3), [BEGIN, END]);
    move_box(&mut s, 2);
    let [begin, end] = ends(&s);
    assert!(end.1 < END.1 - 0.5, "the end followed: {end:?}");
    let way = path(drawing(&s), 1, 3);
    assert_eq!(way.len(), 2, "no route: {way:?}");
    assert_near(way[0], begin, "the begin");
    assert_near(way[1], END, "the last point is a number and stays");
}

/// A row of an end that a formula glues is given its other halves, and a row of a guide too; neither is changed otherwise.
#[test]
fn a_row_with_a_formula_or_a_guide_is_given_its_halves() {
    let walk = "F='_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)'";
    let glued_begin = ends_of(BEGIN, END).replacen("<BeginX>", &format!("<BeginX {walk}>"), 1).replacen("<BeginY>", &format!("<BeginY {walk}>"), 1);
    let shape = format!(
        "<Shape ID='3' Type='Shape'>{}{glued_begin}<Misc><BegTrigger F='_XFTRIGGER(Sheet.1!EventXFMod)'>2</BegTrigger></Misc>{DYNAMIC}{OWN_PATH}</Shape>",
        frame(BEGIN, END)
    );
    let guide = format!("<Shape ID='9' Type='Guide'>{}</Shape>", frame((1.0, 1.0), (1.0, 1.0)));
    let connects = "<Connects><Connect FromSheet='3' FromPart='9' ToSheet='1' ToCell='PinX'/>\
        <Connect FromSheet='3' FromPart='12' ToSheet='9' ToPart='4'/></Connects>";
    let (_, s, reply) = opened(&page(&(boxes() + &guide + &shape), connects));
    assert_eq!(rows_of_drawing(&s), ["3 BeginX 9 1 PinX 3", "3 EndX 12 9 PinX 4"]);
    assert!(classes(&reply).contains(&("vdx_glue_loose".to_owned(), 1)), "the end at the guide stays where it is: {reply}");
}

/// Only the list of a page glues: an end that the list of a master names is told with those that stay.
#[test]
fn an_end_that_the_list_of_a_master_names_stays() {
    let shapes = boxes() + &line(3, BEGIN, END, &format!("{DYNAMIC}{EMPTY}"));
    let tied = list(From::Part, To::PointPart);
    let master = format!("<Masters><Master ID='4' NameU='Tied' Name='Tied'><Shapes>{shapes}</Shapes>{tied}</Master></Masters>");
    let pages = format!("<Pages>{}</Pages>", page_of(1, "", "", ""));
    let (_, _, reply) = opened(&document(&format!("{master}{pages}")));
    assert!(classes(&reply).contains(&("vdx_glue_loose".to_owned(), 2)), "{reply}");
}

/// A connector and its boxes inside a group are tied by the page's list alike.
#[test]
fn a_connector_in_a_group_is_tied_by_the_list() {
    let shapes = boxes() + &line(3, BEGIN, END, &format!("{DYNAMIC}{EMPTY}"));
    let group = format!(
        "<Shape ID='7' Type='Group'><XForm><PinX>5</PinX><PinY>3.5</PinY><Width>10</Width><Height>7</Height><LocPinX>5</LocPinX><LocPinY>3.5</LocPinY></XForm>\
         <Shapes>{shapes}</Shapes></Shape>"
    );
    let (_, mut s, _) = opened(&page(&group, &list(From::Part, To::PointPart)));
    assert_eq!(glued(&s), POINTS);
    assert_near(ends(&s)[0], BEGIN, "the begin");
    move_box(&mut s, 2);
    let end = ends(&s)[1];
    assert!(end.1 < END.1 - 0.5, "the end followed: {end:?}");
}
