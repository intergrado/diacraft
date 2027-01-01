//! **A picture stays the picture it is over every save into one `.vsdx`** (`docs/commands/clipboard.md`). An SVG and a WebP
//! are shown by a PNG part in the file, and the original rides beside it as DiaCraft's own part. After each further save the file opened again holds the original's bytes and type, the check of
//! the save finds no picture missing or different, and the file holds one part for each picture and no more.
//!
//! A test goes through all its cases and all their saves, notes what is wrong after each (`Desk::look`) and fails with the whole list.

mod exchanged;
mod masters;
mod other_kinds;
mod twice;

use std::collections::BTreeMap;

use diacraft_doc::{Document, Shape, ShapeList};
use diacraft_engine::{ClipboardOffer, Session};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use diacraft_testkit::picture::{SVG_RED, SVG_SHAPES, webp_2x2};
use serde_json::{Value, json};

use super::picture_svg_webp::{drawing, opened, picture_cell, vsdx_parts};
use super::pictures::real_png;
use crate::draw::shapes::edit::id_of;
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

/// The file most cases save into.
const FILE: &str = "art.vsdx";
/// The further saves of each case.
const SAVES: usize = 4;
/// The widths in inches that a picture 2 inches wide is given, one before each save.
const WIDTHS: [f64; SAVES] = [3.0, 1.0, 4.0, 2.0];

/// The pictures the cases put on a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Svg,
    /// Another SVG than [`Kind::Svg`].
    OtherSvg,
    Webp,
    Png,
}

/// A drawing on a person's desk: the session, the folder of its files and the file it is saved into, and what the saves got wrong.
struct Desk {
    case: String,
    dir: Dir,
    s: Session,
    file: String,
    found: Vec<String>,
}

/// A picture as a drawing holds it: its content type and its bytes.
type Picture = (String, Vec<u8>);

/// What a person does before the save of a number.
type Change = fn(&mut Desk, usize);

impl Kind {
    /// The two kinds that a VSDX file shows by a PNG.
    const SHOWN_BY_A_PNG: [Kind; 2] = [Kind::Svg, Kind::Webp];

    fn picture(self) -> Picture {
        let (kind, bytes) = match self {
            Kind::Svg => ("image/svg+xml", SVG_RED.to_vec()),
            Kind::OtherSvg => ("image/svg+xml", SVG_SHAPES.to_vec()),
            Kind::Webp => ("image/webp", webp_2x2()),
            Kind::Png => ("image/png", real_png(6, 4)),
        };
        (kind.to_owned(), bytes)
    }
}

impl Desk {
    /// A new drawing.
    fn new(case: impl Into<String>) -> Desk {
        Desk { case: case.into(), dir: Dir::new(), s: blank_session(), file: FILE.to_owned(), found: Vec::new() }
    }

    /// The drawing of the file `bytes`, opened.
    fn of_file(case: impl Into<String>, bytes: &[u8]) -> Desk {
        let mut desk = Desk::new(case);
        desk.dir.write(FILE, bytes);
        desk.open_again();
        desk
    }

    /// A new drawing that shows `kind` on its page, saved as [`FILE`] and looked at, and the shape's `ID`.
    fn saved_with(case: impl Into<String>, kind: Kind) -> (Desk, u32) {
        let mut desk = Desk::new(case);
        let id = desk.put(kind, 1, 3.0);
        desk.save_as(FILE, &[kind.picture()], 1);
        (desk, id)
    }

    fn run(&mut self, id: &str, params: Value) -> Value {
        run(&mut self.s, id, params)
    }

    fn doc(&self) -> &Document {
        self.s.document().unwrap()
    }

