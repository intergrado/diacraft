//! An instance of a group that leaves a member to its master (item 5): the page shows the master's shape, so the `.odg` holds an element for it, and DiaCraft reads the instance
//! as it was, with the members of its own and no more. The drawings are composed from the format's own specification.

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape_with};
use serde_json::json;

use crate::io::formats::odgfile::odg_cross_fontname::{entry_text, with_entry};
use crate::io::formats::odgfile::odg_file::save;
use crate::io::formats::odgfile::odg_theme_look::{themed, with_the_look};
use crate::run;
use crate::support::native_common::{Dir, pinned};
use crate::support::odg_build::{content_of, part_of, without_ours};

/// The fills of the three members of the master.
const FILLS: [&str; 3] = ["#ff0000", "#00ff00", "#0000ff"];

/// The group's corner is at (1.5, 5.5) in from the bottom left of a page 11 in high, so the members are 5 in from the top.
const PLACES: [[f64; 4]; 3] = [[1.5, 4.5, 1.0, 1.0], [3.5, 4.5, 1.0, 1.0], [5.5, 4.5, 1.0, 1.0]];

/// A member of the master: a rectangle 1 by 1 whose middle is at (`x`, 0.5) in the group.
fn member(id: u32, x: f64, fill: &str) -> String {
    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
    let rows: String = corners
        .iter()
        .enumerate()
        .map(|(at, (x, y))| {
            let kind = if at == 0 { "MoveTo" } else { "LineTo" };
            format!(r#"<Row T="{kind}" IX="{}"><Cell N="X" V="{x}" F="Width*{x}"/><Cell N="Y" V="{y}" F="Height*{y}"/></Row>"#, at + 1)
        })
        .collect();
    shape_with(
        id,
        &format!(r#" Type="Shape" NameU="m{id}" Name="m{id}""#),
        &format!(
            r##"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/><Cell N="LinePattern" V="1"/><Cell N="LineColor" V="#000000"/><Cell N="LineWeight" V="0.01"/><Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="{fill}"/><Section N="Geometry" IX="0">{rows}</Section>"##
        ),
    )
}

/// The master: a group 5 by 1 of the shapes 5, 6 and 7, one beside the other with a gap of 1.
fn master() -> MasterSpec {
    let members: String = FILLS.iter().zip(5u32..).map(|(fill, id)| member(id, f64::from(id - 5) * 2.0 + 0.5, fill)).collect();
    let frame = r#"<Cell N="PinX" V="2.5"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="5"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="2.5" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/>"#;
    MasterSpec::new(3, "Three").shapes(&shape_with(4, r#" Type="Group""#, &format!("{frame}<Shapes>{members}</Shapes>")))
}

/// A page with an instance of the master with its middle at (4, 6) that lists the members `listed` of it, and a rectangle beside it.
fn drawing(listed: &[u32]) -> Vec<u8> {
    let own: String = listed.iter().map(|of| shape_with(of + 10, &format!(r#" Type="Shape" MasterShape="{of}""#), "")).collect();
    let shapes = if own.is_empty() { String::new() } else { format!("<Shapes>{own}</Shapes>") };
    let instance =
        shape_with(10, r#" Master="3" Type="Group" NameU="i" Name="i""#, &format!(r#"<Cell N="PinX" V="4"/><Cell N="PinY" V="6"/>{shapes}"#));
    let page = format!("{instance}{}", member(30, 7.0, "#808080"));
    let sheet = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#;
    VsdxBuilder::new().master(master()).page(PageSpec::new(1, "Page-1").sheet(sheet).shapes(&page)).build()
}

/// The drawing of [`drawing`], opened and saved as `b.odg` with nothing lost.
fn saved(dir: &Dir, listed: &[u32]) -> Session {
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": dir.write("a.vsdx", &drawing(listed)) }));
    let said = run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg") }));
    assert_eq!((&said["checked"]["done"], &said["checked"]["classes"]), (&json!(true), &json!([])), "{said}");
    s
}

fn reopened(dir: &Dir) -> Session {
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": dir.path("b.odg") }));
    s
}

/// The instance on the first page of `doc`.
fn instance(doc: &Document) -> &Shape {
    doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.name_u.as_deref() == Some("i")).expect("the instance")
}

fn page_id(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().id
}

/// The shapes of the master that the members of the instance stand for.
fn listed(s: &Session) -> Vec<Option<u32>> {
    instance(s.document().unwrap()).children.iter().map(|member| member.master_shape).collect()
}

/// The place (`svg:x`, `svg:y`) and the size of every custom shape in the first `draw:g` of the page, in inches from the page's top left.
fn elements(content: &str) -> Vec<[f64; 4]> {
    let start = content.find("<draw:g").expect("a group");
    let group = &content[start..start + content[start..].find("</draw:g>").expect("the group ends")];
    let length = |tag: &str, name: &str| {
        let value = tag.split_once(&format!(" {name}=\"")).and_then(|(_, rest)| rest.split_once('"')).unwrap_or_else(|| panic!("no {name}: {tag}")).0;
        let unit = value.find(|c: char| c.is_ascii_alphabetic()).expect("a unit");
        let inches = match &value[unit..] {
            "in" => 1.0,
            "cm" => 1.0 / 2.54,
            "mm" => 1.0 / 25.4,
            other => panic!("a length in {other}"),
        };
        value[..unit].parse::<f64>().unwrap() * inches
    };
    let tags = group.split("<draw:custom-shape").skip(1).map(|rest| rest.split_once('>').expect("a tag").0);
    tags.map(|tag| ["svg:x", "svg:y", "svg:width", "svg:height"].map(|name| length(tag, name))).collect()
}

#[track_caller]
fn assert_places(content: &str, want: &[[f64; 4]]) {
    let now = elements(content);
    let near = now.len() == want.len() && now.iter().zip(want).all(|(now, want)| now.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-6));
    assert!(near, "{now:?} and not {want:?}: {content}");
}

/// The page drawn at 50 pixels to the inch, on white paper.
fn drawn(s: &Session) -> (u32, u32, Vec<u8>) {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let view = diacraft_render::View::fit_page(doc, page, 50.0).unwrap();
    let mut renderer = crate::support::untimed::renderer();
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    let frame = renderer.render(doc, page, &view);
    (frame.width, frame.height, frame.rgba_premul)
}

/// Whether two sessions draw one picture, but for what the smoothing of an edge makes of a place in another unit.
#[track_caller]
fn assert_draws_alike(a: &Session, b: &Session, what: &str) {
    let (a, b) = (drawn(a), drawn(b));
    assert_eq!((a.0, a.1), (b.0, b.1), "{what}");
    let worst = a.2.iter().zip(b.2.iter()).map(|(x, y)| (i32::from(*x) - i32::from(*y)).abs()).max().unwrap_or(0);
    assert!(worst <= 8, "{what}: the worst channel differs by {worst}");
}

/// The file holds three elements where the page shows them, in the order it shows them, whichever member the instance leaves out, and one mark in the group's entry. The instance is as it was when it is opened, and in
/// a `.vsdx` saved from it.
#[test]
fn a_member_left_to_the_master_is_in_the_file_and_not_in_the_instance() {
    for (own, place) in [([5, 6], 2), ([5, 7], 1), ([6, 7], 0)] {
        let dir = Dir::new();
        let mut s = saved(&dir, &own);
        let bytes = dir.read("b.odg");
        assert_places(&content_of(&bytes), &PLACES);
        let data = part_of(&bytes, "DiaCraft/document.xml");
        assert_eq!(data.matches("from-master").count(), 1, "{data}");
        assert!(data.contains(&format!("from-master place=\"{place}\"")), "{own:?}: {data}");
        let mut again = reopened(&dir);
        assert_eq!(listed(&again), own.map(Some), "the members of its own");
        assert_draws_alike(&s, &again, "the file opened again");
        run(&mut again, "file.save_as", json!({ "path": dir.path("c.vsdx") }));
        let mut across = pinned();
        run(&mut across, "file.open", json!({ "path": dir.path("c.vsdx") }));
        assert_eq!(listed(&across), own.map(Some), "in the .vsdx");
        assert_draws_alike(&s, &across, "the .vsdx");
        // The session goes on in the file it saved, and the file opened again is no edit.
        assert_saves_again_as_no_edit_in(&dir, &mut s);
        assert_saves_again_as_no_edit_in(&dir, &mut reopened(&dir));
    }
}

fn assert_saves_again_as_no_edit_in(dir: &Dir, s: &mut Session) {
    let before = dir.read("b.odg");
    let said = run(s, "file.save", json!({}));
    assert_eq!(said["edited"], false, "{said}");
    assert!(dir.read("b.odg") == before, "the file is the same bytes");
}

/// An instance that holds no member of its own leaves all of them to its master.
#[test]
fn an_instance_that_leaves_every_member_to_its_master_is_whole_in_the_file() {
    let dir = Dir::new();
    let mut s = saved(&dir, &[]);
    let bytes = dir.read("b.odg");
    assert_places(&content_of(&bytes), &PLACES);
    assert_eq!(part_of(&bytes, "DiaCraft/document.xml").matches("from-master").count(), 3);
    let again = reopened(&dir);
    assert_eq!(listed(&again), []);
    assert_draws_alike(&s, &again, "the file opened again");
    assert_saves_again_as_no_edit_in(&dir, &mut s);
    assert_saves_again_as_no_edit_in(&dir, &mut reopened(&dir));
}

/// An edit of the file moves the element with its group, in the session that saved it and in one that opened it, and an edit of another shape leaves it where it is.
#[test]
fn a_member_left_to_the_master_goes_with_its_group() {
    for opened in [false, true] {
        let dir = Dir::new();
        let first = saved(&dir, &[5, 7]);
        let mut s = if opened { reopened(&dir) } else { first };
        let page = page_id(&s);
        let ids: Vec<u32> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect();
        run(&mut s, "shape.move", json!({ "page": page, "ids": [ids[1]], "dx": 0.0, "dy": 1.0 }));
        assert_eq!(save(&mut s)["edited"], true);
        assert_places(&content_of(&dir.read("b.odg")), &PLACES);
        run(&mut s, "shape.move", json!({ "page": page, "ids": [ids[0]], "dx": 0.5, "dy": 2.0 }));
        assert_eq!(save(&mut s)["edited"], true);
        assert_places(&content_of(&dir.read("b.odg")), &PLACES.map(|[x, y, w, h]| [x + 0.5, y - 2.0, w, h]));
        let again = reopened(&dir);
        assert_eq!(listed(&again), [Some(5), Some(7)], "opened: {opened}");
        assert_draws_alike(&s, &again, "after the moves");
        assert_eq!(part_of(&dir.read("b.odg"), "DiaCraft/document.xml").matches("from-master").count(), 1);
        // A shape added to the page takes the next number, and none of the file's.
        run(&mut s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]] }));
        save(&mut s);
        assert_eq!(listed(&reopened(&dir)), [Some(5), Some(7)]);
        assert_saves_again_as_no_edit_in(&dir, &mut s);
    }
}

/// The group deleted takes the element with it, and an undo brings it back.
#[test]
fn a_member_left_to_the_master_goes_when_its_group_does() {
    let dir = Dir::new();
    saved(&dir, &[5, 6]);
    let mut s = reopened(&dir);
    let (page, id) = (page_id(&s), instance(s.document().unwrap()).id);
    run(&mut s, "shape.delete", json!({ "page": page, "ids": [id] }));
    save(&mut s);
    assert!(!content_of(&dir.read("b.odg")).contains("<draw:g"));
    run(&mut s, "edit.undo", json!({}));
    save(&mut s);
    assert_places(&content_of(&dir.read("b.odg")), &PLACES);
    assert_eq!(listed(&reopened(&dir)), [Some(5), Some(6)]);
}

/// Without DiaCraft's data the group holds three shapes, which is what another program shows.
#[test]
fn another_program_reads_three_members() {
    let dir = Dir::new();
    let s = saved(&dir, &[5, 6]);
    let bytes = without_ours(&dir.read("b.odg"));
    dir.write("b.odg", &bytes);
    let again = reopened(&dir);
    let page = again.document().unwrap().pages.get(0).unwrap();
    assert_eq!(page.shapes.iter().map(|shape| shape.children.len()).max(), Some(3));
    assert_draws_alike(&s, &again, "the file with no data of DiaCraft's");
}

/// An element at the marked place that does not stand for a shape of a master is another program's, and is a member.
#[test]
fn a_shape_another_program_put_at_the_place_is_a_member() {
    let dir = Dir::new();
    saved(&dir, &[5, 6]);
    let (doc, _) = {
        let bytes = dir.read("b.odg");
        let content = content_of(&bytes);
        // The third element names the style of the rectangle beside the group, which says no shape of a master.
        let style = |tag: &str| tag.split_once("draw:style-name=\"").and_then(|(_, rest)| rest.split_once('"')).unwrap().0.to_owned();
        let tags: Vec<&str> = content.split("<draw:custom-shape").skip(1).collect();
        let (last, plain) = (style(tags[2]), style(tags[3]));
        let changed = content.replacen(
            &format!("<draw:custom-shape draw:style-name=\"{last}\""),
            &format!("<draw:custom-shape draw:style-name=\"{plain}\""),
            1,
        );
        assert_ne!(changed, content);
        crate::support::odg_build::read_back(&with_content(&bytes, &changed))
    };
    assert_eq!(instance(&doc).children.len(), 3);
}

/// The package `bytes` with `content` as its `content.xml`.
fn with_content(bytes: &[u8], content: &str) -> Vec<u8> {
    use crate::support::odg_build::{DRAWING, package, part_bytes, part_names};
    let names = part_names(bytes).into_iter().filter(|name| name != "mimetype" && !name.starts_with("META-INF/"));
    let mut files: Vec<(String, Vec<u8>)> = names.filter_map(|name| Some((name.clone(), part_bytes(bytes, &name)?))).collect();
    files.iter_mut().find(|(name, _)| name == "content.xml").unwrap().1 = content.as_bytes().to_vec();
    package(DRAWING, files)
}

/// The page of the `.vsdx` file `bytes` without the first shape in it that stands for a shape of a master and holds no other.
fn with_a_member_left_out(bytes: &[u8]) -> Vec<u8> {
    let part = concat!("vi", "sio", "/pages/page1.xml");
    let page = entry_text(bytes, part);
    let of_the_shape = |at: usize| {
        let start = page[..at].rfind("<Shape ").unwrap();
        let tag = at + page[at..].find('>').unwrap() + 1;
        let end = if page[..tag].ends_with("/>") { tag } else { tag + page[tag..].find("</Shape>").unwrap() + "</Shape>".len() };
        (start, end, page[tag..end].contains("<Shape "))
    };
    let mut members = page.match_indices(" MasterShape=").map(|(at, _)| of_the_shape(at));
    let (start, end, _) = members.find(|(_, _, holds_others)| !holds_others).unwrap_or_else(|| panic!("a member: {page}"));
    with_entry(bytes, part, format!("{}{}", &page[..start], &page[end..]).as_bytes())
}

/// The fill, the line and its width that the style of each custom shape of the page says.
fn looks(content: &str) -> Vec<Vec<String>> {
    let named =
        content.split("<draw:custom-shape ").skip(1).map(|figure| figure.split("draw:style-name=\"").nth(1).unwrap().split('"').next().unwrap());
    let styles = named.map(|name| content.split("<style:style style:name=\"").find(|style| style.starts_with(&format!("{name}\""))).unwrap());
    let said = |style: &str| -> Vec<String> {
        let says = ["draw:fill=\"", "draw:fill-color=\"", "svg:stroke-color=\"", "svg:stroke-width=\""];
        says.iter().map(|name| style.split_once(name).map_or("", |(_, rest)| rest.split('"').next().unwrap()).to_owned()).collect()
    };
    styles.map(said).collect()
}

/// **The element of a member that a group leaves to its master is filled as DiaCraft draws the member**, once the drawing has a theme and after each other one, in the file and in one made anew.
#[test]
fn a_member_left_to_the_master_is_filled_as_the_picture_shows_it() {
    let dir = Dir::new();
    let mut s = themed(("tidepool", 0));
    let id = |said: serde_json::Value| said["id"].as_u64().unwrap();
    let pair = [3.0, 5.0].map(|x| id(run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "flowchart", "master": "process", "x": x, "y": 6.0 }))));
    let group = id(run(&mut s, "shape.group", json!({ "page": 1, "ids": pair })));
    run(&mut s, "master.from_shapes", json!({ "page": 1, "shapes": [group], "name": "Pair" }));
    run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "document", "master": "Pair", "x": 4.0, "y": 3.0 }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("whole.vsdx") }));
    dir.write("a.vsdx", &with_a_member_left_out(&dir.read("whole.vsdx")));
    let open = |name: &str| {
        let mut s = pinned();
        run(&mut s, "file.open", json!({ "path": dir.path(name) }));
        s
    };
    let save_as = |s: &mut Session, name: &str| {
        let said = run(s, "file.save_as", json!({ "path": dir.path(name) }));
        assert_eq!(said["checked"]["classes"], json!([]), "{name}: {said}");
        with_the_look(&said);
    };
    let mut first = open("a.vsdx");
    save_as(&mut first, "b.odg");
    let bytes = dir.read("b.odg");
    assert_eq!(part_of(&bytes, "DiaCraft/document.xml").matches("from-master").count(), 1);
    let was = looks(&content_of(&bytes));
    assert!(was.len() > 3 && was.iter().all(|look| look.iter().skip(2).all(|said| !said.is_empty())), "each says its line: {was:?}");
    dir.write("e.odg", &bytes);
    for (mut s, name) in [(first, "b.odg"), (open("e.odg"), "e.odg")] {
        run(&mut s, "theme.apply", json!({ "theme": "fernwood", "variant": 3 }));
        with_the_look(&save(&mut s));
        let now = looks(&content_of(&dir.read(name)));
        // The same drawing in a file made from it.
        run(&mut s, "file.save_as", json!({ "path": dir.path("c.vsdx") }));
        with_the_look(&run(&mut open("c.vsdx"), "file.save_as", json!({ "path": dir.path("d.odg") })));
        let anew = looks(&content_of(&dir.read("d.odg")));
        assert_eq!(now, anew, "{name}");
        assert_ne!(now, was, "{name}");
        run(&mut s, "file.export", json!({ "path": dir.path("page.svg") }));
        let drawn = String::from_utf8(dir.read("page.svg")).unwrap().to_lowercase();
        for look in was.iter().chain(&now) {
            assert_eq!(now.iter().any(|held| held[1] == look[1]), drawn.contains(&look[1]), "{name}: {}: {now:?} after {was:?}", look[1]);
        }
    }
}
