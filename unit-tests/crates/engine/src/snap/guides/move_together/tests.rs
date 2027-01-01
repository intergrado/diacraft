use diacraft_doc::{Document, Owner, SheetRef};
use serde_json::{Value, json};

use super::super::move_guides;
use crate::Session;
use crate::draw::Reader;

fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap()
}

fn whole(v: &Value) -> u32 {
    u32::try_from(v.as_u64().unwrap()).unwrap()
}

fn guide(s: &mut Session, at: f64) -> u32 {
    whole(&run(s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": at}))["id"])
}

/// The `PinX` of the guides `ids` of page 1, in drawing units (paper inches on a page drawn 1:1).
fn pins(doc: &Document, ids: &[u32]) -> Vec<f64> {
    let reader = Reader::new(doc);
    ids.iter().map(|id| reader.number(&SheetRef::Shape(doc.find_shape(Owner::Page(1), *id).unwrap()), "PinX")).collect()
}

fn near(got: &[f64], want: &[f64]) -> bool {
    got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (g - w).abs() < 1.0e-9)
}

/// Moves the guides `ids` of page 1 of a copy of the drawing one inch across → the drawing moved and the settlings it took.
fn move_one_inch(s: &Session, ids: &[u32]) -> (Document, usize) {
    let mut doc = s.document().unwrap().clone();
    crate::tally::draw::reset();
    let did = move_guides(&mut doc, 1, ids, 1.0, 0.0).map_err(|problem| problem.message);
    assert_eq!(did.map(|did| (did.moved, did.locked.len())), Ok((true, 0)));
    (doc, crate::tally::draw::settles())
}

/// Three guides tied by formulas a person wrote: the second is twice the first, and the third the difference of the second and the first. Writing the second its
/// place moves the third, which was right before, so it is looked at again after the settling.
#[test]
fn guides_tied_by_formulas_all_end_at_their_places() {
    for order in [[0, 1, 2], [2, 1, 0]] {
        let mut s = Session::new();
        run(&mut s, "file.new", json!({}));
        let made = [guide(&mut s, 2.0), guide(&mut s, 4.0), guide(&mut s, 2.0)];
        run(&mut s, "sheet.set_cell", json!({"id": made[1], "cell": "PinX", "formula": format!("Sheet.{}!PinX*2", made[0])}));
        run(&mut s, "sheet.set_cell", json!({"id": made[2], "cell": "PinX", "formula": format!("Sheet.{}!PinX-Sheet.{}!PinX", made[1], made[0])}));
        let at = |s: &Session| pins(s.document().unwrap(), &made);
        assert!(near(&at(&s), &[2.0, 4.0, 2.0]), "{:?}", at(&s));
        let ids: Vec<u32> = order.iter().map(|i| made[*i]).collect();
        let (moved, _) = move_one_inch(&s, &ids);
        assert!(near(&pins(&moved, &made), &[3.0, 5.0, 3.0]), "{order:?}: {:?}", pins(&moved, &made));
    }
}

/// A guide DiaCraft ties to two others (the inner one of `shape.distribute` with guides) follows them in the one settling of the move.
#[test]
fn guides_diacraft_ties_itself_take_one_settling() {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({}));
    let shapes: Vec<u32> = [2.0, 3.6, 6.0]
        .iter()
        .map(|x| whole(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 3.0}))["id"]))
        .collect();
    let made = run(&mut s, "shape.distribute", json!({"ids": shapes, "how": "center", "guides": true}));
    let guides: Vec<u32> = made["guides"].as_array().unwrap().iter().map(whole).collect();
    assert_eq!(guides.len(), 3, "{made}");
    let was = pins(s.document().unwrap(), &guides);
    let (moved, settles) = move_one_inch(&s, &guides);
    assert!(near(&pins(&moved, &guides), &was.iter().map(|x| x + 1.0).collect::<Vec<_>>()), "{:?} from {was:?}", pins(&moved, &guides));
    assert_eq!(settles, 1, "one settling");
}
