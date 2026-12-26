//! **A hop goes with the line it jumped**: two connectors of a VSDX drawing hop over a third, the drawing is saved as an `.odg` and opened again, and the third is
//! deleted. The engine takes the hops away, and the `.odg` the next save writes reads back with none: the route is written anew, path and rows, and the check after the save names
//! nothing. With the page's theme changed and saved before the delete, with the hops made larger and saved before (the save keeps the file's path, which draws the arcs, and
//! says so), and with nothing before.

use diacraft_engine::Session;
use diacraft_testkit::package::VsdxBuilder;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_from_vsdx::{page, rect, root_style};
use crate::io::formats::odgfile::odg_untouched_routes::{connector_named, has_hop};
use crate::run;
use crate::support::native_common::{Dir, pinned};
use crate::support::odg_build::{content_of, id_of};

/// How the line that is jumped goes, once the hop over it is saved.
#[derive(Clone, Copy, Debug)]
enum Goes {
    MovedOff,
    Split,
    Deleted,
}

/// A straight centre-to-centre connector `name` (`ID` `id`) glued to the whole of the boxes `from` and `to`, from `begin` to `end`, in a frame of its own, upright and as wide and as high
/// as its run, as a VSDX file holds one.
fn line(id: u32, name: &str, (from, to): (u32, u32), (bx, by): (f64, f64), (ex, ey): (f64, f64)) -> String {
    let (w, h) = (ex - bx, ey - by);
    let cell = |n: &str, v: f64, f: &str| format!(r#"<Cell N="{n}" V="{v}" F="{f}"/>"#);
    let frame = [
        cell("PinX", (bx + ex) / 2.0, "GUARD((BeginX+EndX)/2)"),
        cell("PinY", (by + ey) / 2.0, "GUARD((BeginY+EndY)/2)"),
        cell("Width", w, "GUARD(EndX-BeginX)"),
        cell("Height", h, "GUARD(EndY-BeginY)"),
        cell("LocPinX", w / 2.0, "GUARD(Width*0.5)"),
        cell("LocPinY", h / 2.0, "GUARD(Height*0.5)"),
        cell("BeginX", bx, "_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)"),
        cell("BeginY", by, "_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)"),
        cell("EndX", ex, "_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)"),
        cell("EndY", ey, "_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)"),
        cell("BegTrigger", 2.0, &format!("_XFTRIGGER(Sheet.{from}!EventXFMod)")),
        cell("EndTrigger", 2.0, &format!("_XFTRIGGER(Sheet.{to}!EventXFMod)")),
    ]
    .concat();
    format!(
        concat!(
            r#"<Shape ID="{id}" NameU="{name}" Name="{name}" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{frame}"#,
            r#"<Cell N="ObjType" V="2"/><Cell N="ShapeRouteStyle" V="16"/><Cell N="ConLineRouteExt" V="1"/>"#,
            r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>"#,
            r#"<Row T="LineTo" IX="2"><Cell N="X" V="{w}"/><Cell N="Y" V="{h}"/></Row></Section></Shape>"#
        ),
        id = id,
        name = name,
        frame = frame,
        w = w,
        h = h
    )
}

/// The glue of connector `id` to the whole of `from` and of `to`.
fn glue(id: u32, from: u32, to: u32) -> String {
    format!(
        r#"<Connect FromSheet="{id}" FromCell="BeginX" FromPart="9" ToSheet="{from}" ToCell="PinX" ToPart="3"/><Connect FromSheet="{id}" FromCell="EndX" FromPart="12" ToSheet="{to}" ToCell="PinX" ToPart="3"/>"#
    )
}

/// Two level lines `A` and `B` between boxes 1 and 2 and boxes 3 and 4, and an upright one `C` between boxes 5 and 6 that crosses both: a network map whose links cross.
fn crossing() -> Vec<u8> {
    let shapes = [
        rect(1, 1.5, 8.0),
        rect(2, 7.0, 8.0),
        rect(3, 1.5, 6.0),
        rect(4, 7.0, 6.0),
        rect(5, 4.25, 9.5),
        rect(6, 4.25, 4.5),
        line(7, "A", (1, 2), (2.5, 8.0), (6.0, 8.0)),
        line(8, "B", (3, 4), (2.5, 6.0), (6.0, 6.0)),
        line(9, "C", (5, 6), (4.25, 9.0), (4.25, 5.0)),
    ]
    .concat();
    let connects = [glue(7, 1, 2), glue(8, 3, 4), glue(9, 5, 6)].concat();
    VsdxBuilder::new().styles(&root_style("")).page(page("", &shapes).connects(&connects)).build()
}

/// The value of the attribute `name` in the start tag of `element`.
fn attr(element: &str, name: &str) -> Option<String> {
    let tag = &element[..element.find('>')?];
    let at = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(tag[at..].split('"').next()?.to_owned())
}

fn open(dir: &Dir, name: &str) -> Session {
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": dir.path(name) }));
    s
}

#[track_caller]
fn hops(s: &Session, what: &str, want: bool) {
    for name in ["A", "B"] {
        assert_eq!(has_hop(s.document().unwrap(), name), want, "{what}: {name} has a hop");
    }
}

/// The drawing saved as `b.odg` and opened again, the hops made, `before` done and saved (`theme`: the page's theme applied before the first save, its variant changed; `hops`: the
/// hops made larger, so that the save keeps the file's path, which draws the arcs, and says so), `C` deleted and saved: what that save said, and the file opened again.
fn deleted_after(before: &str) -> (Value, Session) {
    let theme = before == "theme";
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": dir.write("a.vsdx", &crossing()) }));
    if theme {
        run(&mut s, "theme.apply", json!({ "theme": "fernwood", "scope": "all" }));
    }
    run(&mut s, "connector.line_jumps", json!({ "code": 1 }));
    hops(&s, "the level lines jump the upright one", true);
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg") }));
    let mut t = open(&dir, "b.odg");
    hops(&t, "the file opened", true);
    if theme {
        run(&mut t, "theme.variant", json!({ "variant": 2 }));
        run(&mut t, "file.save", json!({}));
    }
    if before == "hops" {
        let route = |t: &Session| {
            let shape = t.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|x| x.name_u.as_deref() == Some("A")).unwrap().clone();
            shape.sheet.sections.iter().find(|x| x.name.as_str() == "Geometry").cloned()
        };
        let was = route(&t);
        run(&mut t, "connector.line_jumps", json!({ "code": 1, "factor_x": 1.5, "factor_y": 1.5 }));
        hops(&t, "the hops made larger", true);
        assert_ne!(route(&t), was, "the larger hops are other rows");
        run(&mut t, "file.save", json!({}));
    }
    let c = id_of(t.document().unwrap(), 0, "C");
    run(&mut t, "shape.delete", json!({ "ids": [c] }));
    hops(&t, "C deleted", false);
    let saved = run(&mut t, "file.save", json!({}));
    let content = content_of(&dir.read("b.odg"));
    for name in ["A", "B"] {
        let path = attr(&connector_named(&content, name), "svg:d").unwrap_or_default();
        assert!(!path.to_ascii_lowercase().contains('c'), "{before}: {name} is written as its line, with no arc: {path}");
    }
    (saved, open(&dir, "b.odg"))
}

