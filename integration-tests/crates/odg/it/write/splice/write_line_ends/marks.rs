//! The line-end marks of the fork, the slanted strokes and the disc, and drawings an earlier DiaCraft wrote with marks of
//! another spread.

use super::{read_end, saved_end, the_marker};
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, num_of, open, open_bytes, part, real, shape_mut};
use crate::write::shapes::write_new::push_shape;
use crate::write::splice::write_markers::{arrowed, attr, base, markers, set};

/// The numbers whose spread changed, with the spread an earlier DiaCraft wrote.
const OLDER: [(u32, f64); 7] = [(5, 1.99), (6, 2.02), (7, 1.92), (18, 2.02), (35, 1.5), (36, 1.5), (37, 1.5)];
const BASES: [f64; 7] = [1.44, 1.8, 2.52, 3.24, 3.96, 9.0, 18.0];
const WEIGHTS: [f64; 3] = [0.75, 2.16, 7.2];

/// The seven numbers whose outlines have arcs, with the straight outline an earlier DiaCraft wrote for each: the number, its view box's height and its path.
const STRAIGHT: [(u32, u32, &str); 7] = [
    (5, 2000, "M 1000 0 L 2000 2000 L 1000 1764 L 0 2000 Z"),
    (6, 2236, "M 1000 0 L 2000 2000 L 1000 2236 L 0 2000 Z"),
    (
        7,
        2000,
        "M 995 0 L 1005 0 L 1005 5 L 1500 480 L 2000 2000 L 1989 2000 L 1491 485 L 1005 19 L 1005 2000 L 995 2000 L 995 19 L 509 485 L 11 2000 L 0 2000 L 500 480 L 995 5 Z",
    ),
    (8, 2000, "M 1000 0 L 2000 2000 L 1000 1764 L 0 2000 Z"),
    (17, 2000, "M 1000 0 L 2000 2000 L 1000 1764 L 0 2000 Z M 1000 514 L 426 1663 L 1000 1528 L 1574 1663 Z"),
    (18, 2236, "M 1000 0 L 2000 2000 L 1000 2236 L 0 2000 Z M 1000 514 L 372 1770 L 1000 1900 L 1628 1770 Z"),
    (19, 2000, "M 1000 0 L 2000 2000 L 1000 1764 L 0 2000 Z M 1000 514 L 426 1663 L 1000 1528 L 1574 1663 Z"),
];

/// Whether a marker's path fills the point of its view box, by the odd-crossings rule; curves are taken in 40 lines each.
pub(crate) fn fills_marker(held: &str, (px, py): (f64, f64)) -> bool {
    let d = attr(held, "svg:d").unwrap();
    let mut rings: Vec<Vec<(f64, f64)>> = Vec::new();
    let mut tokens = d.split(' ');
    while let Some(command) = tokens.next() {
        if command == "Z" {
            continue;
        }
        let mut pair = || (tokens.next().unwrap().parse::<f64>().unwrap(), tokens.next().unwrap().parse::<f64>().unwrap());
        match command {
            "M" => rings.push(vec![pair()]),
            "L" => rings.last_mut().unwrap().push(pair()),
            "C" => {
                let (b, c, e) = (pair(), pair(), pair());
                let ring = rings.last_mut().unwrap();
                let a = *ring.last().unwrap();
                for step in 1..=40 {
                    let t = f64::from(step) / 40.0;
                    let u = 1.0 - t;
                    let at = |a: f64, b: f64, c: f64, e: f64| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * e;
                    ring.push((at(a.0, b.0, c.0, e.0), at(a.1, b.1, c.1, e.1)));
                }
            }
            other => panic!("command {other} in {d}"),
        }
    }
    let mut inside = false;
    for ring in &rings {
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            if (a.1 > py) != (b.1 > py) && px < a.0 + (py - a.1) / (b.1 - a.1) * (b.0 - a.0) {
                inside = !inside;
            }
        }
    }
    inside
}

