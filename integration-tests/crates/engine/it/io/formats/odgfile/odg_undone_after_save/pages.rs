//! A page that comes back: its element with all that DiaCraft does not draw of it, at its place among the pages, and each name in it leads to what it led to.

use diacraft_odg::Say;

use super::*;
use crate::io::across::across::png;
use crate::io::formats::odgfile::odg_file::refused;
use crate::support::odg_build::{DRAWING, Drawing, GR1, NS, P1, glued, package, part_bytes, part_names, rect};

/// The namespaces of a page's markup beside those that a drawing of these tests declares.
const MORE_NS: &str = concat!(
    r#" xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0""#,
    r#" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0""#,
    r#" xmlns:form="urn:oasis:names:tc:opendocument:xmlns:form:1.0""#,
    r#" xmlns:anim="urn:oasis:names:tc:opendocument:xmlns:animation:1.0""#,
    r#" xmlns:smil="urn:oasis:names:tc:opendocument:xmlns:smil-compatible:1.0""#
);

/// The styles that the page `Plan` and its notes name, and no shape does.
const STYLES_OF_PLAN: &str = concat!(
    r##"<style:style style:name="dp2" style:family="drawing-page"><style:drawing-page-properties draw:fill="solid" draw:fill-color="#ffffcc" presentation:transition-type="manual"/></style:style>"##,
    r#"<style:style style:name="dp3" style:family="drawing-page"><style:drawing-page-properties presentation:display-header="true"/></style:style>"#,
    r##"<style:style style:name="gr7" style:family="graphic"><style:graphic-properties draw:fill="none" draw:stroke="none" fo:min-height="12cm"/></style:style>"##,
    r##"<style:style style:name="P7" style:family="paragraph"><style:paragraph-properties fo:margin-left="1cm"/><style:text-properties fo:color="#7a0000"/></style:style>"##,
);

/// What stands in the element of the page `Plan` before its shapes.
const BEFORE_SHAPES: &str = r#"<svg:title>The plan</svg:title><svg:desc>What stands where</svg:desc><office:forms form:automatic-focus="false" form:apply-design-mode="false"/>"#;

/// And after them.
const AFTER_SHAPES: &str = concat!(
    r#"<anim:par presentation:node-type="timing-root"><anim:seq presentation:node-type="main-sequence"/></anim:par>"#,
    r#"<presentation:notes draw:style-name="dp3">"#,
    r#"<draw:frame draw:style-name="gr7" presentation:class="notes" svg:width="16cm" svg:height="12cm" svg:x="2cm" svg:y="14cm"><draw:text-box><text:p text:style-name="P7">Mind the stairs</text:p></draw:text-box></draw:frame>"#,
    r#"<draw:frame svg:width="2cm" svg:height="2cm" svg:x="2cm" svg:y="2cm"><draw:image xlink:href="Pictures/stairs.png" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#,
    r#"</presentation:notes>"#
);

/// A layer set of a page's own.
const OWN_LAYERS: &str = r#"<draw:layer-set><draw:layer draw:name="layout"/><draw:layer draw:name="background"/><draw:layer draw:name="backgroundobjects"/><draw:layer draw:name="controls"/><draw:layer draw:name="measurelines"/><draw:layer draw:name="Pipes" draw:protected="true"/></draw:layer-set>"#;

/// The drawing-page style, the page layout and the master page that the page `Plan` alone has, wider than the others.
const DP_WIDE: &str = r##"<style:style style:name="Mdp2" style:family="drawing-page"><style:drawing-page-properties draw:fill="solid" draw:fill-color="#e0f0ff"/></style:style>"##;
const PM_WIDE: &str = r#"<style:page-layout style:name="PM2"><style:page-layout-properties fo:margin-top="1cm" fo:margin-bottom="1cm" fo:margin-left="2cm" fo:margin-right="1cm" fo:page-width="42cm" fo:page-height="29.7cm" style:print-orientation="landscape"/></style:page-layout>"#;

