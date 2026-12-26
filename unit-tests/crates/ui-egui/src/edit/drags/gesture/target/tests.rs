use super::*;

#[test]
fn a_target_is_sent_as_the_engine_takes_it() {
    assert_eq!(Target::Shape(7).param(), json!({"id": 7}));
    assert_eq!(Target::Point { id: 7, index: 2, at: (0.0, 0.0) }.param(), json!({"id": 7, "point": 2}));
    assert_eq!(Target::Free((1.5, 2.25)).param(), json!({"x": 1.5, "y": 2.25}));
}

/// A container takes no glue to its whole, a Raised Bed none at all, and a drag from an arrow joins no pipe fitting besides.
#[test]
fn an_end_over_a_shape_that_takes_no_glue_there_is_free_where_the_pointer_is() {
    let mut session = diacraft_engine::Session::isolated();
    session.execute("file.new", &json!({"units": "us"})).unwrap();
    let [plain, container, bed, bend] =
        ["rectangle", "bpmn.expanded-sub-process", "garden-planning.raised-bed", "dwv-fittings.quarter-bend"].map(|master| {
            let made =
                session.execute("shape.drop", &json!({"master": master, "page": 1, "x": 5, "y": 5})).unwrap_or_else(|e| panic!("{master}: {e}"));
            u32::try_from(made["id"].as_u64().unwrap()).unwrap()
        });
    let doc = session.document();
    let at = (3.0, 4.0);
    let point = |id: u32| Target::Point { id, index: 0, at: (1.0, 1.0) };
    for (target, tool, arrow) in [
        (Target::Shape(plain), Target::Shape(plain), Target::Shape(plain)),
        (point(plain), point(plain), point(plain)),
        (Target::Shape(container), Target::Free(at), Target::Free(at)),
        (point(container), point(container), point(container)),
        (Target::Shape(bed), Target::Free(at), Target::Free(at)),
        (point(bed), Target::Free(at), Target::Free(at)),
        (point(bend), point(bend), Target::Free(at)),
        (Target::Free((9.0, 9.0)), Target::Free((9.0, 9.0)), Target::Free((9.0, 9.0))),
    ] {
        assert_eq!((target.taken(doc, 1, at), target.joined(doc, 1, u32::MAX, at)), (tool, arrow), "{target:?}");
    }
    assert_eq!(Target::Shape(container).taken(None, 1, at), Target::Shape(container), "with no drawing there is nothing to ask");
}

/// An end over a row of a class is on the whole of the class. A drag from an arrow of a row, which begins at the class, takes neither the class nor a row of it.
#[test]
fn an_end_over_a_row_of_a_class_is_on_the_class() {
    let mut session = diacraft_engine::Session::isolated();
    session.execute("file.new", &json!({"units": "us"})).unwrap();
    let mut dropped = |x: u32| {
        let made = session.execute("shape.drop", &json!({"master": "uml-class.class", "page": 1, "x": x, "y": 5})).unwrap();
        let class = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        let listed = session.execute("list.info", &json!({"id": class})).unwrap();
        let rows: Vec<u32> = listed["items"].as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect();
        (class, rows)
    };
    let ((class, rows), (other, _)) = (dropped(3), dropped(8));
    let (doc, at) = (session.document(), (3.0, 4.0));
    assert_eq!(rows.len(), 3);
    for row in &rows {
        assert_eq!(Target::Shape(*row).taken(doc, 1, at), Target::Shape(class));
        assert_eq!(Target::Shape(*row).joined(doc, 1, other, at), Target::Shape(class));
        for from in rows.iter().copied().chain([class]) {
            assert_eq!(Target::Shape(*row).joined(doc, 1, from, at), Target::Free(at), "from {from} to {row}");
        }
        assert_eq!(Target::Point { id: class, index: 0, at: (1.0, 1.0) }.joined(doc, 1, *row, at), Target::Free(at));
    }
}
