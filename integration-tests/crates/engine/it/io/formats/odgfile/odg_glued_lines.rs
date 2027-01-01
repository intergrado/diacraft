//! **A `draw:line` of a file whose end a person glues to a shape is saved as the connector it then is**: the element
//! becomes a `draw:connector` of the type `line` in its place, with the ends, the look, the words and everything else that the line had. ODF gives a `draw:line` no attribute to name a shape in.
//!
//! The steps are a person's, through the commands. Each save is checked by the session (the file is read back and held against the drawing), the file is opened again and drawn, and it is opened
//! without DiaCraft's data, as another program has it.

mod law;
mod other_ways;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::group::group::pose;
use crate::io::formats::odgfile::odg_connector_glue::{P, attr, points_of};
use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, refused, save, save_loose};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{DRAWING, Dir, Drawing, content_of, id_of, open_bytes_in, open_drawing, package, part_of, rect, without_ours};

/// A line end of the common styles, and the dash of the lines.
const ENDS: &str = r#"<draw:marker draw:name="Arrow" svg:viewBox="0 0 20 30" svg:d="M10 0l-10 30h20z"/><draw:stroke-dash draw:name="Dash" draw:style="rect" draw:dots1="1" draw:dots1-length="0.3cm" draw:distance="0.15cm"/>"#;

/// The look of the line: a dash, a width, a colour, an arrowhead at its end and red words.
const LOOK: &str = r##"<style:style style:name="ln" style:family="graphic"><style:graphic-properties draw:fill="none" draw:stroke="dash" draw:stroke-dash="Dash" svg:stroke-width="0.08cm" svg:stroke-color="#008040" draw:marker-end="Arrow" draw:marker-end-width="0.35cm"/><style:text-properties fo:color="#c00000" fo:font-size="11pt"/></style:style>"##;

/// Where the line of [`scene`] is, in centimetres from the page's top left.
const PLACE: (f64, f64, f64, f64) = (2.0, 12.0, 7.5, 9.0);

/// What the line of [`scene`] holds: a title, a description, an event and words.
const INSIDE: &str = r#"<svg:title>Way</svg:title><svg:desc>From here to there</svg:desc><office:event-listeners><script:event-listener script:language="ooo:script" script:event-name="dom:click" xlink:href="x"/></office:event-listeners><text:p>seven</text:p>"#;

