use serde_json::json;

use super::*;

/// A fixed stream of numbers, so that each run draws the same pictures.
struct Numbers(u64);

impl Numbers {
    fn under(&mut self, n: i32) -> i32 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        i32::try_from((self.0 >> 33) % u64::try_from(n).unwrap()).unwrap()
    }

    /// A color of four, clear among them, so that regions are large enough to fill.
    fn colour(&mut self) -> Colour {
        [None, Some([0, 0, 0, 255]), Some([255, 0, 0, 255]), Some([255, 0, 0, 128])][usize::try_from(self.under(4)).unwrap()]
    }

    fn picture(&mut self) -> Picture {
        let mut picture = Picture::clear();
        for y in 0..32 {
            for x in 0..32 {
                if self.under(4) == 0 {
                    picture.set(x, y, self.colour());
                }
            }
        }
        picture
    }
}

fn marked(picture: &Picture) -> Vec<(i32, i32)> {
    let mut all = Vec::new();
    for y in 0..32 {
        for x in 0..32 {
            if picture.get(x, y).is_some() {
                all.push((x, y));
            }
        }
    }
    all
}

/// The points joined by an edge to (`x`, `y`) that have its color, by a search of its own.
fn joined(picture: &Picture, x: i32, y: i32) -> std::collections::BTreeSet<(i32, i32)> {
    let colour = picture.get(x, y);
    let mut found = std::collections::BTreeSet::from([(x, y)]);
    loop {
        let more: Vec<(i32, i32)> = found
            .iter()
            .flat_map(|&(x, y)| [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)])
            .filter(|&(x, y)| Picture::holds(x, y) && picture.get(x, y) == colour && !found.contains(&(x, y)))
            .collect();
        if more.is_empty() {
            return found;
        }
        found.extend(more);
    }
}

#[test]
fn a_fill_changes_the_joined_region_of_its_color_and_nothing_else() {
    let mut numbers = Numbers(7);
    for _ in 0..200 {
        let before = numbers.picture();
        let (x, y, colour) = (numbers.under(32), numbers.under(32), numbers.colour());
        let mut after = before.clone();
        after.fill(x, y, colour);
        if before.get(x, y) == colour {
            assert_eq!(after, before);
            continue;
        }
        let region = joined(&before, x, y);
        for row in 0..32 {
            for column in 0..32 {
                let wanted = if region.contains(&(column, row)) { colour } else { before.get(column, row) };
                assert_eq!(after.get(column, row), wanted, "({column}, {row})");
            }
        }
    }
}

#[test]
fn a_fill_of_the_whole_picture_ends() {
    let mut picture = Picture::clear();
    picture.fill(0, 0, Some([1, 2, 3, 255]));
    assert_eq!(marked(&picture).len(), 32 * 32);
    picture.fill(31, 31, None);
    assert_eq!(marked(&picture).len(), 0);
    let same = picture.clone();
    picture.fill(5, 5, None);
    picture.fill(-1, 5, Some([0; 4]));
    picture.fill(32, 5, Some([0; 4]));
    assert_eq!(picture, same, "the color it has, and outside the picture");
}

/// The line holds both its ends, as many points as its longer way, each a step of one from the next: no hole.
#[test]
fn a_line_has_no_holes_and_one_point_a_step() {
    let mut numbers = Numbers(11);
    for _ in 0..500 {
        let from = (numbers.under(32), numbers.under(32));
        let to = (numbers.under(32), numbers.under(32));
        let mut picture = Picture::clear();
        picture.line(from, to, Some([0, 0, 0, 255]));
        let points = marked(&picture);
        let longer = (to.0 - from.0).abs().max((to.1 - from.1).abs());
        assert_eq!(i32::try_from(points.len()).unwrap(), longer + 1, "{from:?} to {to:?}");
        assert!(points.contains(&from) && points.contains(&to));
        for &(x, y) in &points {
            assert!(
                points.len() == 1 || points.iter().any(|&(a, b)| (a, b) != (x, y) && (a - x).abs() <= 1 && (b - y).abs() <= 1),
                "{from:?} to {to:?}: ({x}, {y}) stands alone"
            );
        }
    }
}

#[test]
fn a_line_that_leaves_the_picture_draws_what_is_in_it() {
    let mut picture = Picture::clear();
    picture.line((0, 0), (1_000_000_000, 0), Some([0, 0, 0, 255]));
    assert_eq!(marked(&picture), (0..32).map(|x| (x, 0)).collect::<Vec<_>>());
    picture.line((i32::MIN, i32::MIN), (i32::MAX, i32::MAX), None);
}

#[test]
fn a_step_is_one_undo_and_a_hundred_are_held() {
    let mut picture = Picture::clear();
    picture.begin();
    picture.end();
    assert!(!picture.can_undo(), "a step that changed nothing is none");
    for n in 0..120 {
        picture.begin();
        picture.set(n % 32, n / 32, Some([0, 0, 0, 255]));
        picture.end();
    }
    let mut taken = 0;
    while picture.can_undo() {
        picture.undo();
        taken += 1;
    }
    assert_eq!(taken, 100);
    assert_eq!(marked(&picture).len(), 20);
    picture.redo();
    assert_eq!(marked(&picture).len(), 21);
    picture.begin();
    picture.set(0, 31, None);
    picture.set(1, 31, Some([0, 0, 0, 255]));
    picture.end();
    assert!(!picture.can_redo(), "a new step ends the redo");
}