const MASTER_WIDE: &str =
    r#"<style:master-page style:name="Wide" style:display-name="Wide sheet" style:page-layout-name="PM2" draw:style-name="Mdp2"/>"#;

/// The kinds of the elements that DiaCraft reads as shapes, tables, pictures and connectors of a page.
const SHAPES: [&str; 6] = ["draw:custom-shape", "draw:frame", "draw:connector", "draw:g", "draw:line", "draw:path"];

/// A drawing whose pages do not all have one master page.
#[derive(Clone)]
struct Sheets {
    /// The automatic styles of `content.xml` beside the shapes'.
    auto: String,
    /// The automatic styles and page layouts of `styles.xml` beside `PM1`, and the master pages beside `Default`.
    layouts: String,
    masters: String,
    pages: String,
    files: Vec<(String, Vec<u8>)>,
}

/// A file as one who reads it follows its names.
struct File<'b> {
    bytes: &'b [u8],
    parts: Parts,
}

impl Sheets {
    /// A drawing of the pages `First`, `Plan` and `Last`, each with a shape of its own. `Plan` has a master page that no other page names.
    fn new() -> Sheets {
        let sheets = Sheets {
            auto: STYLES_OF_PLAN.to_owned(),
            layouts: format!("{DP_WIDE}{PM_WIDE}"),
            masters: MASTER_WIDE.to_owned(),
            pages: String::new(),
            files: vec![("Pictures/crane.png".to_owned(), png(77)), ("Pictures/stairs.png".to_owned(), png(120))],
        };
        sheets.page("First", "Default", &rect("A", (2.0, 3.0, 4.0, 2.0), "")).plan("Wide", "").page(
            "Last",
            "Default",
            &rect("Z", (2.0, 3.0, 4.0, 2.0), ""),
        )
    }

