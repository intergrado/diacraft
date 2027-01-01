//! `cargo fuzz run clipboard_fragment`: the shapes format of the clipboard, which is pasted data and another program's. The first byte picks what
//! the rest is: the whole input as it is; the meta block of a good fragment (which names the drawing it came from); its package. In all but the
//! first the lengths and the checksum are made right, so that the reader past the header is explored. The properties: the part the header delimits is a part of the input; a read ends in an error in words or in a fragment that holds the format's
//! caps, that writes (or is refused for a limit) and reads back equal, source and all; the source alone (`source_of`) is what the whole read names; the copy a
//! web page takes (`for_web_page`) names none, no settings of another program and no object, and is the same shapes where there were none. Nothing panics, and nothing is read
//! that the header does not name.
//!
//! The recipe of a run by hand is in `docs/testing.md` ("How a target is run by hand"); no corpus is committed.
#![no_main]

use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, Document, ForeignData, Master, Media, Page, RawAttrs, RawElement, RawNode, RowKey, SectionKey, Shape, ShapeList, ShapeType, Value,
};
use diacraft_native::Limits;
use diacraft_native::fragment::{self, Entry, Fragment, HEADER_BYTES, Lifted, MasterIdentity};
use libfuzzer_sys::fuzz_target;

/// The path the seed names.
const SOURCE: &str = "/home/a/plan.diacraft";

/// An element as written, with its attributes and what it holds.
fn element(name: &str, attrs: &[(&str, &str)], children: Vec<RawElement>) -> RawElement {
    let children = children.into_iter().map(RawNode::Element).collect();
    RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children }
}

/// The values of a simulation that a fragment of process steps holds: a scenario with a time of the first shape and a need of one resource on it, and that resource.
fn simulation() -> Vec<RawNode> {
    let time = element("bpsim:NumericParameter", &[("value", "60"), ("timeUnit", "min")], Vec::new());
    let time = element("bpsim:TimeParameters", &[], vec![element("bpsim:ProcessingTime", &[], vec![time])]);
    let need = element("bpsim:ExpressionParameter", &[("value", "bpsim:getResource('r1',1)")], Vec::new());
    let need = element("bpsim:ResourceParameters", &[], vec![element("bpsim:Selection", &[], vec![need])]);
    let scenario = element(
        "bpsim:Scenario",
        &[("id", "S1"), ("name", "Two clerks")],
        vec![
            element("bpsim:ScenarioParameters", &[("baseTimeUnit", "min")], Vec::new()),
            element("bpsim:ElementParameters", &[("elementRef", "p0.s1")], vec![time]),
            element("bpsim:ElementParameters", &[("elementRef", "p0.s1.r1")], vec![need]),
        ],
    );
    let data = element("bpsim:BPSimData", &[("xmlns:bpsim", "http://www.bpsim.org/schemas/2.0")], vec![scenario]);
    let resource = element("dc:resource", &[("n", "1"), ("name", "Clerk"), ("kind", "role")], Vec::new());
    vec![RawNode::Element(data), RawNode::Element(resource)]
}

/// The key of the seed's entry.
const KEY: &str = "0123456789abcdef";

/// The settings of another program that a fragment of process steps holds: one entry that a row of the first shape names.
fn settings() -> Vec<RawNode> {
    let attributes = element("attributes", &[("xmlns:acme", "urn:example:acme"), ("acme:topic", "ship")], Vec::new());
    let part = element("part", &[("of", "element")], vec![attributes]);
    let entry = element("entry", &[("xmlns", "urn:app.diacraft:extension"), ("key", KEY)], vec![part]);
    vec![RawNode::Element(entry)]
}

/// Whether a shape of the page or of a master of `doc` names an entry.
fn names_an_entry(doc: &Document) -> bool {
    let mut shapes = doc.pages.iter().flat_map(|page| page.shapes.walk()).chain(doc.masters.iter().flat_map(|master| master.shapes.walk()));
    shapes.any(|(shape, _)| {
        let section = shape.sheet.section(&SectionKey::new("User", None));
        let row = section.and_then(|section| section.row(&RowKey::name(fragment::SETTINGS_ROW))).filter(|row| !row.del);
        row.and_then(|row| row.cells.get("Value")).and_then(Cell::constant_text).is_some_and(fragment::is_settings_key)
    })
}

