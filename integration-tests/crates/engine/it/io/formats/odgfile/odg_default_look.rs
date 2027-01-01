//! "Use Default" for a fill or a line of a shape of an `.odg` whose page has no theme is said in the file's markup, and the shape still shows the default
//! when DiaCraft's own data is gone. The drawings are built in the test, with commands and from the standard (`odg_build.rs`).

use diacraft_doc::{CellAddr, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::odgfile::odg_file::save;
use crate::io::formats::odgfile::odg_theme_look::{save_as, shown};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, P1, content_of, id_of, open_bytes_in, part_of, rect_on, without_ours};

/// The definitions that the common styles of a drawing name: a gradient and a hatch of another program.
const DEFINITIONS: &str = concat!(
    r##"<draw:gradient draw:name="Dawn" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff" draw:start-intensity="100%" draw:end-intensity="100%" draw:angle="0" draw:border="0%"/>"##,
    r##"<draw:hatch draw:name="Lines" draw:style="single" draw:color="#3465a4" draw:distance="0.2cm" draw:rotation="450"/>"##
);

/// A new drawing with one rectangle called `name`, filled red, lined blue and 5 points wide, saved as `file` in `dir`; the file's bytes.
fn red_and_blue(directory: &Dir, file: &str, name: &str) -> Vec<u8> {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    let made = run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [6.0, 5.0]] }));
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.rename", json!({ "id": id, "name": name }));
    run(&mut s, "shape.format", json!({ "ids": [id], "fill": "#FF0000", "line": "#0000FF", "weight": 5 }));
    save_as(&mut s, directory, file);
    directory.read(file)
}

/// A new drawing with one rectangle called `name` and a linear gradient, saved as `file` in `dir`; the file's bytes.
fn gradient_rectangle(directory: &Dir, file: &str, name: &str) -> Vec<u8> {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    let made = run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [6.0, 5.0]] }));
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.rename", json!({ "id": id, "name": name }));
    let page = page_of(&s);
    run(
        &mut s,
        "shape.gradient",
        json!({
            "page": page,
            "ids": [id],
            "direction": 0,
            "angle": 35,
            "stops": [{ "position": 0, "color": "#C00000" }, { "position": 1, "color": "#2030E0" }]
        }),
    );
    save_as(&mut s, directory, file);
    directory.read(file)
}

/// A new drawing with one rectangle called `name` filled with a hatch, saved as `file` in `dir`; the file's bytes.
fn hatch_rectangle(directory: &Dir, file: &str, name: &str) -> Vec<u8> {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    let made = run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [6.0, 5.0]] }));
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.rename", json!({ "id": id, "name": name }));
    let page = page_of(&s);
    run(&mut s, "shape.format", json!({ "page": page, "ids": [id], "fill": "#A02010", "fill_pattern": 3, "fill_background": "#FFF0C0" }));
    save_as(&mut s, directory, file);
    directory.read(file)
}

/// The first page of `s`.
fn page_of(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().id
}

/// The shape called `name` on the first page of `s`.
fn id_in(s: &Session, name: &str) -> u32 {
    id_of(s.document().unwrap(), 0, name)
}