    /// Puts a picture 2 by 1 inches on `page`, its middle at (`x`, 6), and gives its `ID`.
    fn put(&mut self, kind: Kind, page: u32, x: f64) -> u32 {
        let (_, bytes) = kind.picture();
        if kind == Kind::Webp {
            return self.pasted("webp", &bytes, page, x);
        }
        let path = self.dir.write("picture", &bytes);
        id_of(&self.run("insert.picture", json!({"path": path, "page": page, "x": x, "y": 6.0, "width": 2.0, "height": 1.0})))
    }

    /// The same from a drawing of another program, by a copy and a paste: no command takes a WebP file.
    fn pasted(&mut self, media: &str, bytes: &[u8], page: u32, x: f64) -> u32 {
        let (mut from, _files) = drawing(&picture_cell("w", 100.0, media, bytes));
        let id = from.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
        run(&mut from, "edit.copy", json!({ "ids": [id] }));
        let fragment = from.clipboard_fragment().unwrap().expect("the clipboard holds shapes").fragment;
        self.s.receive_clipboard(ClipboardOffer::Shapes(&fragment)).unwrap();
        first_id(&self.run("edit.paste", json!({"page": page, "x": x, "y": 6.0})))
    }

    /// Drops a rectangle on `page` and gives its `ID`.
    fn drop_box(&mut self, page: u32, x: f64) -> u32 {
        id_of(&self.run("shape.drop", json!({"master": "rectangle", "page": page, "x": x, "y": 2.0})))
    }

    /// Runs a command that writes the drawing to its file, and looks at the file.
    fn written(&mut self, said: &str, command: &str, params: &Value, want: &[Picture], most: usize) {
        match self.s.execute(command, params) {
            Ok(answer) => self.look(said, &answer, want, most),
            Err(refused) => self.note(said, &format!("the save is refused: {refused}")),
        }
    }

    /// Save As to `name`, which is the drawing's file from here on.
    fn save_as(&mut self, name: &str, want: &[Picture], most: usize) {
        self.file = name.to_owned();
        let path = self.dir.path(name);
        self.written(&format!("Save As {name}"), "file.save_as", &json!({ "path": path }), want, most);
    }

    fn save(&mut self, said: &str, want: &[Picture], most: usize) {
        self.written(said, "file.save", &json!({}), want, most);
    }

    /// Four saves into the drawing's file, each after `change`.
    fn four_saves(&mut self, want: &[Picture], most: usize, mut change: impl FnMut(&mut Desk, usize)) {
        for number in 1..=SAVES {
            change(self, number);
            self.save(&format!("save {number}"), want, most);
        }
    }

    /// Opens the file again in a session of its own, which goes on with the drawing.
    fn open_again(&mut self) {
        self.s = opened(&self.dir, &self.file);
    }

    fn note(&mut self, said: &str, what: &str) {
        self.found.push(format!("{}, {said}: {what}", self.case));
    }

    /// Notes what is wrong with the file that `answer` tells of. It is to show the pictures `want`, on its pages and on its masters, with at most `most` picture parts and at most `most`
    /// originals beside them.
    fn look(&mut self, said: &str, answer: &Value, want: &[Picture], most: usize) {
        self.look_at_the_answer(said, answer);
        let want = sorted(want.to_vec());
        let (drawing, file) = (pictures(self.doc()), pictures(opened(&self.dir, &self.file).document().unwrap()));
        for (holder, held) in [("the drawing", drawing), ("the file opened again", file)] {
            if held != want {
                self.note(said, &format!("{holder} shows {}, not {}", words(&held), words(&want)));
            }
        }
        let (media, originals) = (self.media().len(), self.originals().len());
        if media > most || (media == 0 && !want.is_empty()) {
            self.note(said, &format!("the file holds {media} picture parts where {most} would do"));
        }
        if originals > most {
            self.note(said, &format!("the file holds {originals} originals where {most} would do"));
        }
    }

