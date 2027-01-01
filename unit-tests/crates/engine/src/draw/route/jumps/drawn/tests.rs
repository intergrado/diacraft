use super::*;
use crate::draw::connectors::{End, attach_connector_above, write_route};
use crate::draw::rows::{Seg, rows};
use diacraft_doc::{Document, Owner, ShapeRef};

/// Whether a connector whose route is `segs`, in its own frame, holds legs and jumps alone.
fn fits(segs: &[Seg]) -> bool {
    let mut doc = Document::new_blank();
    attach_connector_above(&mut doc, 1, &End::Point { x: 1.0, y: 1.0 }, &End::Point { x: 5.0, y: 1.0 }, 0).unwrap();
    write_route(&mut doc, 1, &[0], rows(segs, false), &None).unwrap();
    let reader = Reader::new(&doc);
    let (sheet, section) = (SheetRef::Shape(ShapeRef { owner: Owner::Page(1), path: vec![0] }), SectionKey::new("Geometry", Some(0)));
    let held = reader.resolver().effective_rows(&sheet, &section).unwrap();
    is_legs_and_jumps(&reader, &sheet, &section, &held)
}

/// A route of a start, a leg to (1, 0), `segs`, and a leg to (4, 0).
fn along(segs: &[Seg]) -> bool {
    let mut all = vec![Seg::Move((0.0, 0.0)), Seg::Line((1.0, 0.0))];
    all.extend_from_slice(segs);
    all.push(Seg::Line((4.0, 0.0)));
    fits(&all)
}

#[test]
fn legs_and_every_look_of_a_jump_are_a_route_that_may_be_laid_again() {
    assert!(fits(&[Seg::Move((0.0, 0.0)), Seg::Line((2.0, 0.0)), Seg::Line((2.0, 3.0)), Seg::Line((4.0, 3.0))]));
    assert!(along(&[Seg::Arc { to: (1.1, 0.0), bow: -0.05 }]), "an arc");
    assert!(along(&[Seg::Arc { to: (1.1, 0.0), bow: 0.06 }]), "an arc of another height");
    assert!(along(&[Seg::Move((1.1, 0.0))]), "a gap");
    assert!(along(&[Seg::Poly { to: (1.1, 0.0), via: vec![(1.0, 0.05), (1.1, 0.05)] }]), "a square");
    assert!(along(&[Seg::Poly { to: (1.1, 0.0), via: vec![(1.05, 0.05)] }]), "two sides");
    assert!(along(&[Seg::Arc { to: (1.1, 0.0), bow: -0.05 }, Seg::Arc { to: (1.2, 0.0), bow: -0.05 }]), "one after another");
    assert!(fits(&[Seg::Move((0.0, 0.0)), Seg::Poly { to: (4.0, 0.0), via: vec![(2.0, 0.0)] }]), "a polyline that draws a straight leg");
}

#[test]
fn a_bend_and_a_path_of_its_own_are_no_jump() {
    assert!(!fits(&[Seg::Move((0.0, 0.0)), Seg::Line((3.0, 0.0)), Seg::Arc { to: (4.0, 1.0), bow: 0.2 }, Seg::Line((4.0, 4.0))]), "a rounded corner");
    assert!(!fits(&[Seg::Move((0.0, 0.0)), Seg::Arc { to: (4.0, 0.0), bow: 1.0 }]), "an arc from end to end");
    assert!(!fits(&[Seg::Move((0.0, 0.0)), Seg::Poly { to: (4.0, 0.0), via: vec![(1.0, 0.0), (1.0, 2.0), (3.0, 2.0), (3.0, 0.0)] }]), "a way round");
    assert!(!along(&[Seg::Move((2.0, 1.0))]), "a second stroke beside the first");
    assert!(!along(&[Seg::Poly { to: (2.0, 0.0), via: vec![(1.5, 3.0)] }]), "a polyline farther off than it is long");
    assert!(!along(&[Seg::Poly { to: (2.0, 0.0), via: vec![(1.5, 0.1); 1_000] }]), "a constructor longer than a jump's is not read");
}
