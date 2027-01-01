//! What ties a shape to its page, the words that say so, and what of a copy goes to another page.

use diacraft_doc::{Document, Media, RawAttrs};

use super::*;
use crate::draw::copy::clipboard::Rect;

const TIES: [Tie; 4] = [Tie::Object, Tie::Control, Tie::Picture, Tie::Unknown];

/// A shape that shows what the attributes say through the relationship `rId1`.
fn showing(attrs: &[(&str, &str)]) -> Shape {
    let data = ForeignData { attrs: RawAttrs::from_pairs(attrs.iter().copied()), rel_id: Some(Arc::from("rId1")), ..ForeignData::default() };
    Shape { id: 7, foreign: Some(Arc::new(data)), ..Shape::default() }
}

/// A copy of one shape for each of `holds`, and what keeps it on its page.
fn copy_of(holds: Vec<Option<Tie>>) -> Contents {
    let entries: Vec<Entry> =
        (1..).zip(&holds).map(|(id, _)| Entry { shape: Arc::new(Shape { id, ..Shape::default() }), lifted_by: None, leaves: vec![] }).collect();
    Contents {
        shapes: entries.len(),
        entries,
        connects: vec![],
        masters: vec![],
        page: 1,
        bounds: Rect { x0: 0.0, y0: 0.0, x1: 1.0, y1: 1.0 },
        pictures: true,
        named: vec![],
        from: Arc::new(Document::empty()),
        foreign: None,
        taken: None,
        links: vec![],
        objects: Default::default(),
        holds,
        in_master_window: false,
    }
}

#[test]
fn what_ties_a_shape_is_told_by_what_it_shows() {
    assert_eq!(Tie::of(&Shape::default()), None);
    assert_eq!(Tie::of(&showing(&[("ForeignType", "Bitmap")])), Some(Tie::Picture));
    assert_eq!(Tie::of(&showing(&[("ForeignType", "Ink")])), Some(Tie::Object));
    // Bit 0x400 of `ObjectType` says a control, whatever other bits stand beside it.
    for (bits, tie) in [("2", Tie::Object), ("1024", Tie::Control), ("1026", Tie::Control), ("a word", Tie::Object)] {
        assert_eq!(Tie::of(&showing(&[("ForeignType", "Object"), ("ObjectType", bits)])), Some(tie), "{bits}");
    }
}

#[test]
fn the_words_name_the_thing_and_say_a_picture_of_a_picture_alone() {
    for tie in TIES {
        let named = match tie {
            Tie::Object => "object",
            Tie::Control => "control",
            Tie::Picture => "picture",
            Tie::Unknown => "does not know",
        };
        for words in [tie.page_bound().message, tie.would_be_lost().message, tie.left_out(1), tie.left_out(3)] {
            assert!(words.contains(named), "{tie:?}: {words}");
            assert_eq!(words.contains("picture"), tie == Tie::Picture, "{tie:?}: {words}");
        }
        assert!(tie.left_out(1).starts_with("1 shape was ") && tie.left_out(1).contains(LEFT_OUT_OF_A_PASTE));
        assert!(tie.left_out(3).starts_with("3 shapes were ") && tie.left_out(3).contains(LEFT_OUT_OF_A_PASTE));
    }
}

#[test]
fn a_copy_that_nothing_ties_goes_whole_and_one_that_is_tied_in_part_leaves_that_out() {
    for whole in [true, false] {
        for holds in [vec![], vec![None, None]] {
            let going = going(&copy_of(holds), whole).unwrap();
            assert!(going.entries.is_none() && going.left == 0 && going.notes.is_empty());
        }
    }
    let c = copy_of(vec![Some(Tie::Unknown), None, Some(Tie::Object), Some(Tie::Unknown), None]);
    let part = going(&c, false).unwrap();
    let ids: Vec<u32> = part.entries.unwrap().iter().map(|entry| entry.shape.id).collect();
    assert_eq!((ids, part.left), (vec![2, 5], 3));
    assert_eq!(part.notes, [Tie::Object.left_out(1), Tie::Unknown.left_out(2)]);
    // Nothing is left out of a move.
    assert_eq!(going(&c, true).err().unwrap().message, Tie::Object.would_be_lost().message);
}

#[test]
fn a_paste_of_which_nothing_can_go_is_refused_with_every_reason() {
    let refused = going(&copy_of(vec![Some(Tie::Control), Some(Tie::Picture)]), false).err().unwrap();
    for tie in [Tie::Control, Tie::Picture] {
        assert!(refused.message.contains(&tie.left_out(1)), "{}", refused.message);
    }
}

#[test]
fn an_object_whose_document_the_drawing_lacks_holds_its_shape_and_a_picture_that_is_held_does_not() {
    let picture = |mut shape: Shape| {
        let media = Media { part: Arc::from("/media/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(&b"png"[..]) };
        let data = Arc::make_mut(shape.foreign.as_mut().unwrap());
        data.picture = Some(Arc::new(media));
        shape
    };
    let (bitmap, object) = ([("ForeignType", "Bitmap")], [("ForeignType", "Object")]);
    let shapes = [Shape::default(), picture(showing(&bitmap)), showing(&bitmap), picture(showing(&object))];
    let entries: Vec<Entry> = shapes.into_iter().map(|shape| Entry { shape: Arc::new(shape), lifted_by: None, leaves: vec![] }).collect();
    let holds = that_hold(&HeldObjects::default(), &entries).unwrap();
    assert_eq!(holds, [None, None, Some(Tie::Picture), Some(Tie::Object)]);
}

/// The shapes a paste left out, for one, two, none and a thousand of each tie.
#[test]
fn the_shapes_left_out_of_a_paste_are_said_for_each_count() {
    let start = "left out of the paste: ";
    for (tie, one, many) in [
        (
            Tie::Object,
            "the drawing lacks the document of its object of another program",
            "the drawing lacks the documents of their objects of other programs",
        ),
        (Tie::Control, "the drawing lacks the control it shows", "the drawing lacks the controls they show"),
        (Tie::Picture, "the drawing lacks the picture it shows", "the drawing lacks the pictures they show"),
        (
            Tie::Unknown,
            "it holds data of another program that DiaCraft does not know, which stays on its page",
            "they hold data of another program that DiaCraft does not know, which stays on its page",
        ),
    ] {
        assert_eq!(tie.left_out(1), format!("1 shape was {start}{one}"));
        for n in [0_usize, 2, 1_000] {
            assert_eq!(tie.left_out(n), format!("{n} shapes were {start}{many}"));
        }
    }
}
