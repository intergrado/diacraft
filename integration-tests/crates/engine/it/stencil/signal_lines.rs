//! The signal lines of the Instruments stencil draw the marks of their kind: each brings its line
//! pattern master, the stencil's PID master of its name, and draws with it.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Master, Owner, Resolver, RowKey, Shape, SheetRef};
use diacraft_engine::Session;
use diacraft_render::{Renderer, View};
use serde_json::json;

use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::draw::shapes::edit::{id_of, route};
use crate::run;
use crate::support::odg_build::{Dir, part_of};

/// The pattern flags of the pieces, each at its own size under the page's scale: copies on top of the line (48), bent to it (0) or placed and turned in its place (16).
const ON_TOP: u32 = 113;
const BENT: u32 = 65;
const TILED: u32 = 81;

/// Each signal line, the name of the line pattern master that holds its marks and that master's flags.
const LINES: [(&str, &str, u32); 19] = [
    ("pe-instruments.signal", "PID Signal", ON_TOP),
    ("pe-instruments.data", "PID Data", ON_TOP),
    ("pe-instruments.pneumatic", "PID Pneumatic", ON_TOP),
    ("pe-instruments.pneumatic-2", "PID Pneumatic 2", ON_TOP),
    ("pe-instruments.pneumatic-binary", "PID Pneumatic Binary", ON_TOP),
    ("pe-instruments.electric", "PID Electric", ON_TOP),
    ("pe-instruments.electric-2", "PID Electric 2", ON_TOP),
    ("pe-instruments.electric-3", "PID Electrical 3", BENT),
    ("pe-instruments.electric-binary", "PID Electric Binary", ON_TOP),
    ("pe-instruments.electric-binary-2", "PID Electrical Binary 2", BENT),
    ("pe-instruments.capillary-tube", "PID Capillary Tube", ON_TOP),
    ("pe-instruments.hydraulic", "PID Hydraulic", ON_TOP),
    ("pe-instruments.hydraulic-2", "PID Hydraulic 2", ON_TOP),
    ("pe-instruments.electromagnetic", "PID Electromagnetic", ON_TOP),
    ("pe-instruments.electromagnetic-2", "PID Electromagnetic 2", TILED),
    ("pe-instruments.heated-cooled", "PID Heated/cooled", BENT),
    ("pe-instruments.heat-trace", "PID Heat Trace", BENT),
    ("pe-instruments.mechanical", "PID Mechanical", ON_TOP),
    ("pe-instruments.mechanical-2", "PID Mechanical 2", BENT),
];

/// The lines whose kind is read along them, in the gaps of the line, and not across it: a long and two short dashes, dashes, dots.
const ALONG_ONLY: [&str; 3] = ["pe-instruments.signal", "pe-instruments.electric", "pe-instruments.electric-2"];

/// The pixels to an inch of the pictures.
const PPI: f64 = 200.0;

/// The ink of the page inside a band round the line laid level: `columns` wide, row 0 at the top, with the row the line runs along.
struct Band {
    columns: usize,
    line_row: usize,
    ink: Vec<bool>,
}