/// 23 leans from the upper right to the lower left and runs on its spine, 29 has the middle stroke of the fork, and 42 is a disc that is not centred.
#[test]
fn odg_styles_v125_the_slanted_stroke_the_fork_and_the_disc_of_42() {
    for (n, name, width, view_box, inked, bare) in [
        (
            23.0,
            "DiaCraft_20_end_20_23_20_t23",
            "6.54pt",
            "0 0 2000 3163",
            vec![(1800.0, 1200.0), (200.0, 2800.0), (1000.0, 100.0)],
            vec![(200.0, 1200.0), (1800.0, 2800.0)],
        ),
        (
            29.0,
            "DiaCraft_20_end_20_29_20_t23",
            "4.905pt",
            "0 0 1500 3000",
            vec![(750.0, 100.0), (750.0, 700.0)],
            vec![(550.0, 300.0), (750.0, 2250.0)],
        ),
        (42.0, "DiaCraft_20_end_20_42", "4.905pt", "0 0 1500 1500", vec![(750.0, 750.0)], vec![]),
    ] {
        let bytes = saved_end(&real, n, 2.0, 0.75);
        let after = part(&bytes, "content.xml");
        let held = the_marker(&bytes);
        assert_eq!(attr(&after, "draw:marker-end-width").as_deref(), Some(width), "{n}: {after}");
        assert!(held.contains(&format!(r#"draw:name="{name}""#)) && held.contains(&format!(r#"svg:viewBox="{view_box}""#)), "{held}");
        assert!(!after.contains("marker-end-center"), "{n}: {after}");
        for at in inked {
            assert!(fills_marker(&held, at), "{n}: {at:?} is bare in {held}");
        }
        for at in bare {
            assert!(!fills_marker(&held, at), "{n}: {at:?} is inked in {held}");
        }
        assert_eq!(read_end(&bytes), (n, 2.0));
    }
}

/// A drawing as an earlier DiaCraft wrote it: for each number its marker in the older box, and a line for each size class at three weights.
fn older_drawing() -> (Open, Vec<(u32, usize, String)>) {
    let (mut common, mut auto, mut page, mut made) = (String::new(), String::new(), String::new(), Vec::new());
    for (n, spread) in OLDER {
        let name = if n == 5 || n == 6 { format!("DiaCraft_20_end_20_{n}") } else { format!("DiaCraft_20_end_20_{n}_20_t23") };
        let units = (spread * 1000.0_f64).round();
        common += &format!(r#"<draw:marker draw:name="{name}" svg:viewBox="0 0 {units} 2000" svg:d="M 0 0 L {units} 0 L 0 2000 Z"/>"#);
        for (class, base) in BASES.into_iter().enumerate() {
            for weight in WEIGHTS {
                let (style, y) = (format!("g{}", made.len()), made.len() + 1);
                let width = format!("{}pt", (spread * (base + weight) * 10_000.0).round() / 10_000.0);
                auto += &format!(
                    r#"<style:style style:name="{style}" style:family="graphic"><style:graphic-properties draw:marker-end="{name}" draw:marker-end-width="{width}" svg:stroke-width="{weight}pt" draw:stroke="solid"/></style:style>"#
                );
                page += &format!(r#"<draw:line draw:style-name="{style}" svg:x1="1cm" svg:y1="{y}mm" svg:x2="5cm" svg:y2="{y}mm"/>"#);
                made.push((n, class, width));
            }
        }
    }
    (open(&Drawing::a4().common(&common).auto(&auto).page(&page)), made)
}

/// The number and class of each line of the older drawing as `bytes` reads.
fn older_ends(bytes: &[u8], count: usize) -> Vec<(f64, f64)> {
    let back = open_bytes(bytes.to_vec());
    let shapes = &back.doc.pages.get(0).unwrap().shapes;
    (0..count).map(|k| (num_of(shapes.get(k).unwrap(), "EndArrow"), num_of(shapes.get(k).unwrap(), "EndArrowSize"))).collect()
}

#[test]
fn odg_styles_v126_an_older_drawing_reads_the_same_and_keeps_its_widths_over_an_edit_elsewhere() {
    let (mut o, made) = older_drawing();
    let want: Vec<(f64, f64)> = made.iter().map(|(n, class, _)| (f64::from(*n), *class as f64)).collect();
    assert_eq!(older_ends(&o.bytes, made.len()), want);
    let unedited = real(&o.doc, &o.bytes, &o.index).unwrap();
    assert!(!unedited.edited && unedited.bytes == o.bytes);
    // A line of another number is added: every older width stands, and each line still reads as it did.
    let id = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, arrowed(id, None, Some((13.0, 2.0)), 0.75));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    let content = part(&saved.bytes, "content.xml");
    for (n, class, width) in &made {
        assert!(content.contains(&format!(r#"draw:marker-end-width="{width}""#)), "{n} class {class}: {width} is gone");
    }
    assert_eq!(older_ends(&saved.bytes, made.len()), want);
}

#[test]
fn odg_styles_v126_a_new_line_in_an_older_drawing_is_written_by_the_held_markers_box() {
    for (n, width, newer_width, newer_box) in [
        (35u32, "4.905pt", "5.3955pt", "0 0 1650 2440"),
        (5, "6.5073pt", "6.54pt", "0 0 2000 2000"),
        (6, "6.6054pt", "6.54pt", "0 0 2000 2236"),
        (18, "6.6054pt", "6.54pt", "0 0 2000 2236"),
        (7, "6.2784pt", "6.54pt", "0 0 2000 2000"),
    ] {
        // The same number at size 2 and 0.75 pt: in the older drawing the marker it holds is named, at its own box's width.
        let (mut o, made) = older_drawing();
        let id = o.index.next_id(0).unwrap();
        push_shape(&mut o.doc, arrowed(id, None, Some((f64::from(n), 2.0)), 0.75));
        let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
        assert_eq!(markers(&saved.bytes).len(), OLDER.len(), "{n}: no marker is added");
        let back = open_bytes(saved.bytes.clone());
        let new = back.doc.pages.get(0).unwrap().shapes.get(made.len()).unwrap();
        assert_eq!((num_of(new, "EndArrow"), num_of(new, "EndArrowSize")), (f64::from(n), 2.0), "{n}");
        let content = part(&saved.bytes, "content.xml");
        // (The older lines of the same width, and the new one.)
        let older = made.iter().filter(|(_, _, w)| w == width).count();
        assert_eq!(content.matches(&format!(r#"draw:marker-end-width="{width}""#)).count(), older + 1, "{n}: {width}");
        // A drawing that holds no such marker gets the newer box and width.
        let bytes = saved_end(&real, f64::from(n), 2.0, 0.75);
        assert_eq!(attr(&part(&bytes, "content.xml"), "draw:marker-end-width").as_deref(), Some(newer_width), "{n}");
        assert!(the_marker(&bytes).contains(&format!(r#"svg:viewBox="{newer_box}""#)), "{n}: {}", the_marker(&bytes));
        assert_eq!(read_end(&bytes), (f64::from(n), 2.0), "{n}");
    }
}

#[test]
fn odg_styles_a_weight_or_size_edit_on_an_older_line_writes_the_width_by_the_held_box() {
    // The first line of each number is its class 0 at 0.75 pt. Each edit here keeps the marker's name: 5 and 6 are solid, with no band class in the name, and for
    // the others each pair of weight and size class is in band class 23.
    for (k, (n, spread)) in OLDER.into_iter().enumerate() {
        let banded = !(n == 5 || n == 6);
        // The size and the weight are edited, or the weight alone.
        for (size, weight) in [(Some(3.0), if banded { 0.9678 } else { 3.0 }), (None, if banded { 0.43 } else { 3.0 })] {
            let (mut o, _) = older_drawing();
            let id = o.doc.pages.get(0).unwrap().shapes.get(k * 21).unwrap().id;
            set(shape_mut(&mut o.doc, 0, id), "LineWeight", weight / 72.0);
            if let Some(size) = size {
                set(shape_mut(&mut o.doc, 0, id), "EndArrowSize", size);
            }
            let class: f64 = size.unwrap_or(0.0);
            let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
            let width = format!("{}pt", (spread * (BASES[class as usize] + weight) * 10_000.0_f64).round() / 10_000.0);
            assert!(part(&saved.bytes, "content.xml").contains(&format!(r#"draw:marker-end-width="{width}""#)), "{n}: {width}");
            let back = open_bytes(saved.bytes.clone());
            let line = back.doc.pages.get(0).unwrap().shapes.get(k * 21).unwrap();
            assert_eq!((num_of(line, "EndArrow"), num_of(line, "EndArrowSize")), (f64::from(n), class), "{n} at {weight}");
        }
    }
}

#[test]
fn odg_styles_an_edit_that_changes_the_band_of_an_older_line_adds_a_marker_in_the_box_of_its_spread() {
    // 35 at 3 pt and class 3 is in band class 48, a name the drawing does not hold: the marker is written with its spread of 1.65.
    let (mut o, _) = older_drawing();
    let id = o.doc.pages.get(0).unwrap().shapes.get(4 * 21).unwrap().id;
    set(shape_mut(&mut o.doc, 0, id), "LineWeight", 3.0 / 72.0);
    set(shape_mut(&mut o.doc, 0, id), "EndArrowSize", 3.0);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    assert_eq!(markers(&saved.bytes).len(), OLDER.len() + 1);
    assert!(part(&saved.bytes, "content.xml").contains(r#"draw:marker-end-width="10.296pt""#));
    let back = open_bytes(saved.bytes.clone());
    let line = back.doc.pages.get(0).unwrap().shapes.get(4 * 21).unwrap();
    assert_eq!((num_of(line, "EndArrow"), num_of(line, "EndArrowSize")), (35.0, 3.0));
}

#[test]
fn odg_styles_35_and_7_written_new_read_back_at_the_weights_where_the_spreads_meet() {
    let mut o = open(&base());
    let first = o.index.next_id(0).unwrap();
    let mut made = Vec::new();
    for n in [35u32, 7] {
        for class in 0..7usize {
            for weight in [2.16, 3.96, 4.68, 5.4, 7.2, 14.04, 14.76, 15.48] {
                let id = first + u32::try_from(made.len()).unwrap();
                push_shape(&mut o.doc, arrowed(id, None, Some((f64::from(n), class as f64)), weight));
                made.push((f64::from(n), class as f64, weight));
            }
        }
    }
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    let back = open_bytes(saved.bytes.clone());
    let shapes = &back.doc.pages.get(0).unwrap().shapes;
    for (k, (n, class, weight)) in made.iter().enumerate() {
        let s = shapes.get(k + 1).unwrap();
        assert_eq!((num_of(s, "EndArrow"), num_of(s, "EndArrowSize")), (*n, *class), "{n} class {class} at {weight}");
    }
}

/// A marker of our name whose sides and back are straight reads as its number and size class, its file keeps its bytes when nothing is
/// edited, and the marker stays as it is over an edit elsewhere.
#[test]
fn odg_styles_a_straight_marker_of_the_marks_with_arcs_reads_as_its_number_and_stays_as_it_is() {
    for (n, height, d) in STRAIGHT {
        let name = if [5, 6, 8].contains(&n) { format!("DiaCraft_20_end_20_{n}") } else { format!("DiaCraft_20_end_20_{n}_20_t23") };
        let marker = format!(r#"<draw:marker draw:name="{name}" svg:viewBox="0 0 2000 {height}" svg:d="{d}"/>"#);
        let style = format!(
            r#"<style:style style:name="g" style:family="graphic"><style:graphic-properties draw:marker-end="{name}" draw:marker-end-width="6.54pt" svg:stroke-width="0.75pt" draw:stroke="solid"/></style:style>"#
        );
        let line = r#"<draw:line draw:style-name="g" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm"/>"#;
        let mut o = open(&Drawing::a4().common(&marker).auto(&style).page(line));
        assert_eq!(older_ends(&o.bytes, 1), vec![(f64::from(n), 2.0)], "{n}");
        let unedited = real(&o.doc, &o.bytes, &o.index).unwrap();
        assert!(!unedited.edited && unedited.bytes == o.bytes, "{n}: a save with no edit is the file");
        let id = o.index.next_id(0).unwrap();
        push_shape(&mut o.doc, arrowed(id, None, Some((13.0, 2.0)), 0.75));
        let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
        assert!(markers(&saved.bytes).iter().any(|m| m.contains(&format!(r#"svg:d="{d}""#))), "{n}: the held marker is as it was");
        assert_eq!(older_ends(&saved.bytes, 1), vec![(f64::from(n), 2.0)], "{n} after an edit elsewhere");
    }
}

/// The seven marks with arcs, written new at every size class and three weights, read back as their number and class; a second save is no edit.
#[test]
fn odg_styles_the_marks_with_arcs_are_written_at_every_size_and_three_weights_and_read_back() {
    let mut o = open(&base());
    let first = o.index.next_id(0).unwrap();
    let mut made = Vec::new();
    for n in STRAIGHT.map(|row| row.0) {
        for class in 0..7usize {
            for weight in [0.25, 2.0, 10.0] {
                let id = first + u32::try_from(made.len()).unwrap();
                push_shape(&mut o.doc, arrowed(id, None, Some((f64::from(n), class as f64)), weight));
                made.push((f64::from(n), class as f64, weight));
            }
        }
    }
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    let back = open_bytes(saved.bytes.clone());
    let shapes = &back.doc.pages.get(0).unwrap().shapes;
    for (k, (n, class, weight)) in made.iter().enumerate() {
        let s = shapes.get(k + 1).unwrap();
        assert_eq!((num_of(s, "EndArrow"), num_of(s, "EndArrowSize")), (*n, *class), "{n} class {class} at {weight}");
    }
    let again = real(&back.doc, &saved.bytes, &back.index).unwrap();
    assert!(!again.edited && again.bytes == saved.bytes);
}
