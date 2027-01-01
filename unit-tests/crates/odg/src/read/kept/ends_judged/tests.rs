//! Which kept markers go when a drawing is written as an `.odg`: those read as another line end than the shape or the style sheet shows, and no other.
//!
//! Each drawing is read from markup, so that its markers and their stamps are the reader's own. [`Judged::showing`] then puts other line ends into the cells **and stamps the marker by them**, which is what a
//! drawing holds that a DiaCraft with another rule read.

use diacraft_doc::{Cell, CellName, Master, RawElement};

use super::*;
use crate::Limits;

/// Two markers of another program: a ring, which is read as line end 20 where it is centred and as 41 where it is not, and a triangle as long as wide, which is read as 4.
const MARKERS: &str = concat!(
    r#"<draw:marker draw:name="Ring" svg:viewBox="0 0 20 20" svg:d="M10 0a10 10 0 1 0 0.01 0zM10 4a6 6 0 1 1 -0.01 0z"/>"#,
    r#"<draw:marker draw:name="Even" svg:viewBox="0 0 20 20" svg:d="M10 0L0 20h20z"/>"#
);

/// A ring at the begin, centred, and the triangle at the end.
const RING_AND_EVEN: &str = concat!(
    r#"draw:marker-start="Ring" draw:marker-start-width="0.5cm" draw:marker-start-center="true" "#,
    r#"draw:marker-end="Even" draw:marker-end-width="0.26cm""#
);

/// A drawing with one line, judged.
struct Judged(Document);

impl Judged {
    /// The drawing whose common style `Ended` has the graphic properties `common` and whose line, in a group, has the automatic style `g1` with `own` and follows it.
    fn read(common: &str, own: &str) -> Judged {
        let file = format!(
            concat!(
                r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
                r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
                r#"office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3"><office:styles>{markers}"#,
                r#"<style:style style:name="Ended" style:family="graphic"><style:graphic-properties svg:stroke-width="0.05cm" {common}/></style:style></office:styles>"#,
                r#"<office:automatic-styles><style:style style:name="g1" style:family="graphic" style:parent-style-name="Ended">"#,
                r#"<style:graphic-properties {own}/></style:style></office:automatic-styles><office:body><office:drawing><draw:page draw:name="Page1"><draw:g>"#,
                r#"<draw:line draw:style-name="g1" svg:x1="2cm" svg:y1="2cm" svg:x2="8cm" svg:y2="2cm"/></draw:g></draw:page></office:drawing></office:body></office:document>"#
            ),
            markers = MARKERS,
            common = common,
            own = own
        );
        Judged(crate::read(file.as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("not read: {e}")).0)
    }

    /// The line in the group of the page.
    fn line(&self) -> &Shape {
        self.0.pages.get(0).unwrap().shapes.get(0).unwrap().children.get(0).unwrap()
    }

    /// The same, to change.
    fn line_mut(&mut self) -> &mut Shape {
        shape_mut(&mut Arc::make_mut(self.0.pages.get_mut(0).unwrap()).shapes, &[0, 0]).unwrap()
    }

    /// The style sheet `Ended`.
    fn style(&self) -> &diacraft_doc::Style {
        self.0.styles.iter().find(|style| style.name.as_deref() == Some("Ended")).unwrap()
    }

    /// The same, to change.
    fn style_mut(&mut self) -> &mut diacraft_doc::Style {
        let at = self.0.styles.iter().position(|style| style.name.as_deref() == Some("Ended")).unwrap();
        Arc::make_mut(self.0.styles.get_mut(at).unwrap())
    }

    /// The drawing as a DiaCraft that read each marker as the line end 4 left it, in the line and in the style sheet. That one kept the flag that centres the begin in two places more: in the automatic style of
    /// the line, and among what no cell holds of the style sheet.
    fn showing_4(mut self) -> Judged {
        let line = self.line_mut();
        let odf = &mut line.ext.make_mut().odf;
        show_4(Arc::make_mut(&mut line.sheet), &mut odf.held);
        if is_centred(&odf.held) {
            let attrs = RawAttrs::from_pairs([("draw:marker-start-center", "true"), ("svg:stroke-linejoin", "round")]);
            let properties = RawElement { name: Arc::from("style:graphic-properties"), attrs, children: Vec::new() };
            let element = RawElement { name: Arc::from("style:style"), attrs: RawAttrs::new(), children: vec![RawNode::Element(properties)] };
            let kept = KeptStyle { family: Arc::from("auto:graphic"), name: Arc::from("g1"), element: Arc::new(element) };
            self.0.ext.make_mut().odf.styles.push(kept);
        }
        let ended = self.style_mut();
        let odf = &mut ended.ext.make_mut().odf;
        show_4(Arc::make_mut(&mut ended.sheet), &mut odf.held);
        if is_centred(&odf.held) {
            let of = |name: &str| format!("style:graphic-properties/draw:{name}");
            odf.unmapped = RawAttrs::from_pairs([(of("marker-start-center"), "true"), (of("fit-to-size"), "false")]);
        }
        self
    }