impl Band {
    /// From x 1.3 to 5.7 inches, 0.25 inches above and below y 6, of the drawing's first page. The page draws everything it holds.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a pixel coordinate of a page of a few thousand pixels, not negative"
    )]
    fn of(d: &Document, what: &str) -> Band {
        let view = View::fit_page(d, 1, PPI).unwrap();
        let picture = Renderer::new().render(d, 1, &view);
        assert!(picture.skipped.is_empty(), "{what}: {:?}", picture.skipped);
        let (width, height) = (picture.width as usize, f64::from(picture.height) / PPI);
        let px = |x: f64| (x * PPI).round() as usize;
        let (left, right) = (px(1.3), px(5.7));
        let (top, bottom) = (px(height - 6.25), px(height - 5.75));
        let ink = (top..bottom)
            .flat_map(|row| (left..right).map(move |column| row * width + column))
            .map(|at| {
                let rgba = &picture.rgba_premul[at * 4..at * 4 + 4];
                u32::from(rgba[0]) + u32::from(rgba[1]) + u32::from(rgba[2]) < 600 && rgba[3] > 128
            })
            .collect();
        Band { columns: right - left, line_row: px(height - 6.0) - top, ink }
    }

    fn rows_with_ink(&self) -> Vec<usize> {
        self.ink.chunks(self.columns).enumerate().filter(|(_, row)| row.iter().any(|on| *on)).map(|(at, _)| at).collect()
    }

    /// How far the ink reaches above and below the line, in pixels.
    fn reach(&self) -> (usize, usize) {
        let rows = self.rows_with_ink();
        let above = rows.first().map_or(0, |first| self.line_row.saturating_sub(*first));
        let below = rows.last().map_or(0, |last| last.saturating_sub(self.line_row));
        (above, below)
    }

    /// The share of the columns that hold no ink: a line with gaps has some.
    #[expect(clippy::cast_precision_loss, reason = "counts of a few hundred pixels")]
    fn gaps(&self) -> f64 {
        let empty = (0..self.columns).filter(|column| !self.ink.iter().skip(*column).step_by(self.columns).any(|on| *on)).count();
        empty as f64 / self.columns as f64
    }

    fn inked(&self) -> usize {
        self.ink.iter().filter(|on| **on).count()
    }

    fn differs(&self, other: &Band) -> usize {
        self.ink.iter().zip(&other.ink).filter(|(a, b)| a != b).count()
    }
}

fn blank() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    s
}

fn drop_line(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "stencil": "pe-instruments", "page": 1, "x": x, "y": y})))
}

/// Lays the line `id` level, from (1, 6) to (6, 6) inches.
fn lay_level(s: &mut Session, id: u32) {
    for (end, x) in [("begin", 1.0), ("end", 6.0)] {
        run(s, "connector.reconnect", json!({"id": id, "end": end, "target": {"x": x, "y": 6.0}}));
    }
}

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

fn only_shape(d: &Document) -> u32 {
    let shapes: Vec<u32> = d.page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(shapes.len(), 1, "one shape on the page: {shapes:?}");
    shapes[0]
}

/// The formula and the value the cell at `addr` of shape `id` of page 1 resolves to, its own or its master's.
fn resolved(d: &Document, id: u32, addr: &CellAddr) -> (Option<String>, Option<String>) {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let res = Resolver::new(d);
    let Some(found) = res.resolve(&SheetRef::Shape(at), addr) else { return (None, None) };
    let formula = found.formula.cell.and_then(|c| c.formula.text()).map(str::to_owned);
    let value = found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned());
    (formula, value)
}

/// The pin of the text of the line `id` is the middle of the line's frame, by its formulas, and the text runs level on the page. A route writes the angle that gives as a number.
#[track_caller]
fn assert_text_level_on_the_middle(s: &mut Session, id: u32, line: &str) {
    let pin = ["TxtPinX", "TxtPinY"].map(|name| resolved(doc(s), id, &CellAddr::direct(name)).0.unwrap_or_default());
    assert_eq!(pin, ["Width*0.5", "Height*0.5"].map(str::to_owned), "{line}: the pin of the text");
    let direction = run(s, "text.block", json!({"id": id}))["direction"].as_f64().unwrap();
    assert!(direction.abs() < 1.0e-9, "{line}: the text runs at {direction} degrees");
}

fn line_pattern(d: &Document, id: u32) -> (Option<String>, Option<String>) {
    resolved(d, id, &CellAddr::direct("LinePattern"))
}

/// The drawing's masters: universal name, `PatternFlags` and whether it is hidden.
fn masters(d: &Document) -> Vec<(String, Option<u32>, bool)> {
    d.masters.iter().map(|m| (m.name_u.as_deref().unwrap_or("").to_owned(), m.pattern_flags, m.raw.get("Hidden").is_some())).collect()
}

/// The picture of each line laid level, by its master's id.
fn level_pictures() -> Vec<(&'static str, Band)> {
    LINES
        .iter()
        .map(|(line, ..)| {
            let mut s = blank();
            let id = drop_line(&mut s, line, 3.0, 8.0);
            lay_level(&mut s, id);
            (*line, Band::of(doc(&s), line))
        })
        .collect()
}

