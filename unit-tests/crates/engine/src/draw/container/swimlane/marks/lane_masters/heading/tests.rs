use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use diacraft_doc::{Document, Kept, Passthrough, Placed, RawNode, Shape, ShapeType};

use super::{MEMBER_ID, dress, is_on, is_titled, lacking, masters_of, of_ours, put_on, take_off, undress};
use crate::draw::container::swimlane::marks::lane_masters::kind::Kind;
use crate::stencil::Units;

/// A drawing whose page holds the part of the kind `kind` alone, as a master holds it.
fn drawing(kind: Kind) -> Document {
    let mut doc = Document::new_blank();
    let mut part = kind.shape(Units::Us).unwrap();
    undress(&mut part);
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.push(Arc::new(part));
    doc
}

fn part(doc: &Document) -> &Shape {
    doc.pages.get(0).unwrap().shapes.get(0).unwrap()
}

#[test]
fn the_masters_of_the_frame_the_lanes_and_the_phases_have_the_member_and_no_other() {
    for (kind, titled) in [
        (Kind::Frame, true),
        (Kind::Lane, true),
        (Kind::UprightLane, true),
        (Kind::Phase, true),
        (Kind::UprightPhase, true),
        (Kind::LaneList, false),
        (Kind::PhaseList, false),
        (Kind::PoolFrame, true),
        (Kind::PoolList, false),
        (Kind::PoolLane, true),
    ] {
        for units in [Units::Us, Units::Metric] {
            let mut shape = kind.shape(units).unwrap();
            assert_eq!((is_titled(&shape, None), is_on(&shape)), (titled, titled), "{kind:?}");
            assert_eq!(
                (shape.kind == ShapeType::Group, shape.children.get(0).map(|member| member.id)),
                (titled, titled.then_some(MEMBER_ID)),
                "{kind:?}"
            );
            undress(&mut shape);
            assert!(!is_on(&shape) && shape.kind == ShapeType::Shape, "{kind:?}");
        }
    }
}

#[test]
fn what_is_put_on_is_found_and_taken_off_again() {
    for kind in [Kind::Frame, Kind::Lane, Kind::UprightLane, Kind::Phase, Kind::UprightPhase, Kind::PoolFrame, Kind::PoolLane] {
        let doc = drawing(kind);
        assert!(of_ours(&doc).is_empty(), "{kind:?}");
        let titles = lacking(&doc, &BTreeSet::from([0]));
        assert_eq!(titles.keys().copied().collect::<Vec<_>>(), [(0, 0)], "{kind:?}");
        let mut with = doc.clone();
        put_on(&mut with, &titles, None);
        assert_eq!((part(&with).kind.clone(), part(&with).children.len()), (ShapeType::Group, 1), "{kind:?}");
        assert!(lacking(&with, &BTreeSet::from([0])).is_empty(), "{kind:?}: it lacks no more");
        let found = of_ours(&with);
        assert_eq!(found, BTreeMap::from([((0, 0), 0)]), "{kind:?}");
        // The same file's members are the ones a second save writes.
        let mut again = doc.clone();
        put_on(&mut again, &titles, Some(&with));
        assert_eq!(part(&again), part(&with), "{kind:?}");
        take_off(&mut with, &found);
        assert_eq!(part(&with), part(&doc), "{kind:?}");
    }
}

/// A number that a shape of the drawing took since is not the member's again.
#[test]
fn a_member_whose_number_was_taken_gets_the_next_one() {
    let doc = drawing(Kind::Lane);
    let titles = lacking(&doc, &BTreeSet::from([0]));
    let mut file = doc.clone();
    put_on(&mut file, &titles, None);
    let taken = part(&file).children.get(0).unwrap().id;
    let mut now = doc.clone();
    Arc::make_mut(now.pages.get_mut(0).unwrap()).shapes.push(Arc::new(Shape::new(taken)));
    put_on(&mut now, &titles, Some(&file));
    assert_eq!(part(&now).children.get(0).unwrap().id, taken + 1);
    // No number is left after the highest there is.
    let mut full = doc.clone();
    Arc::make_mut(full.pages.get_mut(0).unwrap()).shapes.push(Arc::new(Shape::new(u32::MAX)));
    put_on(&mut full, &titles, None);
    assert_eq!((part(&full).kind.clone(), part(&full).children.len()), (ShapeType::Shape, 0));
}

#[test]
fn a_master_with_another_member_beside_is_not_one_with_the_member_alone() {
    let mut shape = Kind::Frame.shape(Units::Us).unwrap();
    shape.children.push(Arc::new(Shape::new(MEMBER_ID + 1)));
    assert!(!is_on(&shape));
    let title = *lacking(&drawing(Kind::Frame), &BTreeSet::from([0])).values().next().unwrap();
    dress(&mut shape, &title);
    assert!(is_on(&shape), "a new one takes the place of all");
}

/// A file may give a master any number of members: one of more than DiaCraft makes is asked for no part, so that many members of a part are not each looked for among many of the master's.
#[test]
fn a_master_of_more_members_than_diacraft_makes_lends_a_part_nothing() {
    for (more, asked) in [(0, true), (9, false)] {
        let mut doc = drawing(Kind::Lane);
        let mut shape = Kind::Lane.shape(Units::Us).unwrap();
        (0..more).for_each(|n| shape.children.push(Arc::new(Shape::new(100 + n))));
        doc.masters.push(Arc::new(Kind::Lane.master(1_000, "Swimlane", shape)));
        assert_eq!(masters_of(&doc).contains_key(&1_000), asked, "{more} members more");
    }
}

/// Another program put a member of its own in the part, with a comment after it: the comment stays with that member while DiaCraft's is there and when it is gone.
#[test]
fn what_stands_among_the_members_stays_where_it_stood() {
    let mut doc = drawing(Kind::Lane);
    let shapes = &mut Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes;
    let theirs = Arc::make_mut(shapes.get_mut(0).unwrap());
    theirs.kind = ShapeType::Group;
    theirs.children.push(Arc::new(Shape::new(50)));
    let comment = Placed { after: 1, node: RawNode::Comment(Arc::from("theirs")) };
    theirs.ext.make_mut().vsdx.0.push((Arc::from("Shapes"), Kept { kept: Passthrough::from_nodes(vec![comment]), ..Kept::default() }));
    let after = |doc: &Document| part(doc).ext.get().unwrap().vsdx.0.first().unwrap().1.kept.iter().map(|node| node.after).collect::<Vec<_>>();
    let mut with = doc.clone();
    put_on(&mut with, &lacking(&doc, &BTreeSet::from([0])), None);
    assert_eq!((part(&with).children.len(), after(&with)), (2, vec![2]));
    let found = of_ours(&with);
    take_off(&mut with, &found);
    assert_eq!(part(&with), part(&doc));
}