/// A change a person makes, and what it is called.
type Change = (&'static str, fn(&mut Session));

/// The four lengths of a line from (`x1`, `y1`) to (`x2`, `y2`) centimetres.
fn ends((x1, y1, x2, y2): (f64, f64, f64, f64)) -> String {
    format!(r#"svg:x1="{x1}cm" svg:y1="{y1}cm" svg:x2="{x2}cm" svg:y2="{y2}cm""#)
}

/// A line called `l` of the look of [`LOOK`] with the attributes and the content given, verbatim.
fn line(attributes: &str, inside: &str) -> String {
    format!(r#"<draw:line draw:style-name="ln" draw:text-style-name="P1" draw:layer="layout" draw:name="l" {attributes}>{inside}</draw:line>"#)
}

/// A drawing whose page holds the shape A, `middle`, and the shape B.
fn page_of(middle: &str) -> Drawing {
    let (a, b) = (rect("A", (10.0, 4.0, 4.0, 2.0), "a"), rect("B", (3.0, 17.0, 3.0, 3.0), "b"));
    let mut drawing = Drawing::new().common(ENDS);
    drawing.auto.push_str(LOOK);
    drawing.page(&format!("{a}{middle}{b}"))
}

/// The line with an id, a mark of another program and everything that a line can hold.
fn scene() -> Drawing {
    page_of(&line(&format!(r#"xml:id="way" draw:id="way" ext:mark="kept" {}"#, ends(PLACE)), INSIDE))
}

/// Glues or lets go one end of the shape `name`: `target` is what `connector.reconnect` takes.
fn reconnect(s: &mut Session, name: &str, end: &str, target: Value) {
    let id = deep(s.document().unwrap(), name).0;
    run(s, "connector.reconnect", json!({ "id": id, "end": end, "target": target }));
}

/// Glues the end `end` of the line `l` to the shape `to`, at the point `point` or to the whole of it.
fn glue(s: &mut Session, end: &str, to: &str, point: Option<u32>) {
    let id = deep(s.document().unwrap(), to).0;
    reconnect(s, "l", end, point.map_or_else(|| json!({ "id": id }), |point| json!({ "id": id, "point": point })));
}

/// Every shape under `shapes`, at any depth.
fn every<'a>(shapes: &mut dyn Iterator<Item = &'a diacraft_doc::Shape>) -> Vec<&'a diacraft_doc::Shape> {
    let mut out = Vec::new();
    for shape in shapes {
        out.push(shape);
        out.extend(every(&mut shape.children.iter().map(|child| &**child)));
    }
    out
}

/// The `ID` of the shape called `name` at any depth of any page, and the page's.
fn deep(d: &Document, name: &str) -> (u32, u32) {
    let found = d.pages.iter().find_map(|page| {
        let shapes = every(&mut page.shapes.iter().map(|shape| &**shape));
        shapes.iter().find(|shape| shape.name_u.as_deref() == Some(name)).map(|shape| (shape.id, page.id))
    });
    found.unwrap_or_else(|| panic!("no shape {name}"))
}

/// The element of the line called `name` in `content`: its tag, its start tag and all of it.
fn element_of<'a>(content: &'a str, name: &str) -> (&'a str, &'a str, &'a str) {
    let at = content.find(&format!("draw:name=\"{name}\"")).unwrap_or_else(|| panic!("no element {name}: {content}"));
    let open = content[..at].rfind('<').unwrap();
    let tag = content[open + 1..].split([' ', '>', '/']).next().unwrap();
    let start = &content[open..open + content[open..].find('>').unwrap() + 1];
    let close = format!("</{tag}>");
    let whole = if start.ends_with("/>") { start } else { &content[open..open + content[open..].find(&close).unwrap() + close.len()] };
    (tag, start, whole)
}

/// `element` without the attributes `names`, each with the space before it.
fn without(element: &str, names: &[&str]) -> String {
    let mut out = element.to_owned();
    for name in names {
        while let Some(at) = out.find(&format!(" {name}=\"")) {
            let value = at + name.len() + 3;
            let end = value + out[value..].find('"').unwrap() + 1;
            out.replace_range(at..end, "");
        }
    }
    out
}

/// What each end of the line `name` is glued to: the target's name and the part, the begin first.
fn glued_to(d: &Document, name: &str) -> [Option<(String, u32)>; 2] {
    let (id, page) = deep(d, name);
    let page = d.pages.iter().find(|p| p.id == page).unwrap();
    let shapes = every(&mut page.shapes.iter().map(|shape| &**shape));
    let named = |id: u32| {
        shapes.iter().find(|shape| shape.id == id).and_then(|shape| shape.name_u.as_deref()).map_or_else(|| format!("#{id}"), str::to_owned)
    };
    ["Begin", "End"].map(|end| {
        let of = |c: &&diacraft_doc::Connect| c.from_sheet == id && c.from_cell.as_deref().is_some_and(|cell| cell.starts_with(end));
        page.connects.iter().find(of).map(|c| (named(c.to_sheet), c.to_part.unwrap_or(0)))
    })
}

/// The ends of the line `name` on its page: what its cells say, through every group round it.
fn ends_of(s: &Session, name: &str) -> [P; 2] {
    let d = s.document().unwrap();
    let (id, page) = deep(d, name);
    let place = d.find_shape(Owner::Page(page), id).unwrap();
    let number = |cell: String| {
        let found = Resolver::new(d).resolve(&SheetRef::Shape(place.clone()), &CellAddr::direct(&cell));
        found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap_or_else(|| panic!("{name} has no {cell}"))
    };
    ["Begin", "End"].map(|end| {
        let of_the_cells = (number(format!("{end}X")), number(format!("{end}Y")));
        (1..place.path.len()).rev().fold(of_the_cells, |p, depth| {
            let group = ShapeRef { owner: place.owner, path: place.path[..depth].to_vec() };
            pose(d, &group).up(p)
        })
    })
}

fn near(what: &str, a: P, b: P, within: f64) -> Result<(), String> {
    if (a.0 - b.0).hypot(a.1 - b.1) <= within { Ok(()) } else { Err(format!("{what}: {a:?} for {b:?}")) }
}

/// The first page that is no background, as it is exported.
pub(super) fn exported(dir: &Dir, s: &mut Session) -> String {
    run(s, "file.export", json!({ "path": dir.path("page.svg") }));
    String::from_utf8(dir.read("page.svg")).unwrap()
}

/// The lines of the export `picture` that draw something or name a shape: a save gives a group that had no name one, and the export puts a named group between two bare marks of its own, which draw nothing.
fn without_names_of_groups(picture: &str) -> String {
    let says = |line: &&str| !matches!(*line, "<g>" | "</g>") && !line.starts_with("<title>Group_");
    picture.lines().filter(says).map(|line| format!("{line}\n")).collect()
}

/// Whether two exports draw the same picture: the same marks with numbers that differ by less than `within` drawing units.
pub(super) fn same_picture(a: &str, b: &str, within: f64) -> Result<(), String> {
    let cut = |text: &str| -> Vec<String> {
        let number = |c: char| c.is_ascii_digit() || matches!(c, '.' | '-');
        let mut out: Vec<String> = Vec::new();
        let mut was = None;
        for c in text.chars() {
            if was == Some(number(c)) {
                out.last_mut().unwrap().push(c);
            } else {
                out.push(c.to_string());
            }
            was = Some(number(c));
        }
        out
    };
    let (a, b) = (cut(&without_names_of_groups(a)), cut(&without_names_of_groups(b)));
    let same = |x: &str, y: &str| x == y || x.parse::<f64>().ok().zip(y.parse::<f64>().ok()).is_some_and(|(x, y)| (x - y).abs() <= within);
    match a.iter().zip(&b).position(|(x, y)| !same(x, y)) {
        None if a.len() == b.len() => Ok(()),
        at => {
            let at = at.unwrap_or(a.len().min(b.len()));
            let near = |list: &[String]| list.iter().skip(at.saturating_sub(40)).take(60).cloned().collect::<String>();
            Err(format!("the picture differs: {}\n  for {}", near(&b), near(&a)))
        }
    }
}

/// What a saved file must hold of the glued line `l`: it opens again with the glue and the ends of the session, it draws the same picture, a program that knows nothing of DiaCraft has the line at the
/// same place glued to the same shapes, and the line follows a shape that moves.
fn holds(dir: &Dir, s: &mut Session, file: &str) -> Result<(), String> {
    let bytes = dir.read(file);
    let (want, at) = (glued_to(s.document().unwrap(), "l"), ends_of(s, "l"));
    let mut again = opened(&dir.path(file));
    if glued_to(again.document().unwrap(), "l") != want {
        return Err(format!("opened again it is glued to {:?} for {want:?}", glued_to(again.document().unwrap(), "l")));
    }
    for (now, was) in ends_of(&again, "l").into_iter().zip(at) {
        near("an end opened again", now, was, 1e-6)?;
    }
    same_picture(&exported(dir, s), &exported(dir, &mut again), 0.02)?;
    let other_dir = Dir::new();
    let plain = if file.ends_with(".fodg") { return follows(&mut again, &want) } else { without_ours(&bytes) };
    let other = open_bytes_in(&other_dir, "plain.odg", &plain);
    for (now, was) in ends_of(&other, "l").into_iter().zip(at) {
        near("an end without DiaCraft's data", now, was, 1.5e-3)?;
    }
    let names = |glue: &[Option<(String, u32)>; 2]| glue.clone().map(|end| end.map(|(name, _)| name));
    if names(&glued_to(other.document().unwrap(), "l")) != names(&want) {
        return Err(format!("without DiaCraft's data it is glued to {:?} for {want:?}", glued_to(other.document().unwrap(), "l")));
    }
    follows(&mut again, &want)
}

/// Whether the ends of `l` that are glued follow the shapes they are glued to.
fn follows(s: &mut Session, glue: &[Option<(String, u32)>; 2]) -> Result<(), String> {
    for (at, end) in glue.iter().enumerate() {
        let Some((name, part)) = end else { continue };
        let was = ends_of(s, "l")[at];
        let (id, page) = deep(s.document().unwrap(), name);
        run(s, "shape.move", json!({ "ids": [id], "dx": 0.25, "dy": 0.5, "page": page }));
        let now = ends_of(s, "l")[at];
        // (An end glued to the whole of a shape may go to another side of it.)
        if *part >= 100 {
            near(&format!("the end {at} after {name} moved"), now, (was.0 + 0.25, was.1 + 0.5), 1e-6)?;
        } else if now == was {
            return Err(format!("the end {at} stands still after {name} moved"));
        }
    }
    Ok(())
}

#[track_caller]
fn assert_holds(dir: &Dir, s: &mut Session, what: &str) {
    holds(dir, s, "a.odg").unwrap_or_else(|why| panic!("{what}: {why}\n{}", content_of(&dir.read("a.odg"))));
}

/// The line is a connector in its place, and nothing else of its element or of the page changed.
#[test]
fn a_line_dragged_onto_a_shape_is_saved_as_a_straight_connector_that_keeps_all_it_had() {
    for (point, id) in [(Some(1), "3"), (Some(2), "2"), (None, "")] {
        let dir = Dir::new();
        let drawing = scene();
        let mut s = open_drawing(&dir, &drawing);
        let before = drawing.content_xml();
        glue(&mut s, "end", "A", point);
        save(&mut s);
        let after = content_of(&dir.read("a.odg"));
        let ((_, _, was), (tag, start, now)) = (element_of(&before, "l"), element_of(&after, "l"));
        assert_eq!(tag, "draw:connector", "{after}");
        assert_eq!(attr(start, "draw:type").as_deref(), Some("line"), "{start}");
        assert_eq!(attr(start, "draw:end-shape"), attr(element_of(&after, "A").1, "draw:id"), "{start}");
        assert_eq!(attr(start, "draw:end-glue-point").unwrap_or_default(), id, "{start}");
        assert_eq!(attr(start, "draw:start-shape"), None, "{start}");
        let written = ["draw:type", "draw:end-shape", "draw:end-glue-point", "svg:d", "svg:viewBox", "svg:x2", "svg:y2", "draw:style-name"];
        let kept = without(was, &written).replace("draw:line", "draw:connector");
        assert_eq!(without(now, &written), kept, "nothing else of the element changed");
        assert_eq!(element_of(&after, "B").2, element_of(&before, "B").2, "nor of another shape");
        assert!(after.find("draw:name=\"A\"") < after.find("draw:name=\"l\"") && after.find("draw:name=\"l\"") < after.find("draw:name=\"B\""));
        assert_holds(&dir, &mut s, &format!("the point {point:?}"));
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}

/// Either end and both, on a line of every direction, whole lengths and lengths that no decimal ends.
#[test]
fn a_line_of_any_direction_is_glued_at_its_begin_its_end_or_both() {
    let places = [
        (2.0, 12.0, 7.5, 9.0),
        (16.0, 12.0, 5.0, 12.0),
        (9.0, 15.0, 9.0, 8.0),
        (9.0, 8.0, 9.0, 15.0),
        (1.0 / 3.0, 7.7, 11.0 / 7.0, 13.37),
        (6.0, 6.0, 6.0, 6.0),
    ];
    let mut misses = Vec::new();
    for place in places {
        for glued in ["begin", "end", "both"] {
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &page_of(&line(&ends(place), "<text:p>seven words that stand along the line of it</text:p>")));
            if glued != "end" {
                glue(&mut s, "begin", "B", Some(0));
            }
            if glued != "begin" {
                glue(&mut s, "end", "A", Some(3));
            }
            let saved = save_loose(&mut s);
            let clean = saved["checked"]["classes"].as_array().is_some_and(Vec::is_empty);
            let found = if clean { holds(&dir, &mut s, "a.odg") } else { Err(crate::io::formats::odgfile::odg_file::found_by_the_check(&s, &saved)) };
            if let Err(why) = found {
                misses.push(format!("{place:?}, {glued}: {why}"));
            }
        }
    }
    assert!(misses.is_empty(), "{} misses:\n{}", misses.len(), misses.join("\n"));
}

/// The glue taken off again before the save: the element is the `draw:line` that the file had.
#[test]
fn a_line_let_go_before_the_save_stays_the_line_it_was() {
    let dir = Dir::new();
    let drawing = scene();
    let mut s = open_drawing(&dir, &drawing);
    let bytes = dir.read("a.odg");
    glue(&mut s, "end", "A", Some(1));
    run(&mut s, "edit.undo", json!({}));
    save(&mut s);
    assert_eq!(dir.read("a.odg"), bytes, "undone, every byte of the file stays");
    let end = ends_of(&s, "l")[1];
    glue(&mut s, "end", "A", Some(1));
    reconnect(&mut s, "l", "end", json!({ "x": end.0, "y": end.1 }));
    save(&mut s);
    let after = content_of(&dir.read("a.odg"));
    assert_eq!(element_of(&after, "l").2, element_of(&drawing.content_xml(), "l").2, "let go where it was, the line has its bytes");
}

/// The glue taken off after a save: the connector stays one, with free ends, and the line's look.
#[test]
fn a_line_let_go_after_the_save_is_a_connector_with_free_ends() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &scene());
    glue(&mut s, "end", "A", Some(1));
    glue(&mut s, "begin", "B", None);
    save(&mut s);
    for session in ["the one that saved", "one that opened the file"] {
        if session == "one that opened the file" {
            s = opened(&dir.path("a.odg"));
            glue(&mut s, "end", "A", Some(1));
            glue(&mut s, "begin", "B", None);
            save(&mut s);
        }
        reconnect(&mut s, "l", "end", json!({ "x": 2.0, "y": 3.0 }));
        reconnect(&mut s, "l", "begin", json!({ "x": 4.0, "y": 5.5 }));
        save(&mut s);
        let after = content_of(&dir.read("a.odg"));
        let (tag, start, _) = element_of(&after, "l");
        assert_eq!((tag, attr(start, "draw:type").as_deref()), ("draw:connector", Some("line")), "{session}");
        assert_eq!(
            (attr(start, "draw:end-shape"), attr(start, "draw:start-shape"), attr(start, "draw:end-glue-point")),
            (None, None, None),
            "{session}"
        );
        assert_holds(&dir, &mut s, session);
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}

/// Undo over the save takes the glue off a file that has a connector now, and redo puts it on again.
#[test]
fn undo_and_redo_over_the_save_are_saved() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &scene());
    let was = ends_of(&s, "l");
    glue(&mut s, "end", "A", Some(1));
    save(&mut s);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(ends_of(&s, "l"), was);
    save(&mut s);
    assert_holds(&dir, &mut s, "undone");
    assert_eq!(glued_to(opened(&dir.path("a.odg")).document().unwrap(), "l"), [None, None]);
    run(&mut s, "edit.redo", json!({}));
    save(&mut s);
    assert_holds(&dir, &mut s, "done again");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// The shape it is glued to is deleted, before the save or after it, in the session that saved or another. The line stays with a free end, also where the connectors are to go: a line is no connector, and
/// the connector that the file has of it has words of its own.
#[test]
fn the_shape_the_line_is_glued_to_is_deleted() {
    for when in ["before the save", "after the save", "opened again"] {
        for connectors in [false, true] {
            let what = format!("{when}, connectors {connectors}");
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &scene());
            glue(&mut s, "end", "A", Some(1));
            if when != "before the save" {
                save(&mut s);
            }
            if when == "opened again" {
                s = opened(&dir.path("a.odg"));
            }
            let shape = deep(s.document().unwrap(), "A").0;
            run(&mut s, "shape.delete", json!({ "ids": [shape], "connectors": connectors }));
            save(&mut s);
            let content = content_of(&dir.read("a.odg"));
            assert!(!content.contains("draw:name=\"A\""), "{what}");
            let (tag, start, _) = element_of(&content, "l");
            assert_eq!(tag, if when == "before the save" { "draw:line" } else { "draw:connector" }, "{what}");
            assert_eq!(attr(start, "draw:end-shape"), None, "{what}");
            assert_eq!(glued_to(s.document().unwrap(), "l"), [None, None], "{what}");
            assert_holds(&dir, &mut s, &what);
            assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
        }
    }
}

