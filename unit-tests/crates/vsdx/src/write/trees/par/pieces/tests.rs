//! The largest piece of a part is at least the largest step of the walk that a splice makes.

use super::*;
use crate::ns::NS_2012;

/// The bytes of the largest step of a walk over `text` that opens what the splice opens (`splice/part_spans.rs`).
fn largest_step(text: &str) -> usize {
    let decoded = text_of("", text.as_bytes()).unwrap();
    let mut walk = PartWalk::new("", &decoded);
    let Some((Step::Enter(root), _)) = walk.next(|_, _| true).unwrap() else { panic!("no root") };
    let scope = Scope::empty().enter(&root);
    let (mut left, mut largest) = (vec!["Shapes", "Connects"], 0);
    while let Some((step, place)) = walk
        .next(|el, depth| {
            let at = left.iter().position(|local| scope.enter(el).is(el, local)).filter(|_| depth == 2);
            at.map(|at| left.remove(at)).is_some()
        })
        .unwrap()
    {
        if matches!(step, Step::Whole(_)) {
            largest = largest.max(place.len());
        }
    }
    largest
}

/// A page whose root holds `inside`, with the prefix `x` bound to another namespace and `v` to the format's own.
fn page(inside: &str) -> String {
    format!("<PageContents xmlns='{NS_2012}' xmlns:v='{NS_2012}' xmlns:x='urn:x'>{inside}</PageContents>")
}

#[test]
fn the_largest_piece_is_that_of_the_walk_wherever_it_stands() {
    let big = |name: &str| format!("<{name}>{}</{name}>", "<a b='c'/>".repeat(100));
    let small = "<Shape ID='1'/>";
    for (what, inside) in [
        ("a shape", format!("<Shapes>{small}{}{small}</Shapes>", big("Shape"))),
        ("a shape in a prefix of ours", format!("<v:Shapes>{small}{}{small}</v:Shapes>", big("v:Shape"))),
        ("an unknown element between two shapes", format!("<Shapes>{small}{}{small}</Shapes>", big("x:y"))),
        ("a connect", format!("<Shapes>{small}</Shapes><Connects>{}</Connects>", big("Connect"))),
        ("an unknown child of the root", format!("{}<Shapes>{small}</Shapes>", big("x:y"))),
        ("a second list", format!("<Shapes>{small}</Shapes>{}", big("Shapes"))),
        ("a list after an empty one", format!("<Shapes/>{}", big("Shapes"))),
        ("a list of another namespace", format!("{}<Shapes>{small}</Shapes>", big("x:Shapes"))),
        ("a text in a list", format!("<Shapes>{small}{}{small}</Shapes>", "text &amp; more ".repeat(100))),
        ("a comment", format!("<Shapes>{small}</Shapes><!--{}-->", "a comment ".repeat(100))),
    ] {
        let text = page(&inside);
        let step = largest_step(&text);
        assert!(step > 1_000, "{what}: the walk has {step} bytes in hand");
        assert_eq!(largest_piece(text.as_bytes()), Some(step), "{what}");
    }
}

#[test]
fn a_list_that_declares_a_namespace_hides_no_piece() {
    let big = format!("<Shapes>{}</Shapes>", "<Shape ID='1'/>".repeat(100));
    for declares in [
        // The walk opens the first list, whose prefix the root does not know, and takes the second whole.
        format!("<w:Shapes xmlns:w='{NS_2012}'/>{big}"),
        // The walk does not open the first, which is of another namespace, and opens the second.
        format!("<Shapes xmlns='urn:x'/>{big}"),
        format!("<Shapes xmlns='urn:x'>{big}</Shapes>"),
        format!("<Shapes xmlns='{NS_2012}'>{big}</Shapes>"),
    ] {
        let text = page(&declares);
        let piece = largest_piece(text.as_bytes()).expect("a part that is scanned");
        assert!(piece >= largest_step(&text) && piece >= big.len(), "{piece} bytes: {declares:.80}");
    }
}

#[test]
fn a_part_that_is_not_scanned_has_no_largest_piece() {
    let utf_16: Vec<u8> = [0xFF, 0xFE].into_iter().chain(page("").encode_utf16().flat_map(u16::to_le_bytes)).collect();
    assert_eq!(largest_piece(&utf_16), None);
    for text in ["", "<a>", "<a></b>", "no part"] {
        assert_eq!(largest_piece(text.as_bytes()), None, "{text}");
    }
}
