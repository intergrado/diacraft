//! The strip of a title that another program pulled at. The files themselves are held by the integration tests (`draw::container::document_marks::strips`).

use serde_json::json;

use super::*;
use crate::Session;

/// A drawing with a container of the gallery, whose title is on `side`.
fn drawing(side: &str) -> Document {
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "us"})).unwrap();
    s.execute("container.add", &json!({"page": 1, "style": "strip", "heading": "Title", "x": 4.0, "y": 5.0, "width": 3.0, "height": 2.0})).unwrap();
    s.execute("container.heading", &json!({"page": 1, "ids": [1], "side": side})).unwrap();
    s.document().unwrap().clone()
}

fn container(d: &Document) -> &Shape {
    d.page(1).unwrap().shapes.get(0).unwrap()
}

/// The formula and the value of the first end of the line under the title.
fn line(d: &Document, point: &str) -> (Option<String>, f64) {
    let section = container(d).sheet.sections.iter().rfind(|section| section.name.as_str() == "Geometry").unwrap();
    let cell = section.rows.first().unwrap().cells.get(point).unwrap();
    (cell.formula.text().map(str::to_owned), cell.value.as_ref().and_then(Value::number).unwrap())
}

/// `d` with a container that is `size` and whose line is at `at`, as another program worked it out.
fn pulled(d: &Document, size: (f64, f64), (point, at): (&str, f64)) -> Document {
    let mut out = d.clone();
    let shape = Arc::make_mut(Arc::make_mut(out.pages.get_mut(0).unwrap()).shapes.get_mut(0).unwrap());
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, long) in [("Width", size.0), ("Height", size.1)] {
        sheet.cells.put(name, crate::stencil::length(long));
    }
    let section = sheet.sections.iter_mut().rfind(|section| section.name.as_str() == "Geometry").unwrap();
    for row in Arc::make_mut(section).rows.iter_mut() {
        let row = Arc::make_mut(row);
        let cell = Cell { value: Value::from_number(at), ..row.cells.get(point).unwrap().clone() };
        row.cells.put(point, cell);
    }
    out
}

#[test]
fn a_strip_is_a_length_in_the_file_and_a_share_of_the_new_size_when_it_was_pulled() {
    // The side of the title, the point along the box, the share and the length, and where the line is in a box of 4 by 3 inches, with the share it then has.
    for (side, point, share, length, at, then) in [
        ("top", "Y", "Height*0.85", Some("Height-0.3"), 2.7, "Height*0.9"),
        ("bottom", "Y", "Height*0.15", None, 0.3, "Height*0.1"),
        ("left", "X", "Width*0.1", None, 0.3, "Width*0.075"),
        ("right", "X", "Width*0.9", Some("Width-0.3"), 3.7, "Width*0.925"),
    ] {
        let plain = drawing(side);
        assert_eq!(line(&plain, point).0.as_deref(), Some(share), "{side}");
        let with = put_in(&plain, None).unwrap();
        assert_eq!((line(&with, point).0.as_deref(), line(&with, point).1), (length, line(&plain, point).1), "{side}: the value stays");
        assert!(taken_out(&with).unwrap() == plain, "{side}: as it was");
        assert!(put_in(&with, None).is_none() && taken_out(&plain).is_none(), "{side}: once");
        assert!(put_in(&plain, Some(&plain)).is_none(), "{side}: a file with shares, and no edit");
        let wider = taken_out(&pulled(&with, (4.0, 3.0), (point, at))).unwrap();
        assert_eq!(line(&wider, point), (Some(then.to_owned()), at), "{side}: pulled");
    }
}

/// An outline that a person or another program drew in another way stays, and so does a container whose style has no strip.
#[test]
fn an_outline_of_another_make_stays() {
    let plain = drawing("top");
    let mut other = plain.clone();
    let shape = Arc::make_mut(Arc::make_mut(other.pages.get_mut(0).unwrap()).shapes.get_mut(0).unwrap());
    let section = Arc::make_mut(&mut shape.sheet).sections.iter_mut().rfind(|section| section.name.as_str() == "Geometry").unwrap();
    let row = Arc::make_mut(Arc::make_mut(section).rows.iter_mut().next().unwrap());
    row.cells.put("Y", Cell::with_formula("Height*0.8+0.1", Some(Value::from_text("1.7"))));
    assert!(put_in(&other, None).is_none() && taken_out(&other).is_none());
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "us"})).unwrap();
    s.execute("container.add", &json!({"page": 1, "style": "brackets", "x": 4.0, "y": 5.0})).unwrap();
    assert!(put_in(s.document().unwrap(), None).is_none(), "corner brackets");
}