/// The glued line itself is deleted, before the save or after it.
#[test]
fn the_glued_line_is_deleted() {
    for when in ["before the save", "after the save", "opened again"] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &scene());
        glue(&mut s, "end", "A", Some(1));
        if when != "before the save" {
            save(&mut s);
        }
        if when == "opened again" {
            s = opened(&dir.path("a.odg"));
        }
        let id = deep(s.document().unwrap(), "l").0;
        run(&mut s, "shape.delete", json!({ "ids": [id] }));
        save(&mut s);
        let content = content_of(&dir.read("a.odg"));
        assert!(!content.contains("draw:name=\"l\""), "{when}");
        assert!(content.contains("draw:name=\"A\"") && content.contains("draw:name=\"B\""), "{when}");
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}

/// The line and its shape copied, before the save and after it: the copy is a connector glued to the copy of the shape.
#[test]
fn a_copy_of_the_line_and_its_shape_is_glued_to_the_copy() {
    for saved_first in [false, true] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &scene());
        glue(&mut s, "end", "A", Some(1));
        if saved_first {
            save(&mut s);
        }
        let ids = [deep(s.document().unwrap(), "A").0, deep(s.document().unwrap(), "l").0];
        run(&mut s, "edit.copy", json!({ "ids": ids }));
        run(&mut s, "edit.paste", json!({ "x": 5.0, "y": 3.0 }));
        save(&mut s);
        let content = content_of(&dir.read("a.odg"));
        assert_eq!(content.matches("<draw:connector ").count(), 2, "saved first {saved_first}: {content}");
        assert_eq!(content.matches("draw:end-shape=").count(), 2, "saved first {saved_first}");
        let back = opened(&dir.path("a.odg"));
        assert_eq!(back.document().unwrap().pages.get(0).unwrap().connects.len(), 2, "saved first {saved_first}");
        assert_holds(&dir, &mut s, "with a copy");
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}