    /// The drawing with another page.
    fn page(mut self, name: &str, master: &str, inside: &str) -> Sheets {
        self.pages += &format!(r#"<draw:page draw:name="{name}" draw:master-page-name="{master}">{inside}</draw:page>"#);
        self
    }

    /// The drawing with the page `Plan` on the master page `master`: two boxes, a connector from one to the other, a picture and a table, and `layers` for a layer set of its own.
    fn plan(mut self, master: &str, layers: &str) -> Sheets {
        let shapes = [
            named(&rect("B", (3.0, 4.0, 4.0, 2.0), "Pump"), "id1"),
            named(&rect("C", (13.0, 4.0, 4.0, 2.0), "Tank"), "id2"),
            glued("K", "id1", "id2", (7.0, 5.0, 13.0, 5.0)),
            r#"<draw:frame draw:style-name="gr1" draw:layer="layout" draw:name="F" svg:width="4cm" svg:height="4cm" svg:x="3cm" svg:y="9cm"><draw:image xlink:href="Pictures/crane.png" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#.to_owned(),
            r#"<draw:frame draw:layer="layout" draw:name="T" svg:width="8cm" svg:height="2cm" svg:x="13cm" svg:y="9cm"><table:table table:name="T1"><table:table-column/><table:table-column/><table:table-row><table:table-cell><text:p>Depth</text:p></table:table-cell><table:table-cell><text:p>12 m</text:p></table:table-cell></table:table-row></table:table></draw:frame>"#.to_owned(),
        ];
        let before = BEFORE_SHAPES.replacen("<office:forms", &format!("{layers}<office:forms"), 1);
        self.pages += &format!(
            r#"<draw:page draw:name="Plan" draw:style-name="dp2" draw:master-page-name="{master}" presentation:use-footer-name="ftr1" ext:note="kept">{before}{}{AFTER_SHAPES}</draw:page>"#,
            shapes.concat()
        );
        self
    }

    fn bytes(&self) -> Vec<u8> {
        let mut drawing = Drawing::new();
        drawing.auto = format!("{GR1}{P1}{}", self.auto);
        drawing.pages.clone_from(&self.pages);
        let with_ns = |xml: String| xml.replacen(NS, &format!("{NS}{MORE_NS}"), 1);
        let styles = with_ns(drawing.styles_xml())
            .replacen("</office:automatic-styles>", &format!("{}</office:automatic-styles>", self.layouts), 1)
            .replacen("</office:master-styles>", &format!("{}</office:master-styles>", self.masters), 1);
        let mut files = vec![
            ("content.xml".to_owned(), with_ns(drawing.content_xml()).into_bytes()),
            ("styles.xml".to_owned(), styles.into_bytes()),
            ("meta.xml".to_owned(), drawing.meta_xml().into_bytes()),
        ];
        files.extend(self.files.iter().cloned());
        package(DRAWING, files)
    }
}

impl File<'_> {
    fn of(bytes: &[u8]) -> File<'_> {
        File { bytes, parts: Parts::of(bytes) }
    }

    /// The elements called `kind` in `part`.
    fn every<'p>(part: &'p El, kind: &str) -> Vec<&'p El> {
        part.elements().flat_map(|el| outermost(el, kind)).collect()
    }

    /// What the attribute `name` with `value` of an element of `part` says: a name is what it leads to.
    fn leads(&self, part: &El, name: &str, value: &str) -> String {
        let said = |found: Option<&El>, part: &El| found.map_or_else(|| format!("no {value}"), |el| format!("({})", self.element(part, el)));
        let of = |kind: &str| Self::every(&self.parts.styles, kind).into_iter().find(|el| attr(el, "style:name") == Some(value));
        match name {
            "draw:master-page-name" => said(of("style:master-page"), &self.parts.styles),
            "style:page-layout-name" => said(of("style:page-layout"), &self.parts.styles),
            "xlink:href" => part_bytes(self.bytes, value).map_or_else(|| format!("no {value}"), |bytes| format!("{bytes:?}")),
            _ if name.ends_with(":style-name") => said(self.parts.style(part, "style:style", value), part),
            _ => value.to_owned(),
        }
    }

    /// `el` of `part` as it says things, but for the shapes of a page or a master page, which are their names.
    fn element(&self, part: &El, el: &El) -> String {
        let is_silent = |name: &str| matches!(name, "style:name" | "style:display-name") || name.starts_with("xmlns") || name.starts_with("diacraft");
        let mut attrs: Vec<String> =
            el.attrs.iter().filter(|(name, _)| !is_silent(name)).map(|(name, value)| format!("{name}={}", self.leads(part, name, value))).collect();
        attrs.sort();
        let holds_shapes = matches!(&*el.name, "draw:page" | "style:master-page");
        let children = el.children.iter().filter_map(|node| match node {
            Node::El(inner) if holds_shapes && SHAPES.contains(&&*inner.name) => attr(inner, "draw:name").map(str::to_owned),
            Node::El(inner) => Some(format!("[{}]", self.element(part, inner))),
            Node::Text(text) => Some(text.clone()),
            _ => None,
        });
        let children: Vec<String> = children.collect();
        format!("{} {} {}", el.name, attrs.join(" "), children.join(" "))
    }

    /// What each page says, in order.
    fn pages(&self) -> Vec<String> {
        Self::every(&self.parts.content, "draw:page").into_iter().map(|page| self.element(&self.parts.content, page)).collect()
    }

    /// What each master page that holds shapes says, in order.
    fn backgrounds(&self) -> Vec<String> {
        let masters = Self::every(&self.parts.styles, "style:master-page");
        let holds_shapes = |master: &&El| master.elements().any(|el| SHAPES.contains(&&*el.name));
        masters.into_iter().filter(holds_shapes).map(|master| self.element(&self.parts.styles, master)).collect()
    }

    /// What the page `name` says.
    fn page(&self, name: &str) -> String {
        let pages = Self::every(&self.parts.content, "draw:page");
        let page = pages.into_iter().find(|page| attr(page, "draw:name") == Some(name)).unwrap_or_else(|| panic!("no page {name}"));
        self.element(&self.parts.content, page)
    }

    /// The name of the master page of the page `name`.
    fn master_of(&self, name: &str) -> String {
        let pages = Self::every(&self.parts.content, "draw:page");
        let page = pages.into_iter().find(|page| attr(page, "draw:name") == Some(name)).unwrap_or_else(|| panic!("no page {name}"));
        attr(page, "draw:master-page-name").unwrap().to_owned()
    }

    /// What that master page says.
    fn master_page_of(&self, name: &str) -> String {
        self.leads(&self.parts.content, "draw:master-page-name", &self.master_of(name))
    }
}