#[test]
fn a_drop_of_a_signal_line_brings_its_piece_once_and_the_line_names_it() {
    for (line, piece, flags) in LINES {
        let mut s = blank();
        let id = drop_line(&mut s, line, 3.0, 8.0);
        let held = masters(doc(&s));
        assert_eq!(held.len(), 2, "{line}: the line's master and its piece: {held:?}");
        assert!(held.contains(&(piece.to_owned(), Some(flags), false)), "{line}: a line pattern that is not hidden: {held:?}");
        assert_eq!(line_pattern(doc(&s), id), (Some(format!("USE(\"{piece}\")")), Some("254".to_owned())), "{line}");

        // Hide Tag turns the tag off and leaves the text on the line's middle, level. A dropped routed line, a pipeline too, holds its `TxtAngle` as a number of its own.
        let tag = CellAddr::in_row("User", None, RowKey::name("PEHideTag"), "Value");
        assert_text_level_on_the_middle(&mut s, id, line);
        run(&mut s, "shape.run_action", json!({"id": id, "row": "Row_1"}));
        assert_eq!(resolved(doc(&s), id, &tag).1.as_deref(), Some("1"), "{line}: Hide Tag");
        assert_text_level_on_the_middle(&mut s, id, line);
        run(&mut s, "edit.undo", json!({}));

        drop_line(&mut s, line, 3.0, 5.0);
        assert_eq!(masters(doc(&s)).len(), 2, "{line}: a second drop adds no master");
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(masters(doc(&s)), Vec::new(), "{line}: undo takes the line's master and its piece away");
    }
}

#[test]
fn each_line_draws_its_marks_across_or_along_it_and_no_two_of_the_nineteen_draw_alike() {
    // 2.5 mm at 200 pixels to the inch, less a pixel and a half for the edges.
    let across = 18;
    let pictures = level_pictures();
    for (line, band) in &pictures {
        let (above, below) = band.reach();
        if ALONG_ONLY.contains(line) {
            assert!(above <= 3 && below <= 3, "{line}: a line of dashes is as thick as a line: {above} above, {below} below");
            assert!(band.gaps() > 0.08, "{line}: the line has gaps: {}", band.gaps());
        } else {
            assert!(above + below >= across, "{line}: marks across the line, {above} above and {below} below");
        }
    }
    let of = |wanted: &str| &pictures.iter().find(|(line, _)| *line == format!("pe-instruments.{wanted}")).unwrap().1;
    let one_side = |wanted: &str, up: bool| {
        let (above, below) = of(wanted).reach();
        let (far, near) = if up { (above, below) } else { (below, above) };
        assert!(far >= across && near <= 4, "{wanted}: {above} above and {below} below, up {up}");
    };
    one_side("hydraulic", true);
    one_side("hydraulic-2", false);
    one_side("heated-cooled", false);
    one_side("heat-trace", false);
    let (data, mechanical) = (of("data").inked(), of("mechanical").inked());
    assert!(mechanical > data + 100, "Mechanical has filled dots where Data has open circles: {mechanical} and {data} inked pixels");
    for (at, (line, band)) in pictures.iter().enumerate() {
        for (other, against) in pictures.iter().skip(at + 1) {
            assert!(band.differs(against) > 60, "{line} and {other} draw alike: {} pixels differ", band.differs(against));
        }
    }
}

