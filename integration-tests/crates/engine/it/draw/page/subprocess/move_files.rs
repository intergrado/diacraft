//! What goes along with a step that Create from Selection moves, and the same drawing after a save and an open.

use super::move_out::{at, move_out, on_page, pin, there, thin};
use super::*;

#[test]
fn spp_r26_a_step_keeps_its_comment_its_data_graphic_its_callout_and_its_layer() {
    let mut d = thin();
    let [_, b, c, _] = d.shapes;
    run(&mut d.s, "comment.add", json!({"id": b, "text": "Check this"}));
    run(&mut d.s, "shapedata.define", json!({"id": b, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "40"}]}));
    run(&mut d.s, "data_graphic.apply", json!({"design": "estuary-gauge", "ids": [b], "field": "Progress"}));
    let callout = number(&run(&mut d.s, "callout.insert", json!({"ids": [b]}))["id"]);
    run(&mut d.s, "layer.add", json!({"name": "Steps"}));
    run(&mut d.s, "layer.assign", json!({"ids": [b], "layers": ["Steps"]}));
    let graphics = |s: &mut Session, page: u32| run(s, "data_graphic.list", json!({"page": page}))["graphics"].clone();
    let graphic = number(&graphics(&mut d.s, 1)[0]["graphic"]);
    let old = [b, callout, graphic].map(|id| pin(&d.s, 1, id));
    let got = move_out(&mut d.s, &[b, c]);
    let target = number(&got["target"]);
    let [new_b, new_callout, new_graphic] = [b, callout, graphic].map(|id| there(&got, "moved", id));
    at(pin(&d.s, target, new_b), (1.753_472_2, 9.371_527_8), "the callout and the data graphic do not count for the block");
    let shift = (pin(&d.s, target, new_b).0 - old[0].0, pin(&d.s, target, new_b).1 - old[0].1);
    for (id, was, what) in [(new_callout, old[1], "the callout"), (new_graphic, old[2], "the data graphic")] {
        at(pin(&d.s, target, id), (was.0 + shift.0, was.1 + shift.1), what);
    }
    assert_eq!(graphics(&mut d.s, target)[0]["shape"], json!(new_b));
    assert_eq!(graphics(&mut d.s, 1), json!([]));
    assert_eq!(run(&mut d.s, "callout.list", json!({"page": target, "id": new_callout}))["target"], json!(new_b));
    let comments = run(&mut d.s, "comment.list", json!({}))["comments"].clone();
    assert_eq!(
        (comments[0]["page"].clone(), comments[0]["shape"].clone(), comments[0]["text"].as_str()),
        (json!(target), json!(new_b), Some("Check this"))
    );
    let layers = run(&mut d.s, "layer.list", json!({"page": target}))["layers"].clone();
    assert!(layers.as_array().unwrap().iter().any(|layer| layer["name"] == "Steps"), "{layers}");
    assert!(!on_page(&d.s, 1).iter().any(|id| [b, callout, graphic].contains(id)));
    check_session(&d.s).unwrap();
}

/// The shapes that go along are those of a move of the same shapes to another page, in the same order: a callout, and what is tied to a connector as a label of a draw.io file is.
#[test]
fn spp_r26_what_moves_is_what_a_move_to_another_page_takes_of_the_same_shapes() {
    let mut d = thin();
    let ([_, b, c, _], [_, line, _]) = (d.shapes, d.connectors);
    run(&mut d.s, "callout.insert", json!({"ids": [b], "text": "Why?"}));
    let label = drop_shape(&mut d.s, "rectangle", 4.5, 3.0);
    run(&mut d.s, "shape.set_text", json!({"id": label, "text": "yes"}));
    for (cell, call) in [("PinX", "PNTX"), ("PinY", "PNTY")] {
        let formula = format!("{call}(PAR(POINTALONGPATH(Sheet.{line}!Geometry1.Path,0.5,0)))");
        run(&mut d.s, "sheet.set_cell", json!({"id": label, "cell": cell, "formula": formula}));
    }
    let words = |s: &Session, page: u32| -> Vec<String> { on_page(s, page).into_iter().map(|id| text(s, page, id)).collect() };
    let other = page_add(&mut d.s, json!({"name": "Other"}));
    run(&mut d.s, "shape.transfer_page", json!({"page": 1, "to": other, "ids": [b, c, line]}));
    let taken = words(&d.s, other);
    assert!(taken.contains(&"Why?".to_owned()), "{taken:?}");
    run(&mut d.s, "edit.undo", json!({}));
    let got = move_out(&mut d.s, &[b, c]);
    assert_eq!(words(&d.s, number(&got["target"])), taken, "{got}");
    check_session(&d.s).unwrap();
}

#[test]
fn spp_v9_is_the_same_after_a_save_and_an_open() {
    let mut d = thin();
    let [_, b, c, _] = d.shapes;
    let got = move_out(&mut d.s, &[b, c]);
    let (id, target) = (number(&got["id"]), number(&got["target"]));
    let (place, left_at) = (pin(&d.s, target, there(&got, "moved", b)), pin(&d.s, 1, id));
    let ends = |s: &Session, page: u32| -> Vec<(bool, bool)> {
        on_page(s, page)
            .into_iter()
            .map(|id| diacraft_engine::draw::connector_info(doc(s), page, id))
            .map(|info| (info.begin.is_some(), info.end.is_some()))
            .filter(|(begin, end)| *begin || *end)
            .collect()
    };
    let held = (ends(&d.s, 1), ends(&d.s, target));
    assert_eq!(held, (vec![(true, true); 2], vec![(true, true)]));
    reopened(&mut d.s, |again, name, [first, second]| {
        let led = answer(again, json!({"page": first}));
        let left = number(&led["shapes"][0]["id"]);
        assert_eq!((led["shapes"].as_array().unwrap().len(), led["shapes"][0]["target"].clone()), (1, json!(second)), "{name}: {led}");
        assert_eq!(text(again, first, left), "Page-2", "{name}");
        at(pin(again, first, left), left_at, name);
        let step = on_page(again, second).into_iter().find(|id| text(again, second, *id) == "B").unwrap();
        at(pin(again, second, step), place, name);
        assert_eq!((ends(again, first), ends(again, second)), held, "{name}: the glue");
    });
}

/// Saves the drawing in each of the three formats, opens it again, and gives `check` the session, the file's name and the `ID`s of its two pages.
pub(super) fn reopened(s: &mut Session, check: impl Fn(&mut Session, &str, [u32; 2])) {
    let dir = Dir::new();
    for name in ["moved.vsdx", "moved.odg", "moved.diacraft"] {
        run(s, "file.save_as", json!({"path": dir.path(name)}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": dir.path(name)}));
        assert_eq!(pages(&again), ["Page-1", "Page-2"], "{name}");
        let both: Vec<u32> = doc(&again).numbered_pages().map(|page| page.id).collect();
        check(&mut again, name, [both[0], both[1]]);
    }
}