    /// Notes a check that found something or was not made, and a warning that speaks of a picture.
    fn look_at_the_answer(&mut self, said: &str, answer: &Value) {
        let checked = &answer["checked"];
        if !checked.is_null() && (checked["done"] != json!(true) || checked["classes"] != json!([])) {
            self.note(said, &format!("the check of the save says {checked}"));
        }
        let warnings = answer["warnings"].as_array().cloned().unwrap_or_default();
        let of_pictures: Vec<&str> = warnings.iter().filter_map(Value::as_str).filter(|warning| warning.contains("picture")).collect();
        if !of_pictures.is_empty() {
            self.note(said, &format!("the save warns of a picture: {of_pictures:?}"));
        }
    }

    /// The parts of the drawing's file.
    fn parts(&self) -> BTreeMap<String, Vec<u8>> {
        vsdx_parts(&self.dir.read(&self.file))
    }

    /// The picture parts of the drawing's file.
    fn media(&self) -> Vec<Vec<u8>> {
        self.parts().into_iter().filter(|(name, _)| name.contains("/media/")).map(|(_, bytes)| bytes).collect()
    }

    /// DiaCraft's own parts of the file that hold an original.
    fn originals(&self) -> Vec<Vec<u8>> {
        self.parts().into_iter().filter(|(name, _)| name.starts_with("/diacraft/blob")).map(|(_, bytes)| bytes).collect()
    }

    /// What the saves got wrong, for a drawing that is still a whole one.
    fn ended(self) -> Vec<String> {
        assert_eq!(check_session(&self.s), Ok(()), "{}", self.case);
        self.found
    }
}

