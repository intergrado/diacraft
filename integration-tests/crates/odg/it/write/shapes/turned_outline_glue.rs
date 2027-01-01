//! **A glue point of a polygon, a polyline, a path or a frame of the file is written again for the pose the shape has now** (the row on
//! `draw:transform`): LibreOffice measures a `draw:glue-point` on the box the shape takes up on the page, so a turn, a flip or a resize of a turned outline moves the point off its row.
//!
//! Both ways of saving are asked: into the file ([`real`]), and from the model alone. **The numbers wanted are worked out here**, from the points of each outline and no code of the crate: the
//! outline and the point are turned about the middle of the frame, and the element is the point's share of the box round the turned outline, 10 cm for a whole side, y down the page.

use std::sync::Arc;

use diacraft_doc::{Document, Value};
use diacraft_odg::{WriteError, WriteOptions, Written, write_with};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part, real, shape_mut};
use crate::write::plan::write_splice_flip::{attr, element, id_of, put, shape_named};

/// The frame every shape here has, centimetres: 4 by 2, its middle at (6, 5) from the page's top left.
const SIZE: (f64, f64) = (4.0, 2.0);

/// The glue point: id 5 (no point has the id 4, so the shape's rows leave a gap), 30 % of the box left of its middle and 20 % of it down.
const POINT: &str = r#"<draw:glue-point draw:id="5" svg:x="-3cm" svg:y="2cm" draw:escape-direction="right"/>"#;

const KINDS: [&str; 4] = ["polygon", "polyline", "path", "frame"];

/// The poses a shape that stood upright is put in: a turn (degrees, counterclockwise) and the flips.
const POSES: [(f64, (bool, bool)); 8] = [
    (30.0, (false, false)),
    (90.0, (false, false)),
    (180.0, (false, false)),
    (-100.0, (false, false)),
    (0.0, (true, false)),
    (0.0, (false, true)),
    (30.0, (true, false)),
    (90.0, (true, true)),
];

const WORDS: &str = "a turn of a shape of the file whose connectors are glued to a glue point";

/// A one-pixel picture.
const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAAAAAA6fptVAAAACklEQVR4nGNgAAAAAgABSK+kcQAAAABJRU5ErkJggg==";

/// A graphic style that says a picture's points are its own, and nothing else.
const OWN: &str = r#"<style:style style:name="own" style:family="graphic"><style:graphic-properties xmlns:diacraft="urn:app.diacraft:extension" diacraft:glue="own"/></style:style>"#;

const WAYS: [Way; 2] = [Way::IntoTheFile, Way::FromTheModel];

/// The two ways of saving a drawing that was opened from a file.
#[derive(Clone, Copy, Debug)]
enum Way {
    IntoTheFile,
    FromTheModel,
}

/// A box on the page about the middle of the frame, y up.
#[derive(Clone, Copy, Debug)]
struct Around {
    left: f64,
    right: f64,
    bottom: f64,
    top: f64,
}

impl Around {
    fn of(points: &[(f64, f64)]) -> Around {
        let start = Around { left: f64::MAX, right: f64::MIN, bottom: f64::MAX, top: f64::MIN };
        points.iter().fold(start, |b, p| Around { left: b.left.min(p.0), right: b.right.max(p.0), bottom: b.bottom.min(p.1), top: b.top.max(p.1) })
    }

    /// The place of a glue point element (`x` and `y` in centimetres, 10 for a whole side, y down) in this box.
    fn at(&self, (x, y): (f64, f64)) -> (f64, f64) {
        let (w, h) = (self.right - self.left, self.top - self.bottom);
        ((self.left + self.right) / 2.0 + w * x / 10.0, (self.bottom + self.top) / 2.0 - h * y / 10.0)
    }

    /// The element that says the place `p`: the inverse of [`Around::at`].
    fn says(&self, p: (f64, f64)) -> (f64, f64) {
        let (w, h) = (self.right - self.left, self.top - self.bottom);
        (10.0 * (p.0 - (self.left + self.right) / 2.0) / w, -10.0 * (p.1 - (self.bottom + self.top) / 2.0) / h)
    }
}