#[test]
fn the_marks_follow_a_line_glued_between_two_instruments_round_a_corner() {
    let mut s = blank();
    let bubble = |s: &mut Session, x: f64, y: f64| {
        let params = json!({"master": "pe-instruments.indicator", "stencil": "pe-instruments", "page": 1, "x": x, "y": y});
        id_of(&run(s, "shape.drop", params))
    };
    let (from, to) = (bubble(&mut s, 2.0, 8.0), bubble(&mut s, 6.0, 4.0));
    let line = drop_line(&mut s, "pe-instruments.pneumatic", 4.0, 2.0);
    for (end, shape) in [("begin", from), ("end", to)] {
        run(&mut s, "connector.reconnect", json!({"id": line, "end": end, "target": {"id": shape}}));
    }
    let d = doc(&s);
    let path = route(d, line);
    let legs: Vec<((f64, f64), (f64, f64))> =
        path.windows(2).map(|leg| (leg[0], leg[1])).filter(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1) > 1.0).collect();
    assert!(legs.iter().any(|(a, b)| (a.1 - b.1).abs() < 1.0e-6), "a level leg: {path:?}");
    assert!(legs.iter().any(|(a, b)| (a.0 - b.0).abs() < 1.0e-6), "an upright leg: {path:?}");

    let view = View::fit_page(d, 1, PPI).unwrap();
    let picture = Renderer::new().render(d, 1, &view);
    assert!(picture.skipped.is_empty(), "{:?}", picture.skipped);
    let height = f64::from(picture.height) / PPI;
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a pixel of the page, not negative")]
    let dark = |x: f64, y: f64| {
        let at = (((height - y) * PPI) as usize * picture.width as usize + (x * PPI) as usize) * 4;
        picture.rgba_premul.get(at..at + 3).is_some_and(|rgb| rgb.iter().map(|v| u32::from(*v)).sum::<u32>() < 600)
    };
    // The marks reach 0.049 inches from the line: look 0.03 to 0.06 from it, over 0.7 inches about each leg's middle, and find none farther out.
    for (a, b) in legs {
        let middle = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        let level = (a.1 - b.1).abs() < 1.0e-6;
        let seen = |near: f64, far: f64| {
            (0..140).any(|step| {
                let along = f64::from(step) * 0.005 - 0.35;
                [-1.0, 1.0].iter().any(|side| {
                    (0..7).any(|at| {
                        let off = side * (near + (far - near) * f64::from(at) / 6.0);
                        if level { dark(middle.0 + along, middle.1 + off) } else { dark(middle.0 + off, middle.1 + along) }
                    })
                })
            })
        };
        assert!(seen(0.03, 0.045), "marks across the leg {a:?} to {b:?}");
        assert!(!seen(0.08, 0.14), "nothing far from the leg {a:?} to {b:?}");
    }
}

#[test]
fn vsdx_diacraft_and_odg_keep_the_line_pattern_and_its_master() {
    let mut s = blank();
    let id = drop_line(&mut s, "pe-instruments.pneumatic", 3.0, 8.0);
    lay_level(&mut s, id);
    let shown = Band::of(doc(&s), "as drawn");
    let dir = Dir::new();
    for name in ["signals.vsdx", "signals.diacraft", "signals.odg"] {
        let path = dir.path(name);
        let answer = run(&mut s, "file.save_as", json!({"path": path}));
        if name.ends_with(".odg") {
            // Another program is told that it sees a solid line, and the file's stroke is solid.
            let said = answer["warnings"].to_string();
            assert!(said.contains("solid line"), "{said}");
            let content = part_of(&std::fs::read(&path).unwrap(), "content.xml");
            assert!(content.contains("draw:stroke=\"solid\""), "{content}");
        }
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": path}));
        let d = doc(&back);
        let shape = only_shape(d);
        assert_eq!(line_pattern(d, shape), (Some("USE(\"PID Pneumatic\")".to_owned()), Some("254".to_owned())), "{name}");
        assert!(masters(d).contains(&("PID Pneumatic".to_owned(), Some(ON_TOP), false)), "{name}: {:?}", masters(d));
        let again = Band::of(d, name);
        assert!(again.differs(&shown) * 20 < shown.inked(), "{name}: the same marks: {} of {} differ", again.differs(&shown), shown.inked());
    }
}