/// A fragment of a master, two shapes that show one picture, a lifted entry, the values of a simulation and the settings of a shape, naming [`SOURCE`].
fn seed() -> Vec<u8> {
    let bytes: Arc<[u8]> = Arc::from(vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3]);
    let media = Arc::new(Media { part: Arc::from("media/image1.png"), content_type: Arc::from("image/png"), bytes });
    let picture = |id| {
        let foreign =
            ForeignData { attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]), picture: Some(Arc::clone(&media)), ..ForeignData::default() };
        Arc::new(Shape { id, kind: ShapeType::Foreign, foreign: Some(Arc::new(foreign)), ..Shape::default() })
    };
    let master = Master { id: 3, shapes: ShapeList::from_vec(vec![Arc::new(Shape::new(5))]), ..Master::default() };
    let mut document = Document::empty();
    assert!(document.set_diacraft_child_as_given("simulation", Some(simulation())));
    assert!(document.set_diacraft_child_as_given(fragment::SETTINGS_CHILD, Some(settings())));
    document.masters.push(Arc::new(master));
    let mut page = Page::new(1, "Clipboard");
    let mut instance = Shape::new(1);
    instance.master = Some(3);
    let row = CellAddr::in_row("User", None, RowKey::name(fragment::SETTINGS_ROW), "Value");
    Arc::make_mut(&mut instance.sheet).set_cell(&row, Cell::constant(Value::from_text(KEY)).with_unit("STR")).expect("the seed's row is set");
    page.shapes = ShapeList::from_vec(vec![Arc::new(instance), picture(2), picture(4)]);
    document.pages.push(Arc::new(page));
    let lift = Lifted { angle: 1.0, flip_x: true, flip_y: false, dx: 0.5, dy: 2.0 };
    let made = Fragment {
        document,
        bounds: [0.0, 0.0, 4.0, 4.0],
        entries: vec![Entry::default(), Entry { lift: Some(lift), leaves: vec![9] }, Entry::default()],
        masters: vec![MasterIdentity { id: 3, unique_is_unique: true, base_is_unique: false }],
        source: Some(SOURCE.to_owned()),
    };
    fragment::encode(&made).expect("the seed is written")
}

/// A fragment of `version` holding `meta` and `package`, the lengths and the checksum right.
fn build(version: u16, meta: &[u8], package: &[u8]) -> Vec<u8> {
    let mut body = meta.to_vec();
    body.extend_from_slice(package);
    let mut out = fragment::MAGIC.to_vec();
    out.extend_from_slice(&version.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out.extend_from_slice(&(meta.len() as u32).to_le_bytes());
    out.extend_from_slice(&(package.len() as u32).to_le_bytes());
    out.extend_from_slice(&crc32fast::hash(&body).to_le_bytes());
    out.extend_from_slice(&body);
    out
}

/// The seed with `meta` or `package` in place of its own, the lengths and the checksum right.
fn with(meta: Option<&[u8]>, package: Option<&[u8]>) -> Vec<u8> {
    let seed = seed();
    let meta_length = u32::from_le_bytes([seed[12], seed[13], seed[14], seed[15]]) as usize;
    let own_meta = &seed[HEADER_BYTES..HEADER_BYTES + meta_length];
    let own_package = &seed[HEADER_BYTES + meta_length..];
    build(fragment::VERSION, meta.unwrap_or(own_meta), package.unwrap_or(own_package))
}

fn small() -> Limits {
    let mut limits = fragment::limits();
    limits.max_file_bytes = 4 << 20;
    limits.max_memory = 256 << 20;
    limits.container.max_package_bytes = 2 << 20;
    limits.container.xml.max_nodes = 200_000;
    limits
}

fuzz_target!(|data: &[u8]| {
    let Some((first, rest)) = data.split_first() else { return };
    let bytes = match first % 3 {
        0 => rest.to_vec(),
        1 => with(Some(rest), None),
        _ => with(None, Some(rest)),
    };
    if let Ok(held) = fragment::delimited(&bytes) {
        assert!(held.len() <= bytes.len() && bytes.starts_with(held));
    }
    let source = fragment::source_of(&bytes);
    if let Err(e) = &source {
        assert!(!e.to_string().is_empty());
    }
    let web = fragment::for_web_page(&bytes);
    if let Ok(web) = &web {
        assert!(!matches!(fragment::source_of(web), Ok(Some(_))), "the web page's copy names no file");
    }
    match fragment::decode(&bytes, &small()) {
        Ok(read) => {
            assert!(matches!(&source, Ok(named) if *named == read.source), "the source alone is what the whole read names");
            if let Ok(web) = &web {
                // A copy that had settings is written anew, so its package may be larger than the one it was read from.
                let back = fragment::decode(web, &fragment::limits()).expect("the web page's copy of a fragment that reads, reads");
                assert!(back.source.is_none() && back.entries == read.entries);
                assert!(!names_an_entry(&back.document), "the web page's copy names no settings");
                assert!(back.document.parts.is_empty() && back.document.vsdx.is_none(), "the web page's copy holds no object");
                let objects = !read.document.parts.is_empty() || read.document.vsdx.is_some();
                if !objects && read.document.diacraft_child_as_given(fragment::SETTINGS_CHILD).is_none() && !names_an_entry(&read.document) {
                    assert!(back.document.pages == read.document.pages);
                }
            }
            let again = fragment::encode(&read).unwrap_or_else(|e| panic!("a fragment that reads must write: {e}"));
            let back = fragment::decode(&again, &fragment::limits()).unwrap_or_else(|e| panic!("a fragment DiaCraft wrote must read back: {e}"));
            assert!(back.entries == read.entries && back.masters == read.masters && back.document.pages == read.document.pages);
            assert_eq!(back.source, read.source);
        }
        Err(e) => assert!(!e.to_string().is_empty()),
    }
});