#[test]
fn the_rows_of_the_commands_read_back() {
    let mut numbers = Numbers(3);
    let picture = numbers.picture();
    let rows = picture.rows();
    let again = Picture::from_rows(&rows).unwrap();
    assert_eq!(again.points(), picture.points());
    for wrong in [json!(null), json!([]), json!(vec![vec![json!("red"); 32]; 32]), json!(vec![vec![Value::Null; 31]; 32])] {
        assert_eq!(Picture::from_rows(&wrong), None, "{wrong}");
    }
}

/// Every value of each channel at every alpha comes back from the text it is written as.
#[test]
fn every_color_reads_back_as_it_is_written() {
    for (channel, value, alpha) in
        (0..3).flat_map(|channel| (0..=u8::MAX).flat_map(move |value| (0..=u8::MAX).map(move |alpha| (channel, value, alpha))))
    {
        let mut colour = [0x12, 0xAB, 0x9C, alpha];
        colour[channel] = value;
        assert_eq!(read(&written(colour)), Some(colour));
    }
}

/// Texts of up to nine bytes and a few longer ones: each count of digits, with each digit in turn made one of the characters beside the digits, a sign, a blank or a letter of two bytes, and a few with
/// another beginning.
fn texts() -> Vec<String> {
    const DIGITS: &str = "1a2B3c0D9";
    let mut all: Vec<String> =
        ["", "#", "##", "123456", "12345678", " #123456", "#123456 ", "##12345", "#+1+2+3", "#-1-2-3"].map(str::to_owned).to_vec();
    for count in 0..=DIGITS.len() {
        let text = format!("#{}", &DIGITS[..count]);
        for at in 1..=count {
            for other in ["0", "9", "a", "f", "A", "F", "/", ":", "@", "G", "`", "g", "+", "-", " ", "#", "x", "\u{e9}"] {
                all.push(format!("{}{other}{}", &text[..at], &text[at + 1..]));
            }
        }
        all.push(text);
    }
    all.push("#12AB3400".to_owned());
    all
}

/// The editor and the command `master.icon` read the same texts as colors, and as the same colors, but that the command keeps nothing of a clear one. Catches an icon that the editor shows and OK
/// refuses, and one that comes back in another color.
#[test]
fn the_editor_and_the_command_read_the_same_texts_as_the_same_colors() {
    let mut session = diacraft_engine::Session::isolated();
    session.execute("file.new", &json!({})).unwrap();
    let id = session.execute("shape.draw", &json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]})).unwrap()["id"].clone();
    session.execute("master.from_shapes", &json!({"stencil": "document", "page": 1, "shapes": [id], "name": "Box"})).unwrap();
    let mut command = |texts: &[String]| {
        let mut rows = vec![vec![Value::Null; SIDE]; SIDE];
        for (at, text) in texts.iter().enumerate() {
            rows[at / SIDE][at % SIDE] = json!(text);
        }
        session.execute("master.icon", &json!({"master": "Box", "pixels": rows})).map_err(|e| e.to_string())?;
        let answer = session.execute("master.icon_pixels", &json!({"master": "Box"})).unwrap();
        Ok::<Picture, String>(Picture::from_rows(&answer["pixels"]).unwrap())
    };
    let (colours, others): (Vec<String>, Vec<String>) = texts().into_iter().partition(|text| read(text).is_some());
    assert!(colours.len() > 80 && others.len() > 700, "{} and {}", colours.len(), others.len());
    for some in colours.chunks(SIDE * SIDE) {
        let picture = command(some).unwrap();
        for (text, point) in some.iter().zip(picture.points()) {
            assert_eq!(*point, read(text).filter(|colour| colour[3] != 0), "{text}");
        }
    }
    for text in others {
        let said = command(std::slice::from_ref(&text)).unwrap_err();
        assert!(said.contains("row 1, column 1 cannot be read"), "{text}: {said}");
    }
}

/// A stroke from anywhere to anywhere ends, and its two ends are drawn where they lie in the picture. Catches a number that overflows on the way, and an end that the held line misses.
#[test]
fn a_line_between_any_two_places_draws_both_its_ends() {
    let places = [i32::MIN, -4_097, -1, 0, 13, 31, 32, i32::MAX];
    let ends: Vec<(i32, i32)> = places.iter().flat_map(|x| places.iter().map(move |y| (*x, *y))).collect();
    let ink = Some([0, 0, 0, 255]);
    for (from, to) in ends.iter().flat_map(|from| ends.iter().map(move |to| (*from, *to))) {
        let mut picture = Picture::clear();
        picture.line(from, to, ink);
        for (x, y) in [from, to] {
            assert!(!Picture::holds(x, y) || picture.get(x, y) == ink, "{from:?} to {to:?} misses ({x}, {y})");
        }
    }
}