    /// The drawing as it is written.
    fn written(self) -> Judged {
        Judged(with_ends_as_shown(&self.0).unwrap_or(self.0))
    }

    /// The markers the line keeps.
    fn of_line(&self) -> Vec<&str> {
        self.line().ext.get().map(|kept| markers_of(&kept.odf.held)).unwrap_or_default()
    }

    /// The markers the style sheet keeps.
    fn of_style(&self) -> Vec<&str> {
        self.style().ext.get().map(|kept| markers_of(&kept.odf.held)).unwrap_or_default()
    }

    /// What the kept automatic style of the line says of its graphic properties: the names of the attributes.
    fn said_by_the_style(&self) -> Vec<&str> {
        let own = self.0.ext.get().unwrap().odf.styles.iter().find(|style| &*style.name == "g1").unwrap();
        let Some(RawNode::Element(properties)) = own.element.children.first() else { panic!("the style has properties") };
        properties.attrs.iter().map(|(name, _)| name).collect()
    }

    /// What no cell holds of the style sheet: the names of the attributes.
    fn unmapped(&self) -> Vec<&str> {
        self.style().ext.get().unwrap().odf.unmapped.iter().map(|(name, _)| name).collect()
    }
}

/// Puts the line end 4 of size 2 at each end of `sheet` that `held` keeps a marker for, and stamps the marker by it.
fn show_4(sheet: &mut Sheet, held: &mut [Held]) {
    for (end, arrow, [marker, ..]) in ENDS {
        for entry in held.iter_mut().filter(|entry| is_marker(entry, marker)) {
            sheet.cells.insert(CellName::new(arrow), Cell::number(4.0));
            sheet.cells.insert(CellName::new(&format!("{arrow}Size")), Cell::number(2.0));
            entry.stamp = Value::ForeignMarker(end).stamp(sheet);
        }
    }
}

/// Whether `held` keeps a marker of the begin that is centred.
fn is_centred(held: &[Held]) -> bool {
    held.iter().any(|entry| entry.attrs.get("draw:marker-start-center") == Some("true"))
}

/// The names of the markers that `held` keeps, begin first.
fn markers_of(held: &[Held]) -> Vec<&str> {
    ENDS.iter().filter_map(|(_, _, [marker, ..])| held.iter().find_map(|entry| entry.attrs.get(marker))).collect()
}

/// The marker read as another line end goes, with the flag that centres it in the kept style. The other end of the same line keeps its marker.
#[test]
fn a_marker_read_as_another_line_end_goes_and_the_one_at_the_other_end_stays() {
    let old = Judged::read("", RING_AND_EVEN).showing_4();
    assert_eq!((old.of_line(), old.said_by_the_style().len()), (vec!["Ring", "Even"], 2), "the premise");
    let written = old.written();
    assert_eq!((written.of_line(), written.said_by_the_style()), (vec!["Even"], vec!["svg:stroke-linejoin"]));
}