/// The whole `draw:` element of the shape called `name` in `content`.
fn shape_element(content: &str, name: &str) -> String {
    let at = content.find(&format!(r#"draw:name="{name}""#)).unwrap_or_else(|| panic!("no shape {name}: {content}"));
    let start = content[..at].rfind("<draw:").unwrap_or_else(|| panic!("no element for {name}: {content}"));
    let open_end = start + content[start..].find('>').unwrap() + 1;
    let open = &content[start..open_end];
    if open.ends_with("/>") {
        return open.to_owned();
    }
    let local = open[1..].split([' ', '>', '\t', '\r', '\n']).next().unwrap_or_default();
    let close = format!("</{local}>");
    let end = open_end + content[open_end..].find(&close).unwrap_or_else(|| panic!("no end of {local} for {name}: {content}")) + close.len();
    content[start..end].to_owned()
}

/// The whole `style:style` element that the shape called `name` is drawn with, in `content`.
fn style_of(content: &str, name: &str) -> String {
    let element = shape_element(content, name);
    let style = element.split(r#"draw:style-name=""#).nth(1).unwrap_or_else(|| panic!("no style for {name}: {element}")).split('"').next().unwrap();
    let start = content.find(&format!(r#"<style:style style:name="{style}""#)).unwrap_or_else(|| panic!("no style {style}: {content}"));
    let style = &content[start..];
    // (A style that says nothing but its parent is one tag.)
    let tag = style.find('>').unwrap() + 1;
    let end = if style[..tag].ends_with("/>") { tag } else { style.find("</style:style>").unwrap() + "</style:style>".len() };
    style[..end].to_owned()
}

/// The value of the attribute `name` in `text`, when it has it.
fn attribute(text: &str, name: &str) -> Option<String> {
    text.split_once(&format!(r#"{name}=""#)).and_then(|(_, rest)| rest.split('"').next()).map(str::to_owned)
}

/// The fill attributes of a graphic style as they are written.
fn fill_attributes(style: &str) -> Vec<String> {
    let tag = style.split_once("<style:graphic-properties").map_or(style, |(_, rest)| rest.split('>').next().unwrap_or(rest));
    tag.split_whitespace().filter(|word| word.starts_with("draw:fill")).map(str::to_owned).collect()
}

/// The number the shape called `name` shows for the cell `cell`, as the resolver answers it.
fn shown_number(s: &Session, name: &str, cell: &str) -> f64 {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let at = ShapeRef::top(Owner::Page(page.id), 0);
    let found =
        Resolver::new(doc).resolve_or_root(&SheetRef::Shape(at), &CellAddr::direct(cell)).unwrap_or_else(|| panic!("no cell {cell} for {name}"));
    found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).unwrap_or_else(|| panic!("no number in {cell} for {name}"))
}

/// A drawing whose styles another program could have written: a common style `base`, a named style `named` with `base` as its parent, and one automatic
/// style `gr1` with `named` as its parent that two shapes share.
fn named_and_shared() -> Drawing {
    let common = concat!(
        r##"<style:style style:name="base" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#cc0000" draw:stroke="solid" svg:stroke-width="0.1cm" svg:stroke-color="#00aa00"/></style:style>"##,
        r##"<style:style style:name="named" style:family="graphic" style:parent-style-name="base"><style:graphic-properties svg:stroke-color="#0000ff"/></style:style>"##
    );
    let shapes = format!("{}{}", rect_on("gr1", "One", (1.0, 1.0, 4.0, 2.0), ""), rect_on("gr1", "Two", (7.0, 1.0, 4.0, 2.0), ""));
    let mut drawing = Drawing::new().common(common).page(&shapes);
    drawing.auto = format!(r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="named"/>{P1}"#);
    drawing
}

/// The steps of the fault: a rectangle filled red and lined blue is saved as an `.odg`, opened, given the default of both its fill and its line, and saved
/// again. The file's own style says the fill is `#ffffff` and the line `#000000`, and DiaCraft opens it showing the default.
#[test]
fn the_default_fill_and_line_of_a_shape_of_an_odg_are_in_the_files_style() {
    let dir = Dir::new();
    red_and_blue(&dir, "un.odg", "Box");
    let mut s = opened(&dir.path("un.odg"));
    let id = id_in(&s, "Box");
    let page = page_of(&s);
    run(&mut s, "shape.format", json!({ "page": page, "ids": [id], "fill": "default", "line": "default" }));
    save(&mut s);
    let style = style_of(&content_of(&dir.read("un.odg")), "Box");
    assert!(style.contains(r##"draw:fill-color="#ffffff""##), "the style's fill is the default: {style}");
    assert!(style.contains(r##"svg:stroke-color="#000000""##), "the style's line is the default: {style}");
    let mut back = opened(&dir.path("un.odg"));
    let look = shown(&mut back);
    assert_eq!(look[0]["fill"], json!("#ffffff"), "{look}");
    assert_eq!(look[0]["line"], json!("#000000"), "{look}");
}

/// A default fill alone leaves the line as the file wrote it, and a default line alone leaves the fill's attributes the very ones of the file.
#[test]
fn a_default_fill_alone_changes_only_the_fill_and_a_default_line_alone_only_the_line() {
    let dir = Dir::new();
    for (side, params, fill, line) in
        [("fill", json!({ "fill": "default" }), "#ffffff", "#0000ff"), ("line", json!({ "line": "default" }), "#ff0000", "#000000")]
    {
        let file = format!("{side}.odg");
        red_and_blue(&dir, &file, "Box");
        let mut s = opened(&dir.path(&file));
        let before = style_of(&content_of(&dir.read(&file)), "Box");
        let id = id_in(&s, "Box");
        let mut call = json!({ "page": page_of(&s), "ids": [id] });
        if let Some(fields) = params.as_object() {
            for (key, value) in fields {
                call[key.as_str()] = value.clone();
            }
        }
        run(&mut s, "shape.format", call);
        save(&mut s);
        let after = style_of(&content_of(&dir.read(&file)), "Box");
        if side == "fill" {
            assert!(after.contains(r##"draw:fill-color="#ffffff""##), "the fill alone is the default: {after}");
            assert!(attribute(&after, "svg:stroke-color").as_deref() == Some("#0000ff"), "the line alone keeps its color: {after}");
            assert_eq!(attribute(&after, "svg:stroke-width"), attribute(&before, "svg:stroke-width"), "the weight stays: {after}");
        } else {
            assert_eq!(fill_attributes(&after), fill_attributes(&before), "the fill's attributes are as the file wrote them: {before} -> {after}");
            assert!(after.contains(r##"svg:stroke-color="#000000""##), "the line alone is the default: {after}");
        }
        let mut back = opened(&dir.path(&file));
        let look = shown(&mut back);
        assert_eq!(look[0]["fill"], json!(fill), "{side}: {look}");
        assert_eq!(look[0]["line"], json!(line), "{side}: {look}");
        assert_eq!(look[0]["weight"], json!(5.0), "{side}: {look}");
    }
}

/// The same defaults on a drawing whose styles another program could have written: a named style with a parent and a style two shapes share. The edited
/// shape gets the defaults, the other keeps its style's bytes, and a line alone leaves the fill's attributes as the file wrote them.
#[test]
fn the_defaults_of_a_shape_in_a_shared_style_leave_the_other_shape_as_it_was() {
    for (mode, fill_default, line_default) in [("fill", true, false), ("line", false, true), ("both", true, true)] {
        let dir = Dir::new();
        let bytes = named_and_shared().bytes();
        let mut s = open_bytes_in(&dir, "a.odg", &bytes);
        let before_content = content_of(&dir.read("a.odg"));
        let before_one = style_of(&before_content, "One");
        let before_two = style_of(&before_content, "Two");
        let before_two_element = shape_element(&before_content, "Two");
        let before_look = shown(&mut s);
        assert_eq!((before_look[0]["fill"].clone(), before_look[0]["line"].clone()), (json!("#cc0000"), json!("#0000ff")), "{mode}: {before_look}");
        let id = id_in(&s, "One");
        let mut call = json!({ "page": page_of(&s), "ids": [id] });
        if fill_default {
            call["fill"] = json!("default");
        }
        if line_default {
            call["line"] = json!("default");
        }
        run(&mut s, "shape.format", call);
        save(&mut s);
        let after_content = content_of(&dir.read("a.odg"));
        let after_one = style_of(&after_content, "One");
        if fill_default {
            assert!(after_one.contains(r##"draw:fill-color="#ffffff""##), "{mode}: the edited shape has the default fill: {after_one}");
        }
        if line_default {
            assert!(after_one.contains(r##"svg:stroke-color="#000000""##), "{mode}: the edited shape has the default line: {after_one}");
        }
        if line_default && !fill_default {
            assert_eq!(
                fill_attributes(&after_one),
                fill_attributes(&before_one),
                "{mode}: the fill's attributes are as the file wrote them: {before_one} -> {after_one}"
            );
            assert!(
                part_of(&dir.read("a.odg"), "styles.xml").contains(r##"draw:fill="solid" draw:fill-color="#cc0000""##),
                "{mode}: the parent's fill stays"
            );
        }
        assert_eq!(style_of(&after_content, "Two"), before_two, "{mode}: the other shape keeps its style");
        assert_eq!(shape_element(&after_content, "Two"), before_two_element, "{mode}: the other shape keeps its bytes");
        let mut back = opened(&dir.path("a.odg"));
        let after_look = shown(&mut back);
        let (want_fill, want_line) =
            if fill_default { ("#ffffff", if line_default { "#000000" } else { "#0000ff" }) } else { ("#cc0000", "#000000") };
        assert_eq!((after_look[0]["fill"].clone(), after_look[0]["line"].clone()), (json!(want_fill), json!(want_line)), "{mode}: {after_look}");
        assert_eq!(after_look[1]["fill"], json!("#cc0000"), "{mode}: {after_look}");
        assert_eq!(after_look[1]["line"], json!("#0000ff"), "{mode}: {after_look}");
    }
}

/// A cell emptied in the ShapeSheet is written in the markup with the value the shape shows, and the shape read again shows that value.
#[test]
fn a_cell_emptied_in_the_shape_sheet_is_written_as_the_shape_shows_it() {
    for (cell, attr) in [("FillForegnd", "draw:fill-color"), ("LineWeight", "svg:stroke-width"), ("LeftMargin", "fo:padding-left")] {
        let dir = Dir::new();
        let mut first = Session::isolated();
        run(&mut first, "file.new", json!({ "units": "us" }));
        let made = run(&mut first, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [6.0, 5.0]] }));
        let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        run(&mut first, "shape.rename", json!({ "id": id, "name": "Box" }));
        run(&mut first, "shape.set_text", json!({ "page": 1, "id": id, "text": "Hello" }));
        let page = page_of(&first);
        run(&mut first, "shape.format", json!({ "page": page, "ids": [id], "fill": "#FF0000", "line": "#0000FF", "weight": 5 }));
        run(&mut first, "sheet.set_cell", json!({ "page": 1, "id": id, "cell": "LeftMargin", "formula": "0.25 in" }));
        save_as(&mut first, &dir, "un.odg");
        let mut s = opened(&dir.path("un.odg"));
        let old = style_of(&content_of(&dir.read("un.odg")), "Box");
        let old_value = attribute(&old, attr).unwrap_or_else(|| panic!("{cell}: the file has no {attr}: {old}"));
        let id = id_in(&s, "Box");
        let page = page_of(&s);
        run(&mut s, "sheet.set_cell", json!({ "page": page, "id": id, "cell": cell, "formula": "" }));
        let look = shown(&mut s);
        let (want_fill, want_line, want_weight, want_margin) =
            (look[0]["fill"].clone(), look[0]["line"].clone(), look[0]["weight"].clone(), shown_number(&s, "Box", "LeftMargin"));
        save(&mut s);
        let after = style_of(&content_of(&dir.read("un.odg")), "Box");
        let after_value = attribute(&after, attr).unwrap_or_else(|| panic!("{cell}: the saved file has no {attr}: {after}"));
        assert_ne!(after_value, old_value, "{cell}: the file's attribute is written again: {after}");
        if cell == "FillForegnd" {
            assert!(after.contains(r##"draw:fill-color="#ffffff""##), "{cell}: {after}");
        }
        let mut back = opened(&dir.path("un.odg"));
        let look = shown(&mut back);
        assert_eq!(look[0]["fill"], want_fill, "{cell}: {look}");
        assert_eq!(look[0]["line"], want_line, "{cell}: {look}");
        assert_eq!(look[0]["weight"], want_weight, "{cell}: {look}");
        assert!((shown_number(&back, "Box", "LeftMargin") - want_margin).abs() < 1.0e-6, "{cell}: the margin read again: {after}");
    }
}

/// After the save of the defaults, an undo and a second save put the old colors back in the file's style.
#[test]
fn an_undo_after_the_save_and_a_second_save_give_the_old_colors_back() {
    let dir = Dir::new();
    red_and_blue(&dir, "un.odg", "Box");
    let mut s = opened(&dir.path("un.odg"));
    let id = id_in(&s, "Box");
    let page = page_of(&s);
    run(&mut s, "shape.format", json!({ "page": page, "ids": [id], "fill": "default", "line": "default" }));
    save(&mut s);
    let style = style_of(&content_of(&dir.read("un.odg")), "Box");
    assert!(
        style.contains(r##"draw:fill-color="#ffffff""##) && style.contains(r##"svg:stroke-color="#000000""##),
        "the first save has the defaults: {style}"
    );
    run(&mut s, "edit.undo", json!({}));
    save(&mut s);
    let style = style_of(&content_of(&dir.read("un.odg")), "Box");
    assert!(
        style.contains(r##"draw:fill-color="#ff0000""##) && style.contains(r##"svg:stroke-color="#0000ff""##),
        "the second save has the old colors: {style}"
    );
    let mut back = opened(&dir.path("un.odg"));
    let look = shown(&mut back);
    assert_eq!(look[0]["fill"], json!("#ff0000"), "{look}");
    assert_eq!(look[0]["line"], json!("#0000ff"), "{look}");
    assert_eq!(look[0]["weight"], json!(5.0), "{look}");
}

/// The bytes of a shape beside the edited one, its element and its style, are the very ones before the save.
#[test]
fn the_defaults_leave_the_bytes_of_the_shapes_beside_the_edited_one() {
    let dir = Dir::new();
    let mut first = Session::isolated();
    run(&mut first, "file.new", json!({ "units": "us" }));
    let one = u32::try_from(
        run(&mut first, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]] }))["id"].as_u64().unwrap(),
    )
    .unwrap();
    let two = u32::try_from(
        run(&mut first, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[5.0, 1.0], [7.0, 2.0]] }))["id"].as_u64().unwrap(),
    )
    .unwrap();
    run(&mut first, "shape.rename", json!({ "id": one, "name": "A" }));
    run(&mut first, "shape.rename", json!({ "id": two, "name": "B" }));
    let page = page_of(&first);
    run(&mut first, "shape.format", json!({ "page": page, "ids": [one], "fill": "#FF0000", "line": "#0000FF", "weight": 5 }));
    let page = page_of(&first);
    run(&mut first, "shape.format", json!({ "page": page, "ids": [two], "fill": "#00AA00", "line": "#AA00AA", "weight": 3 }));
    save_as(&mut first, &dir, "un.odg");
    let mut s = opened(&dir.path("un.odg"));
    let before_content = content_of(&dir.read("un.odg"));
    let before_element = shape_element(&before_content, "B");
    let before_style = style_of(&before_content, "B");
    let id = id_in(&s, "A");
    let page = page_of(&s);
    run(&mut s, "shape.format", json!({ "page": page, "ids": [id], "fill": "default", "line": "default" }));
    save(&mut s);
    let after_content = content_of(&dir.read("un.odg"));
    let style = style_of(&after_content, "A");
    assert!(
        style.contains(r##"draw:fill-color="#ffffff""##) && style.contains(r##"svg:stroke-color="#000000""##),
        "the edited shape has the defaults: {style}"
    );
    assert_eq!(shape_element(&after_content, "B"), before_element, "the shape beside it keeps its element's bytes");
    assert_eq!(style_of(&after_content, "B"), before_style, "the shape beside it keeps its style's bytes");
}

/// The file opened with DiaCraft's own data taken out shows the default from its markup alone.
#[test]
fn the_file_without_diacrafts_own_data_shows_the_default() {
    let dir = Dir::new();
    red_and_blue(&dir, "un.odg", "Box");
    let mut s = opened(&dir.path("un.odg"));
    let id = id_in(&s, "Box");
    let page = page_of(&s);
    run(&mut s, "shape.format", json!({ "page": page, "ids": [id], "fill": "default", "line": "default" }));
    save(&mut s);
    let plain = without_ours(&dir.read("un.odg"));
    assert!(!content_of(&plain).contains("diacraft:"), "DiaCraft's data is gone from the markup");
    let mut read = open_bytes_in(&dir, "plain.odg", &plain);
    let look = shown(&mut read);
    assert_eq!(look[0]["fill"], json!("#ffffff"), "{look}");
    assert_eq!(look[0]["line"], json!("#000000"), "{look}");
}

/// A shape with a gradient fill in an opened `.odg` without a theme, given the default fill and saved: the style says a solid white fill and names no
/// gradient, the file without DiaCraft's own data shows white, and an undo and a second save give the gradient back.
#[test]
fn a_default_fill_of_a_gradient_shape_is_solid_white_in_the_file_until_undo() {
    let dir = Dir::new();
    gradient_rectangle(&dir, "un.odg", "Box");
    let mut s = opened(&dir.path("un.odg"));
    let before = shown(&mut s);
    assert!(before[0]["gradient"].is_object(), "{before}");
    let id = id_in(&s, "Box");
    let page = page_of(&s);
    run(&mut s, "shape.format", json!({ "page": page, "ids": [id], "fill": "default" }));
    save(&mut s);
    let style = style_of(&content_of(&dir.read("un.odg")), "Box");
    assert_eq!(attribute(&style, "draw:fill").as_deref(), Some("solid"), "a plain fill: {style}");
    assert_eq!(attribute(&style, "draw:fill-color").as_deref(), Some("#ffffff"), "a white fill: {style}");
    assert!(attribute(&style, "draw:fill-gradient-name").is_none() && !style.contains("gradient"), "no gradient is named: {style}");
    let plain = without_ours(&dir.read("un.odg"));
    let mut read = open_bytes_in(&dir, "plain.odg", &plain);
    let look = shown(&mut read);
    assert_eq!(look[0]["fill"], json!("#ffffff"), "white without DiaCraft's data: {look}");
    assert!(look[0]["gradient"].is_null(), "no gradient without DiaCraft's data: {look}");
    run(&mut s, "edit.undo", json!({}));
    save(&mut s);
    let style = style_of(&content_of(&dir.read("un.odg")), "Box");
    assert_eq!(attribute(&style, "draw:fill").as_deref(), Some("gradient"), "the gradient is back: {style}");
    assert!(attribute(&style, "draw:fill-gradient-name").is_some(), "the gradient is named again: {style}");
    let mut back = opened(&dir.path("un.odg"));
    let after = shown(&mut back);
    for key in ["fill", "fill_pattern", "gradient"] {
        assert_eq!(after[0][key], before[0][key], "{key} after the undo and the save: {after}");
    }
}

/// A shape with a hatch fill in an opened `.odg` without a theme, given the default fill and saved: the style says a solid white fill and names no hatch,
/// the file without DiaCraft's own data shows white, and an undo and a second save give the hatch back.
#[test]
fn a_default_fill_of_a_hatch_shape_is_solid_white_in_the_file_until_undo() {
    let dir = Dir::new();
    hatch_rectangle(&dir, "un.odg", "Box");
    let mut s = opened(&dir.path("un.odg"));
    let before = shown(&mut s);
    assert_eq!(before[0]["fill_pattern"], json!(3), "{before}");
    let id = id_in(&s, "Box");
    let page = page_of(&s);
    run(&mut s, "shape.format", json!({ "page": page, "ids": [id], "fill": "default" }));
    save(&mut s);
    let style = style_of(&content_of(&dir.read("un.odg")), "Box");
    assert_eq!(attribute(&style, "draw:fill").as_deref(), Some("solid"), "a plain fill: {style}");
    assert_eq!(attribute(&style, "draw:fill-color").as_deref(), Some("#ffffff"), "a white fill: {style}");
    assert!(
        attribute(&style, "draw:fill-hatch-name").is_none() && attribute(&style, "draw:fill-hatch-solid").is_none() && !style.contains("hatch"),
        "no hatch is named: {style}"
    );
    let plain = without_ours(&dir.read("un.odg"));
    let mut read = open_bytes_in(&dir, "plain.odg", &plain);
    let look = shown(&mut read);
    assert_eq!(look[0]["fill"], json!("#ffffff"), "white without DiaCraft's data: {look}");
    assert_eq!(look[0]["fill_pattern"], json!(1), "solid without DiaCraft's data: {look}");
    run(&mut s, "edit.undo", json!({}));
    save(&mut s);
    let mut back = opened(&dir.path("un.odg"));
    let after = shown(&mut back);
    for key in ["fill", "fill_pattern", "fill_background", "fill_transparency", "gradient"] {
        assert_eq!(after[0][key], before[0][key], "{key} after the undo and the save: {after}");
    }
}

/// A drawing of another program with one rectangle, `Box`, whose fill stands in a common style above its own, as `fill` says.
fn filled_by_a_common_style(fill: &str) -> Vec<u8> {
    let above = format!(
        r##"<style:style style:name="standard" style:family="graphic"><style:graphic-properties {fill} draw:stroke="solid" svg:stroke-color="#3465a4"/></style:style>"##
    );
    let mut drawing = Drawing::new().common(&format!("{DEFINITIONS}{above}")).page(&rect_on("gr1", "Box", (2.0, 2.0, 4.0, 2.0), ""));
    drawing.auto = format!(r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="standard"/>{P1}"#);
    drawing.bytes()
}

/// `Box` of the file `bytes` given no fill, saved, opened again, given `fill` and saved: the style of the box in the last file, and the look of the file without DiaCraft's own data.
fn after_no_fill(bytes: &[u8], fill: &serde_json::Value) -> (String, serde_json::Value) {
    let dir = Dir::new();
    drop(open_bytes_in(&dir, "a.odg", bytes));
    for look in [&json!({ "fill": "none" }), fill] {
        let mut s = opened(&dir.path("a.odg"));
        let mut call = look.clone();
        call["ids"] = json!([id_in(&s, "Box")]);
        run(&mut s, "shape.format", call);
        save(&mut s);
    }
    let last = dir.read("a.odg");
    let plain = shown(&mut open_bytes_in(&dir, "plain.odg", &without_ours(&last)));
    (style_of(&content_of(&last), "Box"), plain)
}

/// A box whose gradient stands in a common style has its fill taken off, is saved, and is given the default fill: the save writes a white fill over the gradient of that style, alone and beside the default line.
#[test]
fn a_default_fill_after_no_fill_over_the_gradient_of_a_common_style_is_solid_white() {
    let file = filled_by_a_common_style(r##"draw:fill="gradient" draw:fill-color="#729fcf" draw:fill-gradient-name="Dawn""##);
    for fill in [json!({ "fill": "default" }), json!({ "fill": "default", "line": "default" })] {
        let (style, plain) = after_no_fill(&file, &fill);
        assert_eq!(attribute(&style, "draw:fill").as_deref(), Some("solid"), "{fill}: {style}");
        assert_eq!(attribute(&style, "draw:fill-color").as_deref(), Some("#ffffff"), "{fill}: {style}");
        assert_eq!(plain[0]["fill"], json!("#ffffff"), "{fill}: white without DiaCraft's data: {plain}");
        assert!(plain[0]["gradient"].is_null(), "{fill}: no gradient without DiaCraft's data: {plain}");
    }
}

/// A box whose hatch stands in a common style has its fill taken off, is saved, and is given a plain pattern: it shows the color of the hatch's lines, and the file says that color. The color that the style
/// above says is that of the ground.
#[test]
fn a_plain_pattern_after_no_fill_over_the_hatch_of_a_common_style_has_the_color_that_the_box_shows() {
    let file = filled_by_a_common_style(r##"draw:fill="hatch" draw:fill-color="#729fcf" draw:fill-hatch-name="Lines" draw:fill-hatch-solid="true""##);
    let (style, plain) = after_no_fill(&file, &json!({ "fill_pattern": 1 }));
    assert_eq!(attribute(&style, "draw:fill").as_deref(), Some("solid"), "{style}");
    assert_eq!(attribute(&style, "draw:fill-color").as_deref(), Some("#3465a4"), "{style}");
    assert_eq!((plain[0]["fill"].clone(), plain[0]["fill_pattern"].clone()), (json!("#3465a4"), json!(1)), "without DiaCraft's data: {plain}");
}