#[test]
fn the_hops_over_a_deleted_line_are_gone_from_the_odg_the_save_writes() {
    for (before, what) in
        [("theme", "with the theme changed and saved before"), ("hops", "with the route kept for a hop before"), ("none", "with no change before")]
    {
        let (saved, again) = deleted_after(before);
        hops(&again, &format!("{what}: the file opened again"), false);
        assert_eq!(saved["checked"]["classes"], json!([]), "{what}: the check after the save: {saved}");
    }
}

/// The rows of the outline of the shape `id` of the first page: the kind of each, and its cells to a thousandth of an inch.
fn rows_of(s: &Session, id: u32) -> Vec<(String, Vec<(String, i64)>)> {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let shape = page.shapes.iter().find(|shape| shape.id == id).unwrap();
    let section = shape.sheet.sections.iter().find(|section| section.name.as_str() == "Geometry").unwrap();
    let cells = |row: &diacraft_doc::Row| {
        row.cells.iter().filter_map(|(name, cell)| Some((name.as_str().to_owned(), (cell.value.as_ref()?.number()? * 1e3).round() as i64))).collect()
    };
    section.rows.iter().map(|row| (row.row_type.as_deref().unwrap_or_default().to_owned(), cells(row))).collect()
}

/// A level line, saved as an `.odg` before anything crosses it. An upright connector between two boxes is drawn over it and saved, so that the level line has a hop that the file did
/// not have. Then the upright one goes, as `goes` says, and the drawing is saved again. With `reopened` the file is closed and opened between the two last saves. The session, and
/// the file opened again.
fn crossed_and_gone(goes: Goes, reopened: bool) -> (Session, Session) {
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "file.new", json!({ "units": "us" }));
    run(&mut s, "connector.add", json!({ "from": { "x": 1, "y": 4 }, "to": { "x": 7, "y": 4 } }));
    let mut boxes = |y: f64| run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 4, "y": y }))["id"].clone();
    let (low, high) = (boxes(1.0), boxes(8.0));
    run(&mut s, "file.save_as", json!({ "path": dir.path("hop.odg") }));
    let upright = run(&mut s, "connector.add", json!({ "from": { "id": low }, "to": { "id": high } }))["id"].clone();
    assert!(rows_of(&s, 1).iter().any(|(kind, _)| kind == "ArcTo"), "the level line jumps the upright one");
    run(&mut s, "file.save", json!({}));
    if reopened {
        s = open(&dir, "hop.odg");
    }
    match goes {
        Goes::MovedOff => run(&mut s, "shape.move", json!({ "ids": [low, high, upright], "dx": 5, "dy": 0 })),
        Goes::Split => run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 4, "y": 4.3 })),
        Goes::Deleted => run(&mut s, "shape.delete", json!({ "ids": [upright] })),
    };
    run(&mut s, "file.save", json!({}));
    let again = open(&dir, "hop.odg");
    (s, again)
}

#[test]
fn a_hop_a_save_of_the_session_wrote_goes_from_the_odg_with_the_line_it_jumped() {
    for goes in [Goes::MovedOff, Goes::Split, Goes::Deleted] {
        for reopened in [false, true] {
            let (session, again) = crossed_and_gone(goes, reopened);
            let (now, back) = (rows_of(&session, 1), rows_of(&again, 1));
            let hop = now.iter().any(|(kind, _)| kind == "ArcTo");
            // The level line goes round the box that split the upright one, and jumps the part it crosses there.
            assert_eq!(hop, matches!(goes, Goes::Split), "{goes:?}, reopened {reopened}: the session");
            assert_eq!(back, now, "{goes:?}, reopened {reopened}: the file opened again draws the line as the session had it");
        }
    }
}
