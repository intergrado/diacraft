//! The member that a file adds to a shape that draws its title itself, and what another program may have made of it. The files themselves are held by the integration tests
//! (`io::disk::written::entity_heads` and `container_heads`).

use serde_json::json;

use super::*;
use crate::Session;

/// A drawing with two entities of one master and one of another.
fn drawing() -> Document {
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "metric"})).unwrap();
    for (master, x) in [("crows-foot.entity", 3.0), ("crows-foot.entity", 8.0), ("uml-database.entity", 13.0)] {
        s.execute("shape.drop", &json!({"master": master, "page": 1, "x": x, "y": 8.0})).unwrap();
    }
    s.document().unwrap().clone()
}

/// The entities on the page, in order.
fn entities(d: &Document) -> Vec<ShapeRef> {
    OwnHeads::of(d).made.into_iter().map(|(at, _)| at).collect()
}

/// How many shapes stand inside the entities of the page and of the masters.
fn inside(d: &Document) -> [usize; 2] {
    let masters = OwnHeads::of(d).masters;
    let of = |shapes: Vec<&Arc<Shape>>| shapes.iter().map(|shape| shape.children.len()).sum();
    [
        of(entities(d).iter().filter_map(|at| d.shape(at)).collect()),
        of(d.masters.iter().filter(|master| masters.contains_key(&master.id)).filter_map(|master| master.shapes.get(0)).collect()),
    ]
}

/// `d` with a change of the member of the entity at `place` among the entities.
fn changed(d: &Document, place: usize, change: impl FnOnce(&mut Shape)) -> Document {
    let mut out = d.clone();
    let at = entities(d)[place].clone();
    let entity = shape_mut(&mut out, 1, &at.path).unwrap();
    change(Arc::make_mut(entity.children.get_mut(0).unwrap()));
    out
}

#[test]
fn a_drawing_gets_the_members_and_goes_without_them_again() {
    let plain = drawing();
    let with = put_in(&plain, None).expect("it has entities");
    assert_eq!((inside(&plain), inside(&with)), ([0, 0], [3, 2]));
    assert!(taken_out(&with).expect("they are ours") == plain, "as it was");
    assert!(put_in(&with, None).is_none(), "an entity with a member gets no second one");
    assert!(taken_out(&plain).is_none(), "none to take off");
}

/// The file's own members are used again, those of an entity whose size changed under their number; a drawing that is as its file has it gets none.
#[test]
fn the_members_of_the_file_stay() {
    let plain = drawing();
    let with = put_in(&plain, None).unwrap();
    assert!(put_in(&plain, Some(&with)).unwrap() == with, "the same again");
    assert!(put_in(&plain, Some(&plain)).is_none(), "a file without them, and no edit");
    let mut wide = plain.clone();
    let at = entities(&plain)[0].clone();
    let width = diacraft_doc::Cell::constant(Value::from_text("4")).with_unit("IN");
    wide.counted_mut(&diacraft_doc::SheetRef::Shape(at.clone())).unwrap().set_cell(&diacraft_doc::CellAddr::direct("Width"), width).unwrap();
    let again = put_in(&wide, Some(&with)).unwrap();
    let member = |d: &Document, place: usize| Arc::clone(d.shape(&entities(d)[place]).unwrap().children.get(0).unwrap());
    let long = |member: &Shape| member.sheet.cell("Width").and_then(|cell| cell.value.as_ref()).and_then(Value::number);
    assert_eq!((member(&again, 0).id, long(&member(&again, 0))), (member(&with, 0).id, Some(4.0)));
    assert!(Arc::ptr_eq(&member(&again, 1), &member(&with, 1)), "the others are the file's own");
}

/// The entities of the other master go without theirs all the same.
#[test]
fn a_member_that_another_program_changed_stays_with_all_of_its_master() {
    let with = put_in(&drawing(), None).unwrap();
    let words = changed(&with, 1, |member| {
        member.text = Some(Arc::new(diacraft_doc::Text { parts: vec![TextPart::Chars("mine".into())], ..Default::default() }))
    });
    let another = changed(&with, 1, |member| member.master_shape = None);
    for (what, d) in [("words", words), ("a member of another shape", another)] {
        let left = taken_out(&d).unwrap_or_else(|| panic!("{what}: the UML entity is ours"));
        assert_eq!(inside(&left), [2, 1], "{what}: the two of Crow's Foot stay groups");
        assert!(put_in(&left, None).is_none_or(|again| inside(&again) == [3, 2]), "{what}: and get no second member");
    }
}

#[test]
fn the_entities_of_a_master_inside_another_master_are_left_alone() {
    let mut d = drawing();
    let (first, second) = (entities(&d)[0].clone(), entities(&d)[2].clone());
    let inner = Arc::clone(d.shape(&first).unwrap());
    let holder = d.shape(&second).unwrap().master.unwrap();
    let place = d.masters.iter().position(|master| master.id == holder).unwrap();
    Arc::make_mut(d.masters.get_mut(place).unwrap()).push_shape(inner);
    assert!(put_in(&d, None).is_none(), "neither the entity inside nor the master of two shapes");
}

/// A component, which has two parts, and a container of the gallery, which has no master.
fn containers() -> Document {
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "metric"})).unwrap();
    s.execute("shape.drop", &json!({"master": "uml-component.component", "page": 1, "x": 3.0, "y": 8.0})).unwrap();
    s.execute("container.add", &json!({"page": 1, "style": "strip", "heading": "Title", "x": 8.0, "y": 8.0})).unwrap();
    s.document().unwrap().clone()
}

#[test]
fn the_member_of_a_container_stands_after_its_parts_and_goes_again() {
    let plain = containers();
    let with = put_in(&plain, None).unwrap();
    let kinds = |d: &Document| {
        let at = OwnHeads::of(d);
        let of = |at: &ShapeRef| d.shape(at).map(|shape| (shape.kind.clone(), shape.children.len())).unwrap();
        (of(&at.made[0].0), of(&at.loose[0].0))
    };
    assert_eq!(kinds(&plain), ((ShapeType::Group, 2), (ShapeType::Shape, 0)));
    assert_eq!(kinds(&with), ((ShapeType::Group, 3), (ShapeType::Group, 1)));
    assert!(is_ours(with.shape(&OwnHeads::of(&with).loose[0].0).unwrap().children.get(0).unwrap()));
    assert!(taken_out(&with).unwrap() == plain, "as it was");
    assert!(put_in(&plain, Some(&with)).unwrap() == with, "the members of the file again");
    assert!(put_in(&with, None).is_none(), "no second one");
}

/// A connector that another program glued to the member, or a figure that it gave it, makes the member a part of the drawing. The other shape goes without its own all the same.
#[test]
fn a_member_of_a_container_that_is_in_use_stays() {
    let with = put_in(&containers(), None).unwrap();
    let heads = OwnHeads::of(&with);
    let (component, loose) = (heads.made[0].0.clone(), heads.loose[0].0.clone());
    let last = |at: &ShapeRef| with.shape(at).unwrap().children.iter().next_back().unwrap().id;
    let count = |d: &Document, at: &ShapeRef| d.shape(at).unwrap().children.len();
    for (at, left) in [(&component, (3, 0)), (&loose, (2, 1))] {
        let mut glued = with.clone();
        let page = Arc::make_mut(glued.pages.get_mut(0).unwrap());
        page.connects.push(diacraft_doc::Connect { from_sheet: 99, to_sheet: last(at), ..Default::default() });
        let left_over = taken_out(&glued).unwrap();
        assert_eq!((count(&left_over, &component), count(&left_over, &loose)), left);
    }
}
