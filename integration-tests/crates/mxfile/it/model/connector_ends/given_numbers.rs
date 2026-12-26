//! The numbers that a file DiaCraft wrote gives its connectors, as the reader reports them for a save that writes them again (M-OUT-BACK), and the
//! rows of a shape's connection points, which are the same from a `points` list and from an end.

use diacraft_mxfile::{LineRead, Read};

use crate::model::edge_vectors::{edge, way};
use crate::model::mapping_vectors::shapes_model::{S, model, read_xml, top, vtx};

/// The program that a file of another program names.
const OTHER: &str = "app.diagrams.net"; // brand-ok: the host a diagram file names, as the files say it

const FIXED: &str = "edgeStyle=orthogonalEdgeStyle;exitX=0.3333;exitY=1;exitDx=0;exitDy=0;exitPerimeter=0;";

/// A file whose `host` is `host`, of one page with `cells`.
fn file(host: &str, cells: &str) -> String {
    model("pageWidth=\"850\" pageHeight=\"1100\"", cells).replacen("<mxfile>", &format!("<mxfile host=\"{host}\">"), 1)
}

/// The page of a file that DiaCraft wrote with the shape `p` (97 by 50 at (100, 100)) in the cell `parent`, and a connector with `keys` from it to (300, 325) through (132.33, 260).
fn page(parent: &str, keys: &str) -> Read {
    let points = "<mxPoint x=\"132.33\" y=\"150\" as=\"sourcePoint\"/><mxPoint x=\"300\" y=\"325\" as=\"targetPoint\"/>";
    let inside = format!("{points}{}", way(&[(132.33, 260.0)]));
    let connector = edge("e", keys, "p", "", &inside).replace("parent=\"1\"", &format!("parent=\"{parent}\""));
    let group = vtx("g", "1", "group;", 60.5, 80.25, 400.0, 400.0);
    read_xml(&file("DiaCraft", &format!("{group}{}{connector}", vtx("p", parent, "", 100.0, 100.0, 97.0, 50.0))))
}

/// The only line of the read.
#[track_caller]
fn only_line(read: &Read) -> LineRead {
    let [line] = read.report.lines.as_slice() else { panic!("one line: {:?}", read.report.lines) };
    line.clone()
}

/// How far the three places of the frame are from `zero` (inches), and from a px of the file to the right and down of it.
#[track_caller]
fn framed(line: &LineRead, zero: (f64, f64)) {
    let near = |got: (f64, f64), want: (f64, f64)| (got.0 - want.0).abs() < 1e-9 && (got.1 - want.1).abs() < 1e-9;
    let [at, across, down] = line.line.frame;
    assert!(near(at, zero) && near(across, (zero.0 + 1.0, zero.1)) && near(down, (zero.0, zero.1 - 1.0)), "{:?}", line.line.frame);
}

#[test]
fn a_connector_of_a_file_diacraft_wrote_is_reported_with_the_numbers_of_the_file() {
    let read = page("1", FIXED);
    let line = only_line(&read);
    assert_eq!((line.line.begin, line.line.end), ((132.33, 150.0), (300.0, 325.0)));
    assert_eq!(line.line.points, [(132.33, 260.0)]);
    assert_eq!((line.line.fixed, line.line.right_angles), ([Some((0.3333, 1.0)), None], true));
    framed(&line, (0.0, 11.0));
}

#[test]
fn a_connector_in_a_group_is_reported_with_its_places_in_the_group() {
    let read = page("g", FIXED);
    let line = only_line(&read);
    assert_eq!(line.line.points, [(132.33, 260.0)]);
    framed(&line, (0.0, 4.0));
}

#[test]
fn a_connector_whose_style_no_save_of_diacraft_writes_is_not_reported() {
    for keys in [
        "edgeStyle=elbowEdgeStyle;",
        "edgeStyle=orthogonalEdgeStyle;noEdgeStyle=1;",
        "edgeStyle=orthogonalEdgeStyle;orthogonalLoop=1;",
        "exitX=0.3333;exitY=1;exitDx=5;exitDy=0;exitPerimeter=0;",
        "exitX=0.3333;exitY=1;exitDx=0;exitDy=0;",
        "exitX=0.3333;",
    ] {
        assert!(page("1", keys).report.lines.is_empty(), "{keys}");
    }
    assert_eq!(page("1", "edgeStyle=none;").report.lines.len(), 1);
}

#[test]
fn a_file_of_another_program_reports_no_numbers() {
    let ends = "<mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"300\" y=\"100\" as=\"targetPoint\"/>";
    let connector = edge("e", "", "", "", ends);
    for host in [OTHER, "diacraft", ""] {
        assert!(read_xml(&file(host, &connector)).report.lines.is_empty(), "{host}");
    }
    assert_eq!(read_xml(&file("DiaCraft", &connector)).report.lines.len(), 1);
    // An end with no place in the file has no number to give back.
    assert!(read_xml(&file("DiaCraft", &edge("e", "", "", "", ""))).report.lines.is_empty());
}

#[test]
fn a_point_at_the_edge_of_a_shape_has_one_formula_whether_an_end_or_the_list_gives_it() {
    let shape = |points: &str| vtx("p", "1", points, 100.0, 100.0, 84.51, 50.0);
    let rows = |points: &str| {
        let keys = "exitX=1;exitY=1;exitDx=0;exitDy=0;exitPerimeter=0;";
        let read = read_xml(&file("DiaCraft", &format!("{}{}", shape(points), edge("e", keys, "p", "", &way(&[(300.0, 260.0)])))));
        let p = top(&read).into_iter().find(|shape| !S(shape).has("BeginX")).expect("the shape");
        let section = p.sheet.sections.iter().find(|section| section.name.as_str() == "Connection").expect("its points").clone();
        let last = section.rows.last().expect("a row");
        ["X", "Y"].map(|name| last.cells.get(name).map(|cell| (cell.formula.text().map(str::to_owned), cell.value.clone())))
    };
    let of_the_list = rows("points=[[0.5,0],[1,1]];");
    assert_eq!(rows("points=[[0.5,0]];"), of_the_list);
    assert_eq!(of_the_list[0].as_ref().and_then(|cell| cell.0.as_deref()), Some("Width"));
    assert_eq!(of_the_list[1].as_ref().map(|cell| cell.0.as_deref()), Some(None), "no share of the height");
}
