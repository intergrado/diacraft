use diacraft_engine::Session;
use serde_json::json;

use super::*;

/// A drawing with eight rectangles in a row, 1 inch wide and 1.2 inches apart, and after them a group of two rectangles above the row. → the rectangles, then the group.
fn drawing() -> (Session, u32, Vec<u32>) {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let mut put = |x: f64, y: f64| {
        let made = session.execute("shape.draw", &json!({"tool": "rectangle", "points": [[x, y], [x + 1.0, y + 0.5]], "page": page})).unwrap();
        u32::try_from(made["id"].as_u64().unwrap()).unwrap()
    };
    let mut ids: Vec<u32> = (0..8).map(|at| put(0.5 + 1.2 * f64::from(at), 1.0)).collect();
    let pair = [put(2.0, 5.0), put(3.5, 5.0)];
    let made = session.execute("shape.group", &json!({"ids": pair, "page": page})).unwrap();
    ids.push(u32::try_from(made["id"].as_u64().unwrap()).unwrap());
    (session, page, ids)
}

fn begun(session: &Session, page: u32, before: Option<&Scene>) -> Scene {
    Scene::begin(before, session.document().unwrap(), page, session.revision()).unwrap()
}

/// A scene that has begun has read nothing, and says of every shape and member, by its `ID` and by a point on it, what a scene read at once says.
#[test]
fn a_scene_that_has_read_nothing_answers_for_every_shape_as_one_read_at_once() {
    let (session, page, ids) = drawing();
    let all = Scene::build(session.document().unwrap(), page, session.revision()).unwrap();
    let scene = begun(&session, page, None);
    assert_eq!((scene.items.len(), scene.members.len(), scene.is_whole()), (0, 0, false));
    assert_eq!(scene.selectable_ids(), ids, "Select All reads none of them");
    assert!(ids.iter().all(|id| scene.holds(*id)) && scene.items.is_empty());
    let member = all.children_of(ids[8]).next_back().unwrap();
    assert_eq!(scene.hit(member.centre(), 0.02).map(|item| item.id), Some(ids[8]), "a click on the group");
    assert_eq!(scene.items.len(), 1, "reads the group alone");
    assert_eq!(scene.hit_child(ids[8], member.centre(), 0.02), Some(member), "and the member there");
    assert_eq!(scene.root_of(member.id), Some(ids[8]));
    assert_eq!(begun(&session, page, None).get(member.id), Some(member), "a member is found by its ID alone");
    for item in all.items.iter() {
        assert_eq!(scene.get(item.id), Some(item));
    }
    assert!(scene.items == all.items && scene.members == all.members);
    assert!(scene.get(9_999).is_none() && !scene.holds(9_999));
}

/// Reading ahead takes the shapes nearest the pointer first and stops when it is told to; it goes on where it stopped, then reads the members of the groups, and then has nothing left.
#[test]
fn reading_ahead_begins_at_the_pointer_and_goes_on_where_it_was_stopped() {
    let (session, page, ids) = drawing();
    let mut scene = begun(&session, page, None);
    let focus = (0.5 + 1.2 * 6.0 + 0.5, 1.25);
    assert!(!scene.read_ahead(focus, &mut |read| read < 3), "it was stopped");
    let read: Vec<u32> = scene.items.iter().map(|item| item.id).collect();
    assert_eq!(read, ids[5..8], "the three nearest the seventh, in the page's order");
    assert!(!scene.read_ahead(focus, &mut |_| false) && scene.items.len() == 3, "told to stop at once, it reads nothing");
    assert!(scene.read_ahead(focus, &mut |_| true) && scene.is_whole());
    assert_eq!((scene.items.len(), scene.members.len()), (9, 2));
    assert!(scene.read_ahead(focus, &mut |_| panic!("nothing is left to ask for")));
}

/// The scene after an edit has what the one before it read of the shapes the edit did not write, and reads the others when they are asked for.
#[test]
fn a_scene_begun_after_an_edit_keeps_what_was_read() {
    let (mut session, page, ids) = drawing();
    let mut scene = begun(&session, page, None);
    assert!(scene.read_ahead((0.0, 0.0), &mut |_| true));
    session.execute("shape.move", &json!({"ids": [ids[2]], "dx": 0.0, "dy": 1.0, "page": page})).unwrap();
    let next = begun(&session, page, Some(&scene));
    assert_eq!((next.items.len(), next.members.len(), next.reads.kept), (8, 2, 10), "all but the one that moved");
    assert_eq!(next.hit((0.5 + 1.2 * 2.0 + 0.5, 2.25), 0.02).map(|item| item.id), Some(ids[2]), "which is found where it went");
    let all = Scene::build(session.document().unwrap(), page, session.revision()).unwrap();
    assert!(next.items == all.items && next.members == all.members);
}
