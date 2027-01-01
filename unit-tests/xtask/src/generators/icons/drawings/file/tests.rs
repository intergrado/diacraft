//! What a file of a drawing may hold, and the words of a refusal.

use super::*;

const BOX: &str = r#"viewBox="0 0 10 10""#;
const LINE: &str = r#"<path class="line" d="M 0 0 L 5 5" fill="none" stroke="black"/>"#;

fn read_paths(root: &str, paths: &str) -> Result<Drawing, String> {
    read(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" {root}>{paths}</svg>"#).as_bytes())
}

fn refused(root: &str, paths: &str) -> String {
    read_paths(root, paths).err().unwrap_or_else(|| panic!("read: {root} {paths}"))
}

#[test]
fn the_class_of_a_path_says_what_paints_it() {
    let drawing = read_paths(
        BOX,
        r##"<path class="outline" d="M 0 0 H 9 V 9 Z" fill="white" stroke="black" stroke-width="2"/>
        <path class="outline" d="M 0 0 H 9 V 9 Z" fill="white" stroke="none"/>
        <path class="line" d="M 0 0 H 9" fill="none" stroke="black" stroke-width="3" stroke-dasharray="4 2"/>
        <path class="solid" d="M 0 0 H 9 V 9 Z" fill="black" stroke="none"/>
        <path class="colour" d="M 0 0 H 9 V 9 Z" fill="#102030" stroke="white" stroke-width="1.5"/>"##,
    )
    .unwrap();
    let inks: Vec<_> = drawing.parts.iter().map(|part| (part.fill, part.stroke)).collect();
    let stroke = |ink, width, dashed| Some(Stroke { ink, width, dashed });
    assert_eq!(
        inks,
        vec![
            (Some(Ink::Fill), stroke(Ink::Line, 1.0, false)),
            (Some(Ink::Fill), None),
            (None, stroke(Ink::Line, 1.5, true)),
            (Some(Ink::Line), None),
            (Some(Ink::Colour([16, 32, 48])), stroke(Ink::Colour([255, 255, 255]), 0.015, false)),
        ],
        "a line's width is a share of the first one, a colour's is in inches"
    );
    assert_eq!((drawing.goes, drawing.weight), (None, None));
}

#[test]
fn the_root_says_where_the_drawing_goes_and_whose_line_it_has() {
    let drawing = read_paths(&format!(r#"{BOX} data-goes="Figure" data-line="drawn""#), LINE).unwrap();
    assert_eq!((drawing.goes.as_deref(), drawing.weight), (Some("Figure"), Some(0.01)));
    let coloured = r##"<path class="colour" d="M 0 0 H 9 V 9 Z" fill="#102030" stroke="white" stroke-width="1.25"/>"##;
    assert_eq!(read_paths(&format!(r#"{BOX} data-line="drawn""#), coloured).unwrap().weight, Some(0.0125), "the first stroke of a coloured drawing");
    let bare = r#"<path class="solid" d="M 0 0 H 9 V 9 Z" fill="black" stroke="none"/>"#;
    assert!(refused(&format!(r#"{BOX} data-line="drawn""#), bare).contains("no path has a stroke"));
    assert!(refused(&format!(r#"{BOX} data-line="own""#), LINE).contains("`data-line` is `drawn`, a width of the drawing or left out"));
    let wide = r#"<path class="line" d="M 0 0 L 5 5" fill="none" stroke="black" stroke-width="6"/>"#;
    let told = read_paths(&format!(r#"{BOX} data-line="12""#), wide).unwrap();
    assert_eq!((told.weight, told.parts[0].stroke.unwrap().width), (None, 0.5), "a road of the file is the shape's own line, a ramp half of it");
    assert!(refused(&format!(r#"{BOX} data-goes="a&quot;b""#), LINE).contains("the name of a member"));
}

#[test]
fn a_square_has_a_side_of_the_box_and_the_point_that_stands_on_its_middle() {
    let read_square = |words: &str| read_paths(&format!(r#"{BOX} data-square="{words}""#), LINE);
    assert_eq!(read_square("Height 5 5").unwrap().square, Some(Square { side: "Height", at: (0.5, 0.5) }));
    assert_eq!(read_square("Width 5 7.5").unwrap().square, Some(Square { side: "Width", at: (0.5, 0.25) }), "the place is said from below");
    assert_eq!(read_paths(BOX, LINE).unwrap().square, None);
    for words in ["", "Width", "Width 5", "Width 5 5 5", "width 5 5", "Depth 5 5", "Width 5 x"] {
        assert!(read_square(words).err().unwrap().contains("`data-square` is `Width` or `Height` and the point"), "{words}");
    }
    assert!(refused(r#"viewBox="0 0 10 11" data-square="Width 5 5""#, LINE).contains("as wide as it is high"));
    assert!(refused(&format!(r#"{BOX} data-square="Width 5 5" data-goes="family""#), LINE).contains("not both"));
}

#[test]
fn a_file_that_says_what_no_master_can_draw_is_refused_in_words() {
    for (paths, words) in [
        ("", "from 1 to 64 paths"),
        (r#"<g/>"#, "unsupported element `g`"),
        (r#"<path class="line" d="M 0 0 L 5 5" fill="none" stroke="red"/>"#, "unknown colour `red`"),
        (r#"<path class="line" d="M 0 0 L 5 5" fill="none" stroke="white"/>"#, "in other colours than its class"),
        (r#"<path class="outline" d="M 0 0 L 5 5 L 5 0" fill="white" stroke="black"/>"#, "filled and not closed"),
        (r#"<path class="line" d="M 0 0 L 5 5" fill="none" stroke="black" transform="scale(2)"/>"#, "unsupported attribute `transform`"),
        (r#"<path class="line" d="M 0 0 L 5 5" fill="none" stroke="black" stroke-width="-1"/>"#, "`stroke-width` must be"),
        (r#"<path class="shape" d="M 0 0 L 5 5"/>"#, "unknown class `shape`"),
        (r#"<path d="M 0 0 L 5 5"/>"#, "has no `class`"),
        (r#"<path class="line" d="M 0 0 L 5" fill="none" stroke="black"/>"#, "path data"),
    ] {
        let said = refused(BOX, paths);
        assert!(said.contains(words), "{paths}: {said}");
    }
    assert!(refused("", LINE).contains("no `viewBox`"));
    assert!(refused(r#"viewBox="0 0 0 10""#, LINE).contains("above 0"));
    assert!(read(b"<svg").is_err());
}