/// `shape` with the id `id`, which connectors name it by.
fn named(shape: &str, id: &str) -> String {
    shape.replacen("<draw:custom-shape ", &format!(r#"<draw:custom-shape xml:id="{id}" draw:id="{id}" "#), 1)
}

/// What the pages of `file` say, and then its background pages.
fn whole(file: &[u8]) -> Vec<String> {
    let file = File::of(file);
    let mut said = file.pages();
    said.extend(file.backgrounds());
    said
}

/// The `ID` of the page `name` of the drawing of `s`.
fn page_id(s: &Session, name: &str) -> u32 {
    s.document().unwrap().pages.iter().find(|page| &*page.name == name).unwrap_or_else(|| panic!("no page {name}")).id
}

fn delete(s: &mut Session, page: &str) {
    let id = page_id(s, page);
    run(s, "page.delete", json!({ "id": id }));
}

/// Opens `file`, deletes `pages` and saves; then takes that back and saves, does it again and saves, and takes it back and saves. Each time that they are taken back, the file says all that `file`
/// said of its pages.
#[track_caller]
fn pages_come_back(what: &str, file: &[u8], pages: &[&str]) {
    let first = whole(file);
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", file);
    for page in pages {
        delete(&mut s, page);
    }
    save(&mut s);
    assert!(whole(&dir.read("a.odg")).len() < first.len(), "{what}: the pages are gone");
    for turn in ["the undo", "the redo", "the undo of the redo"] {
        let is_back = turn != "the redo";
        for _ in pages {
            run(&mut s, if is_back { "edit.undo" } else { "edit.redo" }, json!({}));
        }
        let what = format!("{what}, {turn}");
        if is_back {
            assert_eq!(whole(&saved(&mut s, &dir, &what)), first, "{what}");
        } else {
            save(&mut s);
            assert!(whole(&dir.read("a.odg")).len() < first.len(), "{what}");
        }
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
    let back = dir.read("a.odg");
    let names = part_names(&back);
    for part in part_names(file) {
        // A picture that comes back is written under a name of the writer's.
        let is_there = if part.starts_with("Pictures/") {
            let picture = part_bytes(file, &part);
            names.iter().any(|name| part_bytes(&back, name) == picture)
        } else {
            names.contains(&part)
        };
        assert!(is_there, "{what}: {part} is not in {names:?}");
    }
}

#[test]
fn a_page_comes_back_whole_at_its_place() {
    let file = Sheets::new().bytes();
    for pages in [&["First"][..], &["Plan"], &["Last"], &["First", "Plan"], &["Plan", "Last"], &["Last", "First"]] {
        pages_come_back(&pages.join(" and "), &file, pages);
    }
}

#[test]
fn a_page_with_a_layer_set_of_its_own_comes_back() {
    let mut sheets = Sheets::new();
    sheets.pages.clear();
    let mut sheets = sheets.page("First", "Default", "").plan("Wide", OWN_LAYERS);
    sheets.pages = sheets.pages.replacen(r#"draw:layer="layout" draw:name="B""#, r#"draw:layer="Pipes" draw:name="B""#, 1);
    let file = sheets.bytes();
    pages_come_back("a layer set", &file, &["Plan"]);
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &file);
    delete(&mut s, "Plan");
    save(&mut s);
    run(&mut s, "edit.undo", json!({}));
    let bytes = saved(&mut s, &dir, "a layer set");
    assert!(part_of(&bytes, "content.xml").contains(r#"draw:layer="Pipes""#));
    assert!(!part_of(&bytes, "styles.xml").contains("Pipes"), "the layer is the page's, and not the drawing's");
}

/// Pages that hold no shape, and a drawing whose shapes name no style.
#[test]
fn a_page_with_no_shapes_comes_back_with_its_look() {
    for inside in ["", BEFORE_SHAPES, AFTER_SHAPES] {
        let mut sheets = Sheets::new();
        sheets.pages = format!(
            r#"<draw:page draw:name="First" draw:master-page-name="Default"/><draw:page draw:name="Plan" draw:style-name="dp2" draw:master-page-name="Wide">{inside}</draw:page>"#
        );
        pages_come_back(inside, &sheets.bytes(), &["Plan"]);
    }
}

/// A page of the same name was made and saved in between, and taken back with the deletion.
#[test]
fn a_page_comes_back_after_another_had_its_name() {
    let file = Sheets::new().bytes();
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &file);
    delete(&mut s, "Plan");
    save(&mut s);
    run(&mut s, "page.add", json!({ "name": "Plan" }));
    save(&mut s);
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(whole(&saved(&mut s, &dir, "both taken back")), whole(&file));
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// Two pages of one name are refused, whichever of them came back.
#[test]
fn a_page_that_comes_back_beside_another_of_its_name_is_refused() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &Sheets::new().bytes());
    let plan = s.document().unwrap().pages.get(1).unwrap().clone();
    delete(&mut s, "Plan");
    save(&mut s);
    run(&mut s, "page.add", json!({ "name": "Plan" }));
    save(&mut s);
    let back = |doc: &mut diacraft_doc::Document| {
        assert!(doc.pages.insert(1, plan).is_ok());
        Ok(())
    };
    s.edit("the page put back", back).unwrap();
    let words = refused(&mut s);
    assert!(words.contains(Say::PageName.words()), "{words}");
}

/// A copy of the page stands on the page's own master page, whenever it was made.
#[test]
fn a_copy_of_a_page_is_saved_when_the_page_goes_and_comes_back() {
    let file = Sheets::new().bytes();
    let wide = File::of(&file).master_page_of("Plan");
    for steps in [
        &["copy", "delete", "save", "undo"][..],
        &["copy", "save", "delete", "save", "undo"],
        &["delete", "save", "undo", "copy"],
        &["delete", "save", "undo", "save", "copy"],
    ] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &file);
        let mut copy = String::new();
        for step in steps {
            match *step {
                "copy" => {
                    let plan = page_id(&s, "Plan");
                    let made = run(&mut s, "page.duplicate", json!({ "id": plan }));
                    copy = made["name"].as_str().unwrap().to_owned();
                }
                "delete" => delete(&mut s, "Plan"),
                "undo" => drop(run(&mut s, "edit.undo", json!({}))),
                _ => {
                    save(&mut s);
                    if s.document().unwrap().pages.iter().any(|page| *page.name == *copy) {
                        assert_eq!(File::of(&dir.read("a.odg")).master_page_of(&copy), wide, "{steps:?}: the copy alone");
                    }
                }
            }
        }
        let bytes = saved(&mut s, &dir, &format!("{steps:?}"));
        let now = File::of(&bytes);
        assert_eq!(now.page("Plan"), File::of(&file).page("Plan"), "{steps:?}");
        assert_eq!(now.master_page_of(&copy), wide, "{steps:?}");
        assert_eq!(now.pages().len(), 4, "{steps:?}");
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
        // The page and its copy go and come back together.
        delete(&mut s, "Plan");
        delete(&mut s, &copy);
        save(&mut s);
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "edit.undo", json!({}));
        let again = saved(&mut s, &dir, &format!("{steps:?}, both"));
        assert_eq!(whole(&again), whole(&bytes), "{steps:?}, both");
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}

/// The master page that the page was on went from the file, since no page named it any more: the page left was given another size and with it a master page of its own.
#[test]
fn a_page_whose_master_page_went_from_the_file_comes_back_on_it() {
    let mut sheets = Sheets::new();
    sheets.masters = r#"<style:master-page style:name="Blue" style:display-name="Blue sheet" style:page-layout-name="PM1" draw:style-name="Mdp2"><presentation:notes><draw:page-thumbnail svg:width="2cm" svg:height="2cm" svg:x="1cm" svg:y="1cm"/></presentation:notes></style:master-page>"#.to_owned();
    sheets.pages.clear();
    let file = sheets.page("First", "Blue", "").plan("Blue", "").page("Last", "Default", "").bytes();
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &file);
    delete(&mut s, "Plan");
    save(&mut s);
    let first = page_id(&s, "First");
    run(&mut s, "page.size", json!({ "page": first, "width": 11.0, "height": 17.0 }));
    save(&mut s);
    assert!(!part_of(&dir.read("a.odg"), "styles.xml").contains(r#"style:name="Blue""#), "no page names the master page");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    let bytes = saved(&mut s, &dir, "both taken back");
    let now = File::of(&bytes);
    assert_eq!(now.page("Plan"), File::of(&file).page("Plan"));
    assert_eq!(now.master_of("Plan"), "Blue");
    assert_eq!(now.pages().len(), 3);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// A drawing whose page `Plan` shows the background page `Frame`, which has a look and a mark of its own.
fn with_a_background() -> Sheets {
    let mut sheets = Sheets::new();
    let mark = r#"<draw:custom-shape draw:style-name="Mgr1" draw:layer="backgroundobjects" draw:name="Mark" svg:width="4cm" svg:height="1cm" svg:x="2cm" svg:y="2cm"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#;
    sheets.layouts += r##"<style:style style:name="Mdp1" style:family="drawing-page"><style:drawing-page-properties draw:fill="none"/></style:style><style:style style:name="Mgr1" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#999999"/></style:style>"##;
    sheets.masters = format!(
        r#"<style:master-page style:name="Plain" style:page-layout-name="PM1" draw:style-name="Mdp1"/><style:master-page style:name="Wide" style:display-name="Frame" style:page-layout-name="PM2" draw:style-name="Mdp2" ext:note="frame">{mark}<presentation:notes><draw:page-thumbnail svg:width="2cm" svg:height="2cm" svg:x="1cm" svg:y="1cm"/></presentation:notes></style:master-page>"#
    );
    sheets
}

#[test]
fn a_background_page_comes_back_with_its_look() {
    let file = with_a_background().bytes();
    for pages in [&["Frame"][..], &["Plan"], &["Plan", "Frame"], &["Frame", "Plan"], &["First", "Frame", "Last"]] {
        pages_come_back(&pages.join(" and "), &file, pages);
    }
}

/// A page that was made a background page and saved is a page again.
#[test]
fn a_page_that_was_a_background_page_for_a_save_comes_back_whole() {
    let file = Sheets::new().bytes();
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &file);
    let plan = page_id(&s, "Plan");
    run(&mut s, "page.type", json!({ "page": plan, "type": "background" }));
    save(&mut s);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(whole(&saved(&mut s, &dir, "a page again")), whole(&file));
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// The page was changed before it was deleted, and a save came between.
#[test]
fn a_page_that_was_changed_comes_back_as_it_was_changed() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &Sheets::new().bytes());
    let plan = page_id(&s, "Plan");
    run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": plan, "x": 4.0, "y": 2.0 }));
    run(&mut s, "page.rename", json!({ "id": plan, "name": "New plan" }));
    run(&mut s, "page.size", json!({ "page": plan, "width": 11.0, "height": 17.0 }));
    let changed = whole(&saved(&mut s, &dir, "the changes"));
    delete(&mut s, "New plan");
    save(&mut s);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(whole(&saved(&mut s, &dir, "the undo")), changed);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}