/// What this DiaCraft read itself is as it was, every cell and every kept thing.
#[test]
fn a_drawing_that_this_diacraft_read_is_left_whole() {
    for (common, own) in
        [("", RING_AND_EVEN), (RING_AND_EVEN, ""), (RING_AND_EVEN, RING_AND_EVEN), (RING_AND_EVEN, r#"draw:marker-start-center="false""#)]
    {
        assert!(with_ends_as_shown(&Judged::read(common, own).0).is_none(), "{common} | {own}");
    }
}

/// A style sheet is judged as a shape is, and its flag stands among what no cell holds of it.
#[test]
fn the_marker_of_a_style_sheet_goes_with_its_flag() {
    let old = Judged::read(RING_AND_EVEN, "").showing_4();
    assert_eq!((old.of_style(), old.unmapped().len()), (vec!["Ring", "Even"], 2), "the premise");
    let written = old.written();
    assert_eq!((written.of_style(), written.unmapped()), (vec!["Even"], vec!["style:graphic-properties/draw:fit-to-size"]));
}

/// The shapes of a master are judged as those of a page.
#[test]
fn the_marker_of_a_shape_of_a_master_goes() {
    let mut old = Judged::read("", RING_AND_EVEN).showing_4();
    let page = Arc::make_mut(old.0.pages.get_mut(0).unwrap());
    let shapes = std::mem::take(&mut page.shapes);
    old.0.masters.push(Arc::new(Master { id: 7, shapes, ..Master::default() }));
    let written = old.written();
    let line = written.0.masters.get(0).unwrap().shapes.get(0).unwrap().children.get(0).unwrap();
    assert_eq!(markers_of(&line.ext.get().unwrap().odf.held), ["Even"]);
    assert_eq!(written.said_by_the_style(), ["svg:stroke-linejoin"]);
}

/// A person who gave the line another end since has a marker whose stamp says so: a save passes it over already, and it stays as it is.
#[test]
fn a_marker_whose_cells_were_changed_since_is_not_judged() {
    let mut old = Judged::read("", RING_AND_EVEN).showing_4();
    let sheet = Arc::make_mut(&mut old.line_mut().sheet);
    sheet.cells.insert(CellName::new("BeginArrow"), Cell::number(13.0));
    assert!(with_ends_as_shown(&old.0).is_none());
}

/// A size alone that differs is none of this: the size stands in DiaCraft's data beside the marker.
#[test]
fn a_marker_of_another_size_alone_stays() {
    let mut old = Judged::read("", RING_AND_EVEN);
    let line = old.line_mut();
    let sheet = Arc::make_mut(&mut line.sheet);
    sheet.cells.insert(CellName::new("BeginArrowSize"), Cell::number(2.0));
    let stamp = Value::ForeignMarker(End::Begin).stamp(sheet);
    line.ext.make_mut().odf.held.iter_mut().find(|entry| is_marker(entry, "draw:marker-start")).unwrap().stamp = stamp;
    assert_eq!(old.written().of_line(), ["Ring", "Even"]);
}

/// What an end leaves unsaid can stand in the style above it: a marker with no width beside no line end, and one that does not say whether it is centred beside either number, are not judged. One beside a
/// number that neither gives is, and so is one whose own width draws nothing.
#[test]
fn what_a_marker_leaves_unsaid_is_not_judged() {
    let cases = [
        (r#"draw:marker-start="Ring""#, 0.0, true),
        (r#"draw:marker-start="Ring""#, 4.0, false),
        (r#"draw:marker-start="Ring" draw:marker-start-width="0.5cm""#, 20.0, true),
        (r#"draw:marker-start="Ring" draw:marker-start-width="0.5cm""#, 41.0, true),
        (r#"draw:marker-start="Ring" draw:marker-start-width="0.5cm""#, 0.0, false),
        (r#"draw:marker-start="Ring" draw:marker-start-width="0.5cm" draw:marker-start-center="true""#, 41.0, false),
        (r#"draw:marker-start="Ring" draw:marker-start-width="0.5cm" draw:marker-start-center="false""#, 41.0, true),
        (r#"draw:marker-start="Ring" draw:marker-start-width="0cm""#, 0.0, true),
        (r#"draw:marker-start="Ring" draw:marker-start-width="0cm""#, 20.0, false),
    ];
    for (own, shown, stays) in cases {
        let mut old = Judged::read("", own);
        let line = old.line_mut();
        let sheet = Arc::make_mut(&mut line.sheet);
        sheet.cells.insert(CellName::new("BeginArrow"), Cell::number(shown));
        let stamp = Value::ForeignMarker(End::Begin).stamp(sheet);
        line.ext.make_mut().odf.held.iter_mut().find(|entry| is_marker(entry, "draw:marker-start")).unwrap().stamp = stamp;
        assert_eq!(old.written().of_line() == ["Ring"], stays, "{own} beside {shown}");
    }
}

/// A line whose own cells do not say its end shows that of its style.
#[test]
fn a_cell_that_the_line_does_not_hold_is_that_of_its_style() {
    for (of_the_style, stays) in [(20.0, true), (4.0, false)] {
        let mut old = Judged::read(RING_AND_EVEN, RING_AND_EVEN);
        let line = old.line_mut();
        let sheet = Arc::make_mut(&mut line.sheet);
        for cell in ["BeginArrow", "BeginArrowSize"] {
            sheet.cells.remove(cell);
        }
        let stamp = Value::ForeignMarker(End::Begin).stamp(sheet);
        line.ext.make_mut().odf.held.iter_mut().find(|entry| is_marker(entry, "draw:marker-start")).unwrap().stamp = stamp;
        Arc::make_mut(&mut old.style_mut().sheet).cells.insert(CellName::new("BeginArrow"), Cell::number(of_the_style));
        assert_eq!(old.written().of_line().contains(&"Ring"), stays, "the style shows {of_the_style}");
    }
}

/// A marker that the drawing does not hold was read as no line end by every DiaCraft, and cannot be measured: it stays.
#[test]
fn a_marker_with_no_definition_stays() {
    let mut old = Judged::read("", RING_AND_EVEN).showing_4();
    old.0.ext.make_mut().odf.definitions.retain(|marker| &*marker.name != "Ring");
    assert_eq!(old.written().of_line(), ["Ring", "Even"]);
}