/// The file of a person's drawing: two landscape pages, and a shape on the first.
fn two_pages() -> Vec<u8> {
    let sheet = r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#;
    let first = PageSpec::new(1, "First").sheet(sheet).shapes(&shape(5, r#"<Cell N="Width" V="2.5"/>"#));
    VsdxBuilder::new().page(first).page(PageSpec::new(2, "Second").sheet(sheet)).build()
}

/// The `ID` of the first shape that `answer` lists.
fn first_id(answer: &Value) -> u32 {
    u32::try_from(answer["ids"][0].as_u64().unwrap()).unwrap()
}

fn sorted(mut of: Vec<Picture>) -> Vec<Picture> {
    of.sort();
    of
}

/// The picture that `shape` holds itself.
fn own_picture(shape: &Shape) -> Option<Picture> {
    shape.foreign.as_ref()?.picture.as_ref().map(|media| (media.content_type.to_string(), media.bytes.to_vec()))
}

/// The pictures the shapes of `list` show, at every depth: a shape's own, or the one its master gives it.
fn gather(doc: &Document, list: &ShapeList, out: &mut Vec<Picture>) {
    for shape in list.iter() {
        let given = || doc.master(shape.master?)?.shapes.iter().next().and_then(|first| own_picture(first));
        out.extend(own_picture(shape).or_else(given));
        gather(doc, &shape.children, out);
    }
}

/// The pictures of the pages and of the masters of `doc`, sorted.
fn pictures(doc: &Document) -> Vec<Picture> {
    let mut out = Vec::new();
    for list in doc.pages.iter().map(|page| &page.shapes).chain(doc.masters.iter().map(|master| &master.shapes)) {
        gather(doc, list, &mut out);
    }
    sorted(out)
}

/// The pictures in words: the type and the length of each.
fn words(of: &[Picture]) -> String {
    let each: Vec<String> = of.iter().map(|(kind, bytes)| format!("{kind} of {} bytes", bytes.len())).collect();
    if each.is_empty() { "no picture".to_owned() } else { each.join(" and ") }
}

#[track_caller]
fn assert_nothing(found: &[String]) {
    assert!(found.is_empty(), "{} things are wrong:\n{}", found.len(), found.join("\n"));
}

/// Runs `case` for an SVG and for a WebP, and holds both to nothing wrong.
#[track_caller]
fn for_both_kinds(case: impl Fn(Kind) -> Vec<String>) {
    let found: Vec<String> = Kind::SHOWN_BY_A_PNG.into_iter().flat_map(case).collect();
    assert_nothing(&found);
}

fn nothing(_: &mut Desk, _: usize) {}

fn a_box_on_the_page(desk: &mut Desk, _: usize) {
    desk.drop_box(1, 5.0);
}

fn a_box_on_another_page(desk: &mut Desk, _: usize) {
    desk.drop_box(2, 5.0);
}

// ---------------------------------------------------------------------------------------------------------------- a new drawing

#[test]
fn a_picture_of_a_new_drawing_stays_over_four_saves_with_no_change_between() {
    for_both_kinds(|kind| {
        let (mut desk, _) = Desk::saved_with(format!("{kind:?}"), kind);
        desk.four_saves(&[kind.picture()], 1, nothing);
        desk.ended()
    });
}

#[test]
fn a_picture_of_a_new_drawing_stays_over_four_saves_with_a_change_before_each() {
    for_both_kinds(|kind| {
        let (mut desk, _) = Desk::saved_with(format!("{kind:?}"), kind);
        desk.four_saves(&[kind.picture()], 1, a_box_on_the_page);
        desk.ended()
    });
}

/// The file that a save wrote is opened in a new session, changed and saved, four times over.
#[test]
fn a_picture_stays_when_the_file_is_opened_again_before_each_save() {
    for_both_kinds(|kind| {
        let mut found = Vec::new();
        for (name, change) in [("no change", nothing as Change), ("a box more", a_box_on_the_page)] {
            let (mut desk, _) = Desk::saved_with(format!("{kind:?}, {name}"), kind);
            desk.four_saves(&[kind.picture()], 1, |desk, number| {
                desk.open_again();
                change(desk, number);
            });
            found.extend(desk.ended());
        }
        found
    });
}

/// Pictures of each kind in one drawing, whose parts the file numbers in one row.
#[test]
fn an_svg_a_webp_and_a_png_of_one_page_stay_over_four_saves() {
    let kinds = [Kind::Svg, Kind::Webp, Kind::Png];
    let mut desk = Desk::new("all three");
    for (kind, x) in kinds.into_iter().zip([1.5, 4.5, 7.5]) {
        desk.put(kind, 1, x);
    }
    let want = kinds.map(Kind::picture);
    desk.save_as(FILE, &want, 3);
    desk.four_saves(&want, 3, a_box_on_the_page);
    assert_nothing(&desk.ended());
}

/// One SVG more before each save: the file holds each once, and the ones it held before stay.
#[test]
fn each_of_the_svgs_added_between_the_saves_stays() {
    let svg = |n: usize| {
        format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 4 4\"><!--{n}--><rect width=\"{n}\" height=\"4\" fill=\"#080\"/></svg>")
    };
    let (mut desk, _) = Desk::saved_with("one more each time", Kind::Svg);
    let mut want = vec![Kind::Svg.picture()];
    for number in 1..=SAVES {
        let text = svg(number);
        let path = desk.dir.write("more.svg", text.as_bytes());
        desk.run("insert.picture", json!({"path": path, "page": 1, "x": 5.0, "y": 3.0}));
        want.push(("image/svg+xml".to_owned(), text.into_bytes()));
        desk.save(&format!("save {number}"), &want, want.len());
    }
    assert_nothing(&desk.ended());
}

// ---------------------------------------------------------------------------------------------------------------- an opened file

#[test]
fn a_picture_put_into_an_opened_file_stays_over_four_saves() {
    for_both_kinds(|kind| {
        let mut found = Vec::new();
        for (name, change) in [("no change", nothing as Change), ("a box more", a_box_on_the_page), ("a box on another page", a_box_on_another_page)]
        {
            let mut desk = Desk::of_file(format!("{kind:?}, {name}"), &two_pages());
            desk.put(kind, 1, 3.0);
            desk.save("the first save", &[kind.picture()], 1);
            desk.four_saves(&[kind.picture()], 1, change);
            found.extend(desk.ended());
        }
        found
    });
}

// ---------------------------------------------------------------------------------------------------------------- the picture changed

#[test]
fn a_picture_moved_before_each_save_stays() {
    for_both_kinds(|kind| {
        let (mut desk, id) = Desk::saved_with(format!("{kind:?}"), kind);
        desk.four_saves(&[kind.picture()], 1, |desk, _| {
            desk.run("shape.move", json!({"ids": [id], "dx": 0.25, "dy": 0.0}));
        });
        desk.ended()
    });
}

/// Gives the picture `id` a frame of `width` by half of it.
fn resize(desk: &mut Desk, id: u32, width: f64) {
    desk.run("shape.resize", json!({"id": id, "x": 1.0, "y": 3.0, "width": width, "height": width / 2.0}));
}

/// Larger, smaller, larger, and back at the size of the first save.
#[test]
fn a_picture_resized_before_each_save_stays() {
    for_both_kinds(|kind| {
        let (mut desk, id) = Desk::saved_with(format!("{kind:?}"), kind);
        desk.four_saves(&[kind.picture()], 1, |desk, number| resize(desk, id, WIDTHS[number - 1]));
        desk.ended()
    });
}

/// A save draws the PNG that DiaCraft made again at the size of the frame, 150 pixels to the inch. The file holds that one PNG and none of the sizes before.
#[test]
fn the_png_of_a_resized_svg_has_the_size_of_its_frame_after_each_save() {
    let (mut desk, id) = Desk::saved_with("resized", Kind::Svg);
    for (width, size) in WIDTHS.into_iter().zip([(450, 225), (150, 75), (600, 300), (300, 150)]) {
        resize(&mut desk, id, width);
        let said = format!("saved {width} inches wide");
        desk.save(&said, &[Kind::Svg.picture()], 1);
        let held: Vec<(u32, u32)> = desk.media().iter().map(|png| png_size(png)).collect();
        if held != [size] {
            desk.note(&said, &format!("the PNGs of the file are {held:?} pixels, not {size:?}"));
        }
    }
    assert_nothing(&desk.ended());
}

/// The size a PNG's header says.
fn png_size(png: &[u8]) -> (u32, u32) {
    assert!(png.starts_with(&[0x89, b'P', b'N', b'G']), "a PNG");
    let word = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
    (word(16), word(20))
}

/// Into a group before the odd saves, and out of it before the even ones.
#[test]
fn a_picture_put_into_a_group_and_out_again_between_the_saves_stays() {
    for_both_kinds(|kind| {
        let mut desk = Desk::new(format!("{kind:?}"));
        let picture = desk.put(kind, 1, 3.0);
        let beside = desk.drop_box(1, 3.0);
        desk.save_as(FILE, &[kind.picture()], 1);
        let mut group = 0;
        desk.four_saves(&[kind.picture()], 1, |desk, number| {
            if number % 2 == 1 {
                group = id_of(&desk.run("shape.group", json!({"ids": [picture, beside]})));
            } else {
                desk.run("shape.ungroup", json!({ "ids": [group] }));
            }
        });
        desk.ended()
    });
}

/// A chain of changes: moved, resized, put into a group, and taken out.
#[test]
fn a_picture_moved_then_resized_then_grouped_then_taken_out_stays() {
    for_both_kinds(|kind| {
        let mut desk = Desk::new(format!("{kind:?}"));
        let picture = desk.put(kind, 1, 3.0);
        let (one, two) = (desk.drop_box(1, 3.0), desk.drop_box(1, 6.0));
        desk.save_as(FILE, &[kind.picture()], 1);
        desk.four_saves(&[kind.picture()], 1, |desk, number| {
            match number {
                1 => desk.run("shape.move", json!({"ids": [picture], "dx": 0.5, "dy": 0.5})),
                2 => desk.run("shape.resize", json!({"id": picture, "x": 2.0, "y": 4.0, "width": 3.0, "height": 1.5})),
                3 => desk.run("shape.group", json!({"ids": [picture, one, two]})),
                _ => desk.run("shape.remove_from_group", json!({ "ids": [picture] })),
            };
        });
        desk.ended()
    });
}

// ---------------------------------------------------------------------------------------------------------------- Save As again

#[test]
fn a_picture_stays_over_four_times_save_as_over_the_same_file() {
    for_both_kinds(|kind| {
        let mut found = Vec::new();
        for (name, change) in [("no change", nothing as Change), ("a box more", a_box_on_the_page)] {
            let (mut desk, _) = Desk::saved_with(format!("{kind:?}, {name}"), kind);
            for number in 1..=SAVES {
                change(&mut desk, number);
                desk.save_as(FILE, &[kind.picture()], 1);
            }
            found.extend(desk.ended());
        }
        found
    });
}

/// From one file to a second one, after no save of the first and after one, and four saves into the second. The first file stays as its last save left it.
#[test]
fn a_picture_stays_in_a_second_file_and_in_the_saves_into_it() {
    for_both_kinds(|kind| {
        let mut found = Vec::new();
        for before in 0..=1 {
            let (mut desk, _) = Desk::saved_with(format!("{kind:?}, {before} saves of the first file"), kind);
            for number in 0..before {
                a_box_on_the_page(&mut desk, number);
                desk.save("a save of the first file", &[kind.picture()], 1);
            }
            let first = desk.dir.read(FILE);
            a_box_on_the_page(&mut desk, 0);
            desk.save_as("second.vsdx", &[kind.picture()], 1);
            desk.four_saves(&[kind.picture()], 1, a_box_on_the_page);
            assert_eq!(desk.dir.read(FILE), first, "the first file is not touched");
            found.extend(desk.ended());
        }
        found
    });
}

// ---------------------------------------------------------------------------------------------------------------- undo and redo

/// The insertion undone after the save: the next file holds nothing of the picture. Redone, it is there again for good.
#[test]
fn an_insertion_undone_and_redone_across_the_saves_goes_and_comes_back() {
    for_both_kinds(|kind| {
        let mut found = Vec::new();
        for of_a_file in [false, true] {
            let case = format!("{kind:?}, {}", if of_a_file { "an opened file" } else { "a new drawing" });
            let mut desk = if of_a_file { Desk::of_file(case, &two_pages()) } else { Desk::new(case) };
            desk.save_as(FILE, &[], 0);
            desk.put(kind, 1, 3.0);
            let want = [kind.picture()];
            desk.save("with the picture", &want, 1);
            desk.run("edit.undo", json!({}));
            desk.save("after the undo", &[], 0);
            desk.run("edit.redo", json!({}));
            desk.save("after the redo", &want, 1);
            desk.four_saves(&want, 1, nothing);
            found.extend(desk.ended());
        }
        found
    });
}

#[test]
fn an_insertion_undone_and_redone_with_no_save_between_stays_over_four_saves() {
    for_both_kinds(|kind| {
        let (mut desk, _) = Desk::saved_with(format!("{kind:?}"), kind);
        desk.four_saves(&[kind.picture()], 1, |desk, _| {
            desk.run("edit.undo", json!({}));
            desk.run("edit.redo", json!({}));
        });
        desk.ended()
    });
}

/// A picture deleted after a save is in no later file, and the undo of the deletion brings it back.
#[test]
fn a_picture_deleted_and_brought_back_across_the_saves_stays_from_then_on() {
    for_both_kinds(|kind| {
        let (mut desk, id) = Desk::saved_with(format!("{kind:?}"), kind);
        desk.run("shape.delete", json!({ "ids": [id] }));
        desk.save("after the deletion", &[], 0);
        desk.run("edit.undo", json!({}));
        desk.save("after the undo", &[kind.picture()], 1);
        desk.four_saves(&[kind.picture()], 1, a_box_on_the_page);
        desk.ended()
    });
}