#[test]
fn a_drawing_with_another_master_of_the_pieces_name_draws_the_line_with_the_piece_it_brought() {
    let mut s = blank();
    // A master of another program that has the piece's name and is no line pattern.
    s.edit("test: a master of another program", |d| {
        let mut other =
            Master { id: 1, name: Some("PID Pneumatic".into()), name_u: Some("PID Pneumatic".into()), pattern_flags: Some(0), ..Master::default() };
        other.shapes.push(Arc::new(Shape::new(1)));
        d.add_master(other).unwrap();
        Ok(())
    })
    .unwrap();
    let id = drop_line(&mut s, "pe-instruments.pneumatic", 3.0, 8.0);
    lay_level(&mut s, id);
    let d = doc(&s);
    let brought: Vec<_> = d.masters.iter().filter(|m| m.name_u.as_deref() == Some("PID Pneumatic.1") && m.pattern_flags == Some(ON_TOP)).collect();
    assert_eq!(brought.len(), 1, "the piece is brought beside the other under a free name: {:?}", masters(d));
    let formula = "USE(\"PID Pneumatic.1\")".to_owned();
    assert_eq!(line_pattern(d, id), (Some(formula.clone()), Some("254".to_owned())), "the line names the piece it brought");
    assert!(masters(d).contains(&("PID Pneumatic".to_owned(), Some(0), false)), "the other master stays as it was: {:?}", masters(d));
    let (above, below) = Band::of(d, "clash").reach();
    assert!(above + below >= 18, "the line draws its marks: {above} above and {below} below");

    let dir = Dir::new();
    let path = dir.path("clash.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": path}));
    let shape = only_shape(doc(&back));
    assert_eq!(line_pattern(doc(&back), shape).0, Some(formula), "the file keeps it");
    let (above, below) = Band::of(doc(&back), "clash read again").reach();
    assert!(above + below >= 18, "and draws it: {above} above and {below} below");
}

#[test]
fn a_signal_line_pasted_into_another_drawing_brings_its_piece_along() {
    let mut s = blank();
    let id = drop_line(&mut s, "pe-instruments.hydraulic", 3.0, 8.0);
    run(&mut s, "edit.copy", json!({"ids": [id]}));
    let bytes = fragment_of(&s);
    let mut other = blank();
    let answer = paste_from(&mut other, &bytes);
    let pasted = u32::try_from(answer["ids"][0].as_u64().unwrap()).unwrap();
    assert_eq!(line_pattern(doc(&other), pasted), (Some("USE(\"PID Hydraulic\")".to_owned()), Some("254".to_owned())));
    assert!(masters(doc(&other)).contains(&("PID Hydraulic".to_owned(), Some(ON_TOP), false)), "{:?}", masters(doc(&other)));
}

/// The pixel of `d`'s first page at a place in inches, as red, green and blue.
pub(crate) fn pixels(d: &Document) -> impl Fn(f64, f64) -> [u8; 3] {
    let view = View::fit_page(d, 1, PPI).unwrap();
    let picture = Renderer::new().render(d, 1, &view);
    assert!(picture.skipped.is_empty(), "{:?}", picture.skipped);
    let height = f64::from(picture.height) / PPI;
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a pixel of the page, not negative")]
    move |x: f64, y: f64| {
        let at = (((height - y) * PPI).round() as usize * picture.width as usize + (x * PPI).round() as usize) * 4;
        picture.rgba_premul[at..at + 3].try_into().unwrap()
    }
}

/// Lays the line `id` level and gives it a colour and 1.5 points.
fn red_line(s: &mut Session, id: u32) {
    lay_level(s, id);
    run(s, "shape.format", json!({"ids": [id], "line": "#C00000", "weight": 1.5}));
}

#[test]
fn the_marks_take_the_lines_colour_and_a_data_circle_is_white_inside() {
    // 5 inches hold ten pieces of half an inch, each with its circle in the middle: at 1.25, 1.75 and so on.
    for (line, inside) in [("pe-instruments.data", [255, 255, 255]), ("pe-instruments.mechanical", [0xC0, 0, 0])] {
        let mut s = blank();
        let id = drop_line(&mut s, line, 3.0, 8.0);
        red_line(&mut s, id);
        let at = pixels(doc(&s));
        for piece in 0..10 {
            let middle = 1.25 + 0.5 * f64::from(piece);
            assert_eq!(at(middle, 6.0), inside, "{line}: the middle of circle {piece}");
            assert_eq!(at(middle, 6.0 + 0.0492), [0xC0, 0, 0], "{line}: the ring of circle {piece}");
            assert_eq!(at(middle + 0.25, 6.0), [0xC0, 0, 0], "{line}: the line between two circles");
        }
    }
}