/// The outline of `kind` in its frame of `size`, about the frame's middle, y up: the corners of a triangle, the points of a curve taken so closely that its box is theirs, or a frame's corners. **The curve
/// stands at the top of its frame**, a quarter of the height above where its view box has it: a path's own box is put at `svg:x`, `svg:y`, as LibreOffice draws it.
fn outline(kind: &str, (w, h): (f64, f64)) -> Vec<(f64, f64)> {
    let shares: Vec<(f64, f64)> = match kind {
        "polygon" | "polyline" => vec![(0.0, 0.0), (0.25, 1.0), (1.0, 0.0)],
        // `M 0 2000 C 0 0 4000 0 4000 2000 Z` in a view box of 4000 by 2000: a hump of three quarters of the height, whose own box begins at the frame's corner.
        "path" => (0..=200_000)
            .map(|i| {
                let t = f64::from(i) / 200_000.0;
                let u = 1.0 - t;
                (3.0 * t * t * u + t * t * t, 3.0 * t * u * u + 3.0 * t * t * u + 0.25)
            })
            .collect(),
        "frame" => vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        other => panic!("no kind {other}"),
    };
    shares.into_iter().map(|(x, y)| ((x - 0.5) * w, (y - 0.5) * h)).collect()
}

/// A point of a shape's own frame on the page: mirrored, then turned.
fn posed((degrees, flip): (f64, (bool, bool)), (x, y): (f64, f64)) -> (f64, f64) {
    let (s, c) = degrees.to_radians().sin_cos();
    let (x, y) = (if flip.0 { -x } else { x }, if flip.1 { -y } else { y });
    (x * c - y * s, x * s + y * c)
}

/// The box round the outline of `kind` in a frame of `size` that stands in `pose`: a shape written as a custom shape for a flip has its frame's.
fn around(kind: &str, size: (f64, f64), pose: (f64, (bool, bool))) -> Around {
    let kind = if pose.1 == (false, false) { kind } else { "frame" };
    Around::of(&outline(kind, size).into_iter().map(|p| posed(pose, p)).collect::<Vec<_>>())
}