/// Many edits with a save after each, in the session that saved and in one that opened the file: the glued line moved with its shape, restyled, its words changed, put in a group, turned with it.
#[test]
fn the_connector_that_was_a_line_is_edited_and_saved_as_any_other() {
    let steps: [Change; 8] = [
        ("the shape moves", |s| step(s, "A", "shape.move", json!({ "dx": 0.4, "dy": -0.3 }))),
        ("a width", |s| step(s, "l", "shape.format", json!({ "weight": 3 }))),
        ("a pattern", |s| step(s, "l", "shape.format", json!({ "pattern": 1 }))),
        ("words", |s| {
            let id = deep(s.document().unwrap(), "l").0;
            run(s, "shape.set_text", json!({ "id": id, "text": "eight and nine" }));
        }),
        ("the page grows", |s| {
            let page = s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
            run(s, "page.size", json!({ "page": page, "width": 9.0, "height": 14.0 }));
        }),
        ("the other end", |s| glue(s, "begin", "B", Some(0))),
        ("a group", |s| {
            let ids = ["A", "l"].map(|name| deep(s.document().unwrap(), name).0);
            run(s, "shape.group", json!({ "ids": ids }));
        }),
        ("the group turns", |s| {
            let group = s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|x| !x.children.is_empty()).unwrap().id;
            run(s, "shape.rotate", json!({ "ids": [group], "angle": 25 }));
        }),
    ];
    for reopen in [false, true] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &scene());
        glue(&mut s, "end", "A", Some(1));
        save(&mut s);
        for (what, change) in &steps {
            if reopen {
                s = opened(&dir.path("a.odg"));
            }
            change(&mut s);
            save(&mut s);
            assert_holds(&dir, &mut s, &format!("{what}, opened again {reopen}"));
        }
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}

