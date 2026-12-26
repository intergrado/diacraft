//! What a page draws, from its picture, for the tests that ask that a file opened again draws what the session drew when it was saved.

use diacraft_engine::Session;
use serde_json::json;

use crate::run;
use crate::support::odg_build::Dir;

/// How far two places of a picture may be from each other and be one: under a thirtieth of a millimetre, since a path of an `.odg` is written in whole hundredths of one.
const SAME: f64 = 0.12;

/// The attributes of a picture's elements that say a place.
const PLACES: [&str; 14] = ["d", "transform", "points", "x", "y", "width", "height", "x1", "y1", "x2", "y2", "cx", "cy", "r"];

/// One element of a picture: its name and its places without their numbers, and the numbers.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Mark {
    form: String,
    numbers: Vec<f64>,
}

impl Mark {
    /// Whether the element is a line with an arc on it.
    fn bows(&self) -> bool {
        self.form.starts_with("path ") && self.form.contains(['C', 'A', 'Q'])
    }

    /// A curve that runs straight from its one end to the other is the line between them, which a file may say in its place.
    fn straightened(self) -> Mark {
        let ("path M##C######", &[x, y, x1, y1, x2, y2, to_x, to_y]) = (self.form.as_str(), self.numbers.as_slice()) else { return self };
        let (along, up) = (to_x - x, to_y - y);
        let length = along.hypot(up);
        let stands_on_the_line = |px: f64, py: f64| {
            let (way, aside) = ((px - x) * along + (py - y) * up, (px - x) * up - (py - y) * along);
            aside.abs() <= SAME * length && (0.0..=length * length).contains(&way)
        };
        let straight = length > 0.0 && stands_on_the_line(x1, y1) && stands_on_the_line(x2, y2);
        if straight { Mark { form: "path M##L##".to_owned(), numbers: vec![x, y, to_x, to_y] } } else { self }
    }

    fn same(&self, other: &Mark) -> bool {
        self.form == other.form && self.numbers.iter().zip(&other.numbers).all(|(a, b)| (a - b).abs() <= SAME)
    }
}

/// The elements of the picture of the page that is shown that say a place, in their order.
pub(crate) fn drawn(s: &mut Session, dir: &Dir) -> Vec<Mark> {
    run(s, "file.export", json!({ "path": dir.path("page.svg") }));
    let svg = String::from_utf8(dir.read("page.svg")).unwrap();
    svg.split('<').skip(1).filter_map(|element| mark(element.split('>').next()?)).collect()
}

fn mark(tag: &str) -> Option<Mark> {
    let name = tag.split([' ', '/']).next()?;
    if !["path", "line", "polyline", "polygon", "rect", "circle", "ellipse", "g", "text"].contains(&name) {
        return None;
    }
    let said = PLACES.iter().filter_map(|place| {
        let from = tag.find(&format!(" {place}=\""))? + place.len() + 3;
        tag.get(from..)?.split('"').next()
    });
    let (mut form, mut numbers) = (format!("{name} "), Vec::new());
    for place in said {
        let mut number = String::new();
        for letter in place.chars().chain([' ']) {
            if letter.is_ascii_digit() || letter == '.' || (letter == '-' && number.is_empty()) {
                number.push(letter);
                continue;
            }
            if !number.is_empty() {
                numbers.push(number.parse().unwrap());
                number.clear();
                form.push('#');
            }
            if letter == '-' {
                number.push(letter)
            } else if letter != ' ' && letter != ',' {
                form.push(letter)
            }
        }
    }
    (!numbers.is_empty()).then(|| Mark { form, numbers }.straightened())
}

/// How many lines of the picture have an arc on them.
pub(crate) fn bows(page: &[Mark]) -> usize {
    page.iter().filter(|mark| mark.bows()).count()
}

/// The drawing is saved, and the file opened again draws the page that the session draws. → the session of the file opened again.
#[track_caller]
pub(crate) fn drawn_again(s: &mut Session, dir: &Dir, what: &str) -> Session {
    let page = drawn(s, dir);
    let saved = run(s, "file.save", json!({}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": s.path().unwrap().to_str().unwrap() }));
    let back = drawn(&mut again, dir);
    let differ: Vec<(&Mark, &Mark)> = page.iter().zip(&back).filter(|(a, b)| !a.same(b)).collect();
    assert!(
        page.len() == back.len() && differ.is_empty(),
        "{what}: {} elements, {} again, these differ: {differ:#?}\n{saved}",
        page.len(),
        back.len()
    );
    again
}