#[test]
fn a_line_of_dashes_that_its_copies_do_not_fill_has_no_marks_but_its_dashes() {
    // 5.2 inches hold ten pieces of half an inch, 0.52 inches apart: the line shows for 0.02 inches between two copies and for half of that at each end.
    let dashes =
        [("pe-instruments.signal", 3), ("pe-instruments.electric", 2), ("pe-instruments.electric-2", 4), ("pe-instruments.electric-binary", 2)];
    for (line, of_a_piece) in dashes {
        let mut s = blank();
        let id = drop_line(&mut s, line, 3.0, 8.0);
        for (end, x) in [("begin", 1.0), ("end", 6.2)] {
            run(&mut s, "connector.reconnect", json!({"id": id, "end": end, "target": {"x": x, "y": 6.0}}));
        }
        run(&mut s, "shape.format", json!({"ids": [id], "line": "#000000", "weight": 1.0}));
        let at = pixels(doc(&s));
        let row: Vec<bool> = (0..1100).map(|step| at(0.9 + f64::from(step) / PPI, 6.0)[0] < 128).collect();
        let runs: Vec<usize> = row.chunk_by(|a, b| a == b).filter(|run| run[0]).map(<[bool]>::len).collect();
        assert_eq!(runs.len(), 10 * of_a_piece + 1, "{line}: the dashes of ten pieces, the last one half at the start and half at the end: {runs:?}");
        assert!(runs[0].abs_diff(runs[runs.len() - 1]) <= 2, "{line}: it ends as it begins: {runs:?}");
    }
}

#[test]
fn a_theme_gives_its_colour_to_a_signal_line_with_its_marks() {
    let mut s = blank();
    let id = drop_line(&mut s, "pe-instruments.pneumatic-2", 3.0, 8.0);
    lay_level(&mut s, id);
    run(&mut s, "shape.format", json!({"ids": [id], "weight": 1.5}));
    let before = pixels(doc(&s))(1.5, 6.0);
    run(&mut s, "theme.apply", json!({"theme": "plumline", "variant": 1}));
    let at = pixels(doc(&s));
    // The one mark of the first piece leans through the middle of it; 0.03 inches above the line it stands 0.0144 inches right of it.
    let (line, mark) = (at(1.5, 6.0), at(1.2644, 6.03));
    assert_ne!(line, before, "the control: the theme colours the line");
    assert_eq!(mark, line, "the mark has the line's colour");
}

#[test]
fn a_drawio_file_has_the_dashes_of_a_line_of_dashes_and_a_plain_line_for_any_other_kind() {
    let dir = Dir::new();
    let path = dir.path("signals.drawio");
    for (line, piece, _) in LINES {
        let mut s = blank();
        let id = drop_line(&mut s, line, 3.0, 8.0);
        lay_level(&mut s, id);
        run(&mut s, "shape.format", json!({"ids": [id], "weight": 1.0}));
        run(&mut s, "file.save_as", json!({"path": path}));
        let xml = String::from_utf8(std::fs::read(&path).unwrap()).unwrap();
        let pattern = xml.split_once("dashPattern=").map(|(_, rest)| rest.split([';', '"']).next().unwrap().to_owned());
        // A piece is half an inch long, 36 points: 36 times the weight.
        let expected = match piece {
            "PID Signal" => Some("14.4 4.32 4.32 4.32 4.32 4.32"),
            "PID Electric" => Some("11.34 6.66 11.34 6.66"),
            "PID Electric 2" => Some("2.88 6.12 2.88 6.12 2.88 6.12 2.88 6.12"),
            _ => None,
        };
        assert_eq!(pattern.as_deref(), expected, "{line}: {xml}");
        assert_eq!(xml.contains("dashed=1"), expected.is_some(), "{line}: {xml}");
    }
}