fn step(s: &mut Session, name: &str, command: &str, mut params: Value) {
    params["ids"] = json!([deep(s.document().unwrap(), name).0]);
    run(s, command, params);
}

/// Glued and changed in one save, each way a line can be changed.
#[test]
fn a_line_glued_and_changed_in_one_save_has_both() {
    let changes: [Change; 6] = [
        ("a width", |s| step(s, "l", "shape.format", json!({ "weight": 4 }))),
        ("a colour", |s| step(s, "l", "shape.format", json!({ "line": "#0000ff" }))),
        ("words", |s| {
            let id = deep(s.document().unwrap(), "l").0;
            run(s, "shape.set_text", json!({ "id": id, "text": "other words" }));
        }),
        ("no words", |s| {
            let id = deep(s.document().unwrap(), "l").0;
            run(s, "shape.set_text", json!({ "id": id, "text": "" }));
        }),
        ("a new order", |s| step(s, "l", "shape.order", json!({ "to": "front" }))),
        ("the page grows", |s| {
            let page = s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
            run(s, "page.size", json!({ "page": page, "width": 9.0, "height": 14.0 }));
        }),
    ];
    for (what, change) in changes {
        for first in [true, false] {
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &scene());
            if first {
                change(&mut s);
            }
            glue(&mut s, "end", "A", Some(1));
            if !first {
                change(&mut s);
            }
            save(&mut s);
            assert_eq!(element_of(&content_of(&dir.read("a.odg")), "l").0, "draw:connector", "{what}");
            assert_holds(&dir, &mut s, what);
            assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
        }
    }
}