/// The shape `S` of `kind` holding `points`, upright, or in the place `transform` gives it.
fn shape(kind: &str, points: &str, transform: Option<&str>) -> String {
    let place = transform.map_or_else(|| r#"svg:x="4cm" svg:y="4cm""#.to_owned(), |t| format!(r#"draw:transform="{t}""#));
    let head = format!(r#"draw:name="S" xml:id="s" draw:id="s" svg:width="4cm" svg:height="2cm" {place}"#);
    match kind {
        "polygon" | "polyline" => {
            format!(r#"<draw:{kind} {head} svg:viewBox="0 0 4000 2000" draw:points="0,2000 1000,0 4000,2000">{points}<text:p/></draw:{kind}>"#)
        }
        "path" => format!(r#"<draw:path {head} svg:viewBox="0 0 4000 2000" svg:d="M 0 2000 C 0 0 4000 0 4000 2000 Z">{points}<text:p/></draw:path>"#),
        "frame" => format!("<draw:frame {head}><draw:text-box><text:p>T</text:p></draw:text-box>{points}</draw:frame>"),
        other => panic!("no kind {other}"),
    }
}

/// `draw:transform` of the frame turned by `degrees` about its middle, (6, 5) on the page.
fn turned(degrees: f64) -> String {
    let (s, c) = degrees.to_radians().sin_cos();
    let (hx, hy) = (2.0 * c + 1.0 * s, -2.0 * s + 1.0 * c);
    format!("rotate ({:?}) translate ({}cm {}cm)", degrees.to_radians(), 6.0 - hx, 5.0 - hy)
}

/// A connector named `name` from a free place to the glue point `point` of `S`.
fn connector(name: &str, point: u32) -> String {
    format!(
        r#"<draw:connector draw:name="{name}" draw:type="line" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="5cm" draw:end-shape="s" draw:end-glue-point="{point}"><text:p/></draw:connector>"#
    )
}

fn drawing(kind: &str, points: &str, transform: Option<&str>) -> Open {
    open(&Drawing::a4().page(&format!("{}{}", shape(kind, points, transform), connector("C", 5))))
}

fn save(way: Way, doc: &Document, o: &Open) -> Result<Written, WriteError> {
    match way {
        Way::IntoTheFile => real(doc, &o.bytes, &o.index),
        Way::FromTheModel => write_with(doc, None, &WriteOptions::default()),
    }
}

/// The model of `o` with the shape `S` in `pose`.
fn put_in(o: &Open, (degrees, flip): (f64, (bool, bool))) -> Document {
    let (mut doc, id) = (o.doc.clone(), id_of(o, "S"));
    put(&mut doc, id, "Angle", degrees.to_radians());
    for (name, on) in [("FlipX", flip.0), ("FlipY", flip.1)] {
        if on {
            put(&mut doc, id, name, 1.0);
        }
    }
    doc
}

/// The start tags of the glue points in the element `S` of the file `bytes`, in order.
fn points_in(bytes: &[u8]) -> Vec<String> {
    let text = element(&part(bytes, "content.xml"), "S");
    text.match_indices("<draw:glue-point ").map(|(at, _)| text[at..at + text[at..].find('>').expect("a tag's end")].to_owned()).collect()
}

/// `svg:x` and `svg:y` of a glue point element, centimetres.
fn said(tag: &str) -> (f64, f64) {
    let cm = |name: &str| attr(tag, name).and_then(|v| v.trim_end_matches("cm").parse::<f64>().ok()).unwrap_or_else(|| panic!("no {name}: {tag}"));
    (cm("svg:x"), cm("svg:y"))
}

/// The number the cell `name` of the row `ix` of `S`'s connection points holds.
fn row_number(doc: &Document, ix: u32, name: &str) -> f64 {
    let sheet = &shape_named(doc, "S").sheet;
    let rows = sheet.sections.iter().filter(|s| s.name.as_str() == "Connection").flat_map(|s| s.rows.iter());
    let row = rows.into_iter().find(|r| r.ix == Some(ix)).unwrap_or_else(|| panic!("no row {ix}"));
    row.cells.get(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0)
}

fn near(a: (f64, f64), b: (f64, f64), within: f64) -> bool {
    (a.0 - b.0).abs() < within && (a.1 - b.1).abs() < within
}

/// **The point is on the turned row, by the element's own numbers**: every kind, in every pose, by both ways of saving. The file read again has the row where the model has it, and the element
/// is the share of the box round the shape as it stands now.
#[test]
fn a_glue_point_of_a_turned_or_flipped_outline_or_frame_is_written_again_for_the_box_it_takes_up_now() {
    let mut misses = Vec::new();
    for kind in KINDS {
        let o = drawing(kind, POINT, None);
        // Where the point is in the shape's own frame, about its middle: the file has the shape upright.
        let place = around(kind, SIZE, (0.0, (false, false))).at((-3.0, 2.0));
        for pose in POSES {
            for way in WAYS {
                let case = format!("a {kind} at {pose:?}, {way:?}");
                let doc = put_in(&o, pose);
                let written = match save(way, &doc, &o) {
                    Ok(written) => written,
                    Err(e) => {
                        misses.push(format!("{case}: refused: {e}"));
                        continue;
                    }
                };
                let want = around(kind, SIZE, pose).says(posed(pose, place));
                let tags = points_in(&written.bytes);
                let got: Vec<_> = tags.iter().map(|t| (attr(t, "draw:id").unwrap_or_default(), said(t))).collect();
                if got.len() != 1 || got[0].0 != "5" || !near(got[0].1, want, 2e-5) {
                    misses.push(format!("{case}: the elements are {got:?}, one of the id 5 at {want:?} is wanted"));
                }
                let back = open_bytes(written.bytes);
                let read = (row_number(&back.doc, 5, "X"), row_number(&back.doc, 5, "Y"));
                let had = (row_number(&doc, 5, "X"), row_number(&doc, 5, "Y"));
                if !near(read, had, 1e-6) {
                    misses.push(format!("{case}: the row read back is at {read:?}, the model has it at {had:?}"));
                }
            }
        }
    }
    assert!(misses.is_empty(), "{} misses:\n{}", misses.len(), misses.join("\n"));
}

/// The value of a formula the reader gives a glue point's coordinate: a sum of shares of `Width` and `Height`.
fn worked_out(formula: &str, (w, h): (f64, f64)) -> f64 {
    let term = |t: &str| {
        let (name, share) = t.split_once('*').unwrap_or((t, "1"));
        let share: f64 = share.trim_matches(['(', ')']).parse().unwrap_or_else(|_| panic!("no share: {formula}"));
        share * if name == "Width" { w } else { h }
    };
    formula.split('+').map(term).sum()
}

/// **A resize of an outline the file turned moves the point too**: the box round the turned outline is not the old box stretched. The shape stands at 30 degrees in the file, and the model
/// makes it half as wide again and leaves its height.
#[test]
fn a_glue_point_of_a_turned_outline_is_written_again_when_the_shape_is_resized() {
    let pose = (30.0, (false, false));
    let wide = (6.0, 2.0);
    for kind in KINDS {
        let o = drawing(kind, POINT, Some(&turned(30.0)));
        // The point on the page, back through the turn, is its place in the frame; the row says it as shares of the size.
        let before = posed((-30.0, (false, false)), around(kind, SIZE, pose).at((-3.0, 2.0)));
        let inches = (wide.0 / 2.54, wide.1 / 2.54);
        let mut doc = o.doc.clone();
        let id = id_of(&o, "S");
        put(&mut doc, id, "Width", inches.0);
        {
            let sheet = Arc::make_mut(&mut shape_mut(&mut doc, 0, id).sheet);
            sheet.cells.get_mut("LocPinX").expect("a pin").value = Value::from_number(inches.0 / 2.0);
            for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Connection") {
                for row in Arc::make_mut(section).rows.iter_mut() {
                    let row = Arc::make_mut(row);
                    for name in ["X", "Y"] {
                        let cell = row.cells.get_mut(name).expect("a coordinate");
                        if let Some(formula) = cell.formula.text().map(str::to_owned) {
                            cell.value = Value::from_number(worked_out(&formula, inches));
                        }
                    }
                }
            }
        }
        let place = ((row_number(&doc, 5, "X") - inches.0 / 2.0) * 2.54, (row_number(&doc, 5, "Y") - inches.1 / 2.0) * 2.54);
        let first = ((row_number(&o.doc, 5, "X") - SIZE.0 / 5.08) * 2.54, (row_number(&o.doc, 5, "Y") - SIZE.1 / 5.08) * 2.54);
        assert!(near(first, before, 1e-6), "a {kind}: the file is read with the point at {first:?}, {before:?} by hand");
        let want = around(kind, wide, pose).says(posed(pose, place));
        for way in WAYS {
            let written = save(way, &doc, &o).unwrap_or_else(|e| panic!("a {kind}, {way:?}: refused: {e}"));
            let tags = points_in(&written.bytes);
            assert_eq!(tags.len(), 1, "a {kind}, {way:?}: {tags:?}");
            assert!(near(said(&tags[0]), want, 2e-5), "a {kind}, {way:?}: the element is {}, {want:?} is wanted", tags[0]);
        }
    }
}

/// **The way out turns with the shape, to the nearest side of the page**, and says none where two sides are as near. A `horizontal` or a `vertical` one turns likewise.
#[test]
fn the_way_out_of_a_glue_point_turns_with_the_shape_to_the_nearest_side() {
    let cases = [
        ("right", 30.0, "right"),
        ("right", 60.0, "up"),
        ("right", 90.0, "up"),
        ("right", 180.0, "left"),
        ("right", 45.0, "auto"),
        ("down", -80.0, "left"),
        ("horizontal", 90.0, "vertical"),
        ("vertical", 100.0, "horizontal"),
        ("horizontal", 180.0, "horizontal"),
        ("auto", 90.0, "auto"),
    ];
    for kind in KINDS {
        for (was, degrees, want) in cases {
            let o = drawing(kind, &POINT.replace("\"right\"", &format!("\"{was}\"")), None);
            for way in WAYS {
                let written = save(way, &put_in(&o, (degrees, (false, false))), &o)
                    .unwrap_or_else(|e| panic!("a {kind}, {was} at {degrees}, {way:?}: refused: {e}"));
                let tags = points_in(&written.bytes);
                assert_eq!(
                    attr(&tags[0], "draw:escape-direction").as_deref(),
                    Some(want),
                    "a {kind}, {was} turned {degrees} degrees, {way:?}: {}",
                    tags[0]
                );
            }
        }
    }
}

/// **A point the file placed by `draw:align` or by a percentage keeps its form through whole quarter turns**, the side it names turned with the shape, and is written as lengths from the
/// middle after any other turn. (A percentage is read in the shape's own frame, so it is as it was.)
#[test]
fn a_glue_point_by_a_side_or_a_percentage_keeps_its_form_through_a_quarter_turn_only() {
    let points = concat!(
        r#"<draw:glue-point draw:id="5" svg:x="1cm" svg:y="0.5cm" draw:align="top-left" draw:escape-direction="up"/>"#,
        r#"<draw:glue-point draw:id="6" svg:x="25%" svg:y="-10%" draw:escape-direction="auto"/>"#
    );
    for kind in KINDS {
        let o = drawing(kind, points, None);
        for way in WAYS {
            for (degrees, align, x, y, out) in [
                (90.0, "bottom-left", "0.5cm", "-1cm", "left"),
                (180.0, "bottom-right", "-1cm", "-0.5cm", "down"),
                (-90.0, "top-right", "-0.5cm", "1cm", "right"),
            ] {
                let doc = put_in(&o, (degrees, (false, false)));
                let written = save(way, &doc, &o).unwrap_or_else(|e| panic!("a {kind} at {degrees}, {way:?}: refused: {e}"));
                let tags = points_in(&written.bytes);
                let of = |tag: &str| ["draw:align", "svg:x", "svg:y", "draw:escape-direction"].map(|name| attr(tag, name).unwrap_or_default());
                assert_eq!(of(&tags[0]), [align, x, y, out], "a {kind} at {degrees}, {way:?}");
                assert_eq!(of(&tags[1]), ["", "25%", "-10%", "auto"], "a {kind} at {degrees}, {way:?}");
                let back = open_bytes(written.bytes);
                for ix in [5, 6] {
                    let at = |doc: &Document| (row_number(doc, ix, "X"), row_number(doc, ix, "Y"));
                    assert!(
                        near(at(&back.doc), at(&doc), 1e-6),
                        "a {kind} at {degrees}, {way:?}: row {ix} is at {:?}, {:?} was saved",
                        at(&back.doc),
                        at(&doc)
                    );
                }
            }
            let doc = put_in(&o, (30.0, (false, false)));
            let written = save(way, &doc, &o).unwrap_or_else(|e| panic!("a {kind} at 30, {way:?}: refused: {e}"));
            for (tag, ix) in points_in(&written.bytes).iter().zip([5, 6]) {
                assert_eq!(attr(tag, "draw:align"), None, "a {kind} at 30, {way:?}: {tag}");
                let place = ((row_number(&doc, ix, "X") * 2.54 - 2.0), (row_number(&doc, ix, "Y") * 2.54 - 1.0));
                let pose = (30.0, (false, false));
                let want = around(kind, SIZE, pose).says(posed(pose, place));
                assert!(near(said(tag), want, 2e-5), "a {kind} at 30, {way:?}: {tag}, {want:?} is wanted");
            }
        }
    }
}

/// A frame's point that stands before its text box, where LibreOffice drops it, is written after it when the frame is turned.
#[test]
fn a_frames_glue_point_before_its_text_box_is_written_after_it_once_the_frame_is_turned() {
    let made = shape("frame", "", None);
    let open_end = made.find('>').expect("a start tag") + 1;
    let first = format!("{}{POINT}{}", &made[..open_end], &made[open_end..]);
    let o = open(&Drawing::a4().page(&format!("{first}{}", connector("C", 5))));
    for way in WAYS {
        let written = save(way, &put_in(&o, (30.0, (false, false))), &o).unwrap_or_else(|e| panic!("{way:?}: refused: {e}"));
        let text = element(&part(&written.bytes, "content.xml"), "S");
        assert_eq!(text.matches("<draw:glue-point ").count(), 1, "{way:?}: {text}");
        assert!(text.find("<draw:glue-point ") > text.find("</draw:text-box>"), "{way:?}: the point stands after the text box: {text}");
    }
}

/// The new elements of a frame stand before its title, where the standard puts them.
#[test]
fn the_glue_points_of_a_turned_frame_stand_before_its_title() {
    let made = shape("frame", POINT, None).replace("</draw:frame>", "<svg:title>A title</svg:title></draw:frame>");
    let o = open(&Drawing::a4().page(&format!("{made}{}", connector("C", 5))));
    for way in WAYS {
        let written = save(way, &put_in(&o, (30.0, (false, false))), &o).unwrap_or_else(|e| panic!("{way:?}: refused: {e}"));
        let text = element(&part(&written.bytes, "content.xml"), "S");
        assert!(text.find("<draw:glue-point ") < text.find("<svg:title"), "{way:?}: {text}");
        assert!(text.find("<draw:glue-point ") > text.find("</draw:text-box>"), "{way:?}: {text}");
    }
}

/// The picture `S` with `points`, on the style [`OWN`].
fn own_picture(points: &str) -> String {
    format!(
        r#"<draw:frame draw:style-name="own" draw:name="S" xml:id="s" draw:id="s" svg:width="4cm" svg:height="2cm" svg:x="4cm" svg:y="4cm"><draw:image><office:binary-data>{PNG}</office:binary-data></draw:image>{points}</draw:frame>"#
    )
}

/// **A picture whose points are its own** (`diacraft:glue="own"`: row *r* is the element of the id *r* + 4) has each of them written again when it is turned.
#[test]
fn a_picture_with_points_of_its_own_has_them_written_again_when_it_is_turned() {
    let points = concat!(
        r#"<draw:glue-point draw:id="4" svg:x="2.5cm" svg:y="-5cm" draw:escape-direction="up"/>"#,
        r#"<draw:glue-point draw:id="5" svg:x="-3cm" svg:y="2cm" draw:escape-direction="right"/>"#
    );
    let o = open(&Drawing::a4().auto(OWN).page(&format!("{}{}{}", own_picture(points), connector("C", 4), connector("D", 5))));
    let upright = Around::of(&outline("frame", SIZE));
    for (degrees, ways) in [(30.0, ["up", "right"]), (90.0, ["left", "up"])] {
        let pose = (degrees, (false, false));
        let doc = put_in(&o, pose);
        for way in WAYS {
            let written = save(way, &doc, &o).unwrap_or_else(|e| panic!("at {degrees}, {way:?}: refused: {e}"));
            let tags = points_in(&written.bytes);
            assert_eq!(tags.iter().map(|t| attr(t, "draw:id").unwrap()).collect::<Vec<_>>(), ["4", "5"], "at {degrees}, {way:?}");
            for ((tag, at), out) in tags.iter().zip([(2.5, -5.0), (-3.0, 2.0)]).zip(ways) {
                let want = around("frame", SIZE, pose).says(posed(pose, upright.at(at)));
                assert!(near(said(tag), want, 2e-5), "at {degrees}, {way:?}: {tag}, {want:?} is wanted");
                assert_eq!(attr(tag, "draw:escape-direction").as_deref(), Some(out), "at {degrees}, {way:?}: {tag}");
            }
            let back = open_bytes(written.bytes);
            for ix in [0, 1] {
                let at = |doc: &Document| (row_number(doc, ix, "X"), row_number(doc, ix, "Y"));
                assert!(near(at(&back.doc), at(&doc), 1e-6), "at {degrees}, {way:?}: row {ix} is at {:?}, {:?} was saved", at(&back.doc), at(&doc));
            }
        }
    }
}

/// **All six points of such a picture are there after a quarter turn**, which touches no style of the picture: the save must still ask its style whose the points are, or it would take the first
/// four for the sides every frame has and leave them out.
#[test]
fn a_picture_with_six_points_of_its_own_keeps_them_all_through_a_quarter_turn() {
    let across = |i: u32| f64::from(i) - 2.5;
    let points: String = (0..6)
        .map(|i| format!(r#"<draw:glue-point draw:id="{}" svg:x="{}cm" svg:y="2cm" draw:escape-direction="auto"/>"#, i + 4, across(i)))
        .collect();
    let o = open(&Drawing::a4().auto(OWN).page(&own_picture(&points)));
    let upright = Around::of(&outline("frame", SIZE));
    for degrees in [90.0, 180.0] {
        let pose = (degrees, (false, false));
        for way in WAYS {
            let written = save(way, &put_in(&o, pose), &o).unwrap_or_else(|e| panic!("at {degrees}, {way:?}: refused: {e}"));
            let tags = points_in(&written.bytes);
            assert_eq!(tags.len(), 6, "at {degrees}, {way:?}: {tags:?}");
            for (i, tag) in (0..6).zip(&tags) {
                let want = around("frame", SIZE, pose).says(posed(pose, upright.at((across(i), 2.0))));
                assert_eq!(attr(tag, "draw:id"), Some((i + 4).to_string()), "at {degrees}, {way:?}: {tag}");
                assert!(near(said(tag), want, 2e-5), "at {degrees}, {way:?}: {tag}, {want:?} is wanted");
            }
        }
    }
}

/// **The other half stays**: a turn of an outline with a connector at a standard point is refused in words, since LibreOffice puts that point on the upright box and no attribute says
/// otherwise. A frame's standard points turn with it, and its turn is saved. An outline whose box is not known (one with an elliptical arc) is refused at its own point too.
#[test]
fn a_turn_of_an_outline_glued_at_a_standard_point_or_of_one_with_an_arc_is_still_refused_in_words() {
    let refused = |o: &Open, what: &str| {
        let doc = put_in(o, (30.0, (false, false)));
        match real(&doc, &o.bytes, &o.index) {
            Err(WriteError::Unsupported(words)) => assert!(words.contains(WORDS), "{what}: refused in other words: {words}"),
            other => panic!("{what}: not refused: {:?}", other.map(|w| w.edited)),
        }
    };
    for kind in ["polygon", "polyline", "path"] {
        refused(&open(&Drawing::a4().page(&format!("{}{}", shape(kind, POINT, None), connector("C", 0)))), kind);
    }
    let frame = open(&Drawing::a4().page(&format!("{}{}", shape("frame", POINT, None), connector("C", 0))));
    let turned = put_in(&frame, (30.0, (false, false)));
    assert!(real(&turned, &frame.bytes, &frame.index).is_ok_and(|w| w.edited), "a frame's standard points turn with it");
    let arc = shape("path", POINT, None).replace("C 0 0 4000 0 4000 2000", "A 2000 1500 0 0 1 4000 2000");
    refused(&open(&Drawing::a4().page(&format!("{arc}{}", connector("C", 5)))), "a path with an arc");
}

/// `n` glue points of ids 4 on of a polygon, with a connector to each, turned: the steps of the save and the attributes it writes.
fn cost(way: Way, n: u32) -> (u64, u64) {
    let points: String = (0..n)
        .map(|i| {
            let (x, y) = (f64::from(i % 9) - 4.0, f64::from(i / 9 % 9) - 4.0);
            format!(r#"<draw:glue-point draw:id="{}" svg:x="{x}cm" svg:y="{y}cm" draw:escape-direction="auto"/>"#, i + 4)
        })
        .collect();
    let connectors: String = (0..n).map(|i| connector(&format!("C{i}"), i + 4)).collect();
    let o = open(&Drawing::a4().page(&format!("{}{connectors}", shape("polygon", &points, None))));
    let written = save(way, &put_in(&o, (30.0, (false, false))), &o).unwrap_or_else(|e| panic!("{n} points, {way:?}: refused: {e}"));
    assert_eq!(points_in(&written.bytes).len(), n as usize, "an element for each point, {way:?}");
    (written.work.steps_used().saturating_add(written.work.order_steps), written.work.attributes_written)
}

/// **Counted**: 200 points with 200 connectors cost twice what 100 of each do, and not four times.
#[test]
fn the_cost_of_a_turned_outline_with_a_connector_on_every_glue_point_grows_with_their_number() {
    for way in WAYS {
        let (small, big) = (cost(way, 100), cost(way, 200));
        for (name, a, b) in [("steps", small.0, big.0), ("attributes", small.1, big.1)] {
            assert!(b as f64 <= 2.5 * a as f64 + 64.0, "{way:?}, {name}: {a} for 100 points, {b} for 200");
        }
    }
}