/// The lines a file can hold beside the plain one: each is saved as a connector where the drawing has it.
#[test]
fn a_line_in_a_group_or_with_a_transform_or_a_length_left_out_is_glued() {
    let plain = ends(PLACE);
    let turned = r#"draw:transform="rotate (0.4) translate (3cm 11cm)" svg:x1="0cm" svg:y1="0cm" svg:x2="4cm" svg:y2="1cm""#;
    let member = |inner: &str| format!("<draw:g>{inner}{}</draw:g>", rect("M", (15.0, 20.0, 2.0, 2.0), ""));
    let cases = [
        ("no words", line(&plain, "")),
        ("an empty element", line(&plain, "").replace("></draw:line>", "/>")),
        ("a transform", line(turned, INSIDE)),
        ("no svg:x1", line(r#"svg:y1="12cm" svg:x2="7.5cm" svg:y2="9cm""#, INSIDE)),
        ("no lengths", line("", INSIDE)),
        ("millimetres", line(r#"svg:x1="20.5mm" svg:y1="120mm" svg:x2="75.25mm" svg:y2="90mm""#, INSIDE)),
        ("inches", line(r#"svg:x1="0.8in" svg:y1="4.7in" svg:x2="2.95in" svg:y2="3.5in""#, INSIDE)),
        ("a group", member(&line(&plain, INSIDE))),
        ("a group in a group", member(&member(&line(&plain, INSIDE)).replace("\"M\"", "\"N\""))),
        ("a group and a transform", member(&line(turned, INSIDE))),
        ("glue points of its own", line(&plain, r#"<draw:glue-point draw:id="4" svg:x="0cm" svg:y="0cm"/><text:p>seven</text:p>"#)),
    ];
    let mut misses = Vec::new();
    for (what, element) in cases {
        for end in ["begin", "end"] {
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &page_of(&element));
            glue(&mut s, end, "A", Some(2));
            let saved = save_loose(&mut s);
            let clean = saved["checked"]["classes"].as_array().is_some_and(Vec::is_empty);
            let found = if clean { holds(&dir, &mut s, "a.odg") } else { Err(crate::io::formats::odgfile::odg_file::found_by_the_check(&s, &saved)) };
            let content = content_of(&dir.read("a.odg"));
            let (tag, start, _) = element_of(&content, "l");
            let whole = tag == "draw:connector" && attr(start, "draw:transform").is_none();
            if let Err(why) = found.and_then(|()| if whole { Ok(()) } else { Err("the element".to_owned()) }) {
                misses.push(format!("{what}, {end}: {why}\n  {start}"));
            }
        }
    }
    assert!(misses.is_empty(), "{} misses:\n{}", misses.len(), misses.join("\n"));
}

/// A group of the file that the session turned and flipped, before the save with the glue or in it.
#[test]
fn a_line_in_a_turned_group_is_glued_where_the_page_shows_it() {
    for saved_first in [true, false] {
        for turn in ["turn", "flip", "both"] {
            let dir = Dir::new();
            let group = format!("<draw:g>{}{}</draw:g>", line(&ends(PLACE), INSIDE), rect("M", (6.0, 13.0, 2.0, 2.0), ""));
            let mut s = open_drawing(&dir, &page_of(&group));
            let id = s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|x| !x.children.is_empty()).unwrap().id;
            if turn != "turn" {
                run(&mut s, "shape.flip", json!({ "ids": [id], "axis": "horizontal" }));
            }
            if turn != "flip" {
                run(&mut s, "shape.rotate", json!({ "ids": [id], "angle": 30 }));
            }
            if saved_first {
                save(&mut s);
                s = opened(&dir.path("a.odg"));
            }
            glue(&mut s, "end", "A", Some(2));
            save(&mut s);
            assert_eq!(element_of(&content_of(&dir.read("a.odg")), "l").0, "draw:connector");
            assert_holds(&dir, &mut s, &format!("{turn}, saved first {saved_first}"));
            assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
        }
    }
}

/// A flat drawing holds the connector and DiaCraft's data in its one document.
#[test]
fn a_line_of_a_flat_drawing_is_glued() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.fodg", &scene().flat_bytes());
    glue(&mut s, "end", "A", Some(1));
    save(&mut s);
    let text = String::from_utf8(dir.read("a.fodg")).unwrap();
    assert_eq!(element_of(&text, "l").0, "draw:connector", "{text}");
    holds(&dir, &mut s, "a.fodg").unwrap_or_else(|why| panic!("{why}"));
    assert_saves_again_as_no_edit(&dir, &mut s, "a.fodg");
}

/// A line of a master page, glued on the background page that the master page is read as.
#[test]
fn a_line_of_a_master_page_is_glued() {
    let dir = Dir::new();
    let drawing = Drawing { auto: format!("{}{LOOK}", Drawing::new().auto), ..Drawing::new().common(ENDS) }.page("");
    let shapes = format!("{}{}", rect("A", (10.0, 4.0, 4.0, 2.0), "a"), line(&ends(PLACE), INSIDE));
    let empty = r#"<style:master-page style:name="Default" style:page-layout-name="PM1"/>"#;
    let full = format!("{}>{shapes}</style:master-page>", empty.trim_end_matches("/>"));
    let styles = drawing.styles_xml().replace(empty, &full);
    let styles = styles.replacen("<office:automatic-styles>", &format!("<office:automatic-styles>{}", drawing.auto), 1);
    let bytes =
        package(DRAWING, vec![("content.xml".to_owned(), drawing.content_xml().into_bytes()), ("styles.xml".to_owned(), styles.into_bytes())]);
    let mut s = open_bytes_in(&dir, "a.odg", &bytes);
    let (line, page) = deep(s.document().unwrap(), "l");
    let shape = deep(s.document().unwrap(), "A").0;
    run(&mut s, "connector.reconnect", json!({ "id": line, "page": page, "end": "end", "target": { "id": shape, "point": 1 } }));
    save(&mut s);
    let styles = part_of(&dir.read("a.odg"), "styles.xml");
    let (tag, start, _) = element_of(&styles, "l");
    assert_eq!((tag, attr(start, "draw:end-glue-point").as_deref()), ("draw:connector", Some("3")), "{styles}");
    let mut again = opened(&dir.path("a.odg"));
    let want = glued_to(s.document().unwrap(), "l");
    assert_eq!(glued_to(again.document().unwrap(), "l"), want);
    same_picture(&exported(&dir, &mut s), &exported(&dir, &mut again), 0.02).unwrap_or_else(|why| panic!("{why}"));
    follows(&mut again, &want).unwrap_or_else(|why| panic!("{why}"));
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// A connector of the file that is glued to the line: the line is a connector after the save, to which an end is written free with its glue in DiaCraft's data.
#[test]
fn a_connector_that_was_glued_to_the_line_stays_glued_to_it() {
    for more in ["nothing", "glued in the same save", "a new connector"] {
        let dir = Dir::new();
        let glued_there = if more == "nothing" { r#"draw:end-shape="way" draw:end-glue-point="4""# } else { "" };
        let point = r#"<draw:glue-point draw:id="4" svg:x="0cm" svg:y="0cm"/><text:p/>"#;
        let place =
            "svg:x1=\"16cm\" svg:y1=\"20cm\" svg:x2=\"4.75cm\" svg:y2=\"10.5cm\" svg:d=\"M16000 20000L4750 10500\" svg:viewBox=\"0 0 11251 9501\"";
        let other = format!(
            r#"<draw:connector draw:style-name="gr1" draw:layer="layout" draw:name="c" draw:type="line" {glued_there} {place}><text:p/></draw:connector>"#
        );
        let way = line(&format!(r#"xml:id="way" draw:id="way" {}"#, ends(PLACE)), point);
        let mut s = open_drawing(&dir, &page_of(&format!("{way}{other}")));
        let id = deep(s.document().unwrap(), "l").0;
        let row = points_of(s.document().unwrap(), id)[0].0;
        match more {
            "nothing" => {}
            "glued in the same save" => reconnect(&mut s, "c", "end", json!({ "id": id, "point": row })),
            _ => {
                let from = deep(s.document().unwrap(), "B").0;
                run(&mut s, "connector.add", json!({ "from": { "id": from }, "to": { "id": id, "point": row } }));
            }
        }
        let connects = |d: &Document| d.pages.get(0).unwrap().connects.iter().filter(|c| c.to_sheet == deep(d, "l").0).count();
        assert_eq!(connects(s.document().unwrap()), 1, "{more}");
        glue(&mut s, "end", "A", Some(1));
        save(&mut s);
        assert_eq!(connects(opened(&dir.path("a.odg")).document().unwrap()), 1, "{more}: the other connector stays glued to the line");
        assert_holds(&dir, &mut s, more);
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
        // The line moves with its shape, and the other connector with the line.
        step(&mut s, "A", "shape.move", json!({ "dx": 0.5, "dy": 0.5 }));
        save(&mut s);
        assert_holds(&dir, &mut s, more);
    }
}

/// Lines glued to one another and to a shape, all in one save.
#[test]
fn a_line_glued_to_a_line_is_glued_when_it_is_read_again() {
    let dir = Dir::new();
    let more = |name: &str, place| line(&ends(place), "<text:p/>").replace("draw:name=\"l\"", &format!("draw:name=\"{name}\""));
    let lines = format!("{}{}{}", line(&ends(PLACE), "<text:p/>"), more("m", (16.0, 20.0, 12.0, 14.0)), more("n", (1.0, 1.0, 8.0, 1.5)));
    let mut s = open_drawing(&dir, &page_of(&lines));
    for (from, to) in [("m", "l"), ("n", "m")] {
        let id = deep(s.document().unwrap(), to).0;
        reconnect(&mut s, from, "end", json!({ "id": id }));
    }
    glue(&mut s, "end", "A", Some(1));
    save(&mut s);
    let content = content_of(&dir.read("a.odg"));
    assert_eq!((content.matches("<draw:line ").count(), content.matches("<draw:connector ").count()), (0, 3), "{content}");
    let back = opened(&dir.path("a.odg"));
    for name in ["l", "m", "n"] {
        assert_eq!(glued_to(back.document().unwrap(), name), glued_to(s.document().unwrap(), name), "{name}");
        for (now, was) in ends_of(&back, name).into_iter().zip(ends_of(&s, name)) {
            near(name, now, was, 1e-6).unwrap();
        }
    }
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// A dimension line is no line that a connector draws: the save is refused in words, and the drawing saves once the glue is off.
#[test]
fn a_dimension_line_is_refused_in_words_and_saves_once_it_is_let_go() {
    let dimension = r#"<draw:measure draw:style-name="gr1" draw:layer="layout" draw:name="l" svg:x1="2cm" svg:y1="12cm" svg:x2="7cm" svg:y2="12cm"><text:p/></draw:measure>"#;
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &page_of(dimension));
    let bytes = dir.read("a.odg");
    glue(&mut s, "end", "A", Some(1));
    let said = refused(&mut s);
    assert!(said.contains(diacraft_odg::Say::GlueLine.words()), "{said}");
    assert_eq!(dir.read("a.odg"), bytes, "nothing is written");
    run(&mut s, "edit.undo", json!({}));
    save(&mut s);
    assert_eq!(id_of(s.document().unwrap(), 0, "l"), deep(s.document().unwrap(), "l").0);
}
