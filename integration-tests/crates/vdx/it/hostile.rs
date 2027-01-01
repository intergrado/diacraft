//! The limits: a file past one is refused or cut, and never costs more than it is long. Nothing here looks at a clock.

use diacraft_doc::RowKey;
use diacraft_vdx::{Error, Limits, read, sniff};

use crate::support::{document, open, refused, row, shape, shapes, value, with_shapes};

pub(crate) fn nested(levels: usize, inside: &str) -> String {
    let mut body = inside.to_owned();
    for level in (1..=levels).rev() {
        body = format!("<Shape ID='{level}' Type='Group'>{body}</Shape>");
        if level > 1 {
            body = format!("<Shapes>{body}</Shapes>");
        }
    }
    with_shapes("", &body)
}

/// The levels of groups.
#[test]
fn groups_nest_as_deep_as_files_do_and_no_deeper_than_a_read_goes() {
    let opened = open(&nested(28, "<XForm><PinX>1</PinX></XForm>"));
    let mut at = opened.top(1).clone();
    while let Some(next) = at.children.get(0).cloned() {
        at = next;
    }
    assert_eq!((at.id, value(at.sheet.cell("PinX"))), (28, Some("1")));
    open(&nested(64, ""));
    assert!(refused(&nested(65, "")).contains("more than 64 groups inside one another"));
    assert!(refused(&nested(300, "")).contains("levels of nested elements"));
}

/// A long attribute, a long text and a large index.
#[test]
fn a_long_attribute_is_refused_a_long_text_is_cut_and_a_large_index_is_one_row() {
    let formula = format!("<XForm><PinX F='{}'>1</PinX></XForm>", "1".repeat(2 * 1024 * 1024));
    assert!(refused(&with_shapes("", &format!("<Shape ID='1'>{formula}</Shape>"))).contains("bytes in one attribute"));
    let most = 1024 * 1024;
    let opened = shape(&format!("<Text>{}</Text>", "\u{e9}".repeat(most)));
    assert_eq!(opened.top(1).text.as_ref().unwrap().parts.len(), 1);
    opened.counted(&[]);
    let opened = shapes(&format!("<Shape ID='1' Type='Shape' NameU='Long'><Text>{}<cp IX='0'/>b</Text></Shape>", "a".repeat(17 * most)));
    let length: usize = opened
        .top(1)
        .text
        .as_ref()
        .unwrap()
        .parts
        .iter()
        .map(|part| if let diacraft_doc::TextPart::Chars(text) = part { text.len() } else { 0 })
        .sum();
    assert_eq!(length, most);
    opened.counted(&[("vdx_text_cut", 1, &["Long"])]);
    let opened = shape(&format!("<User NameU='u'><Value Unit='STR'>{}</Value></User>", "\u{e9}".repeat(most)));
    let held = value(row(opened.sheet(), "User", &RowKey::name("u")).cells.get("Value")).unwrap();
    assert_eq!(held.len(), most);
    opened.counted(&[("vdx_text_cut", 1, &["Value"])]);
    let opened = shape("<Scratch IX='4000000000'><X>1</X></Scratch>");
    assert_eq!(opened.sheet().sections[0].rows.len(), 1);
    assert_eq!(value(row(opened.sheet(), "Scratch", &RowKey::Ix(4_000_000_000)).cells.get("X")), Some("1"));
}

/// Many instances of a large master are told and not filled in.
#[test]
fn instances_of_a_large_master_make_no_shapes() {
    let members: String = (2..10_002).map(|id| format!("<Shape ID='{id}'/>")).collect();
    let masters = format!(
        "<Masters><Master ID='0' NameU='Big'><Shapes><Shape ID='1' Type='Group'><Shapes>{members}</Shapes></Shape></Shapes></Master></Masters>"
    );
    let instances: String = (1..=300).map(|id| format!("<Shape ID='{id}' Master='0'/>")).collect();
    let opened = open(&with_shapes(&masters, &instances));
    assert_eq!(opened.page().shapes.len(), 300);
    opened.counted(&[("vdx_instance_sparse", 300, &["Big"])]);
}

/// Each limit refuses the file that passes it by one, and not the one at it.
#[test]
fn every_limit_is_held() {
    let at = |limits: Limits, xml: &str| read(xml.as_bytes(), &limits).map(|_| ());
    let words = |result: Result<(), Error>| result.unwrap_err().to_string();
    let default = Limits::default;
    let two = with_shapes("", "<Shape ID='1'/><Shape ID='2'/>");
    assert!(at(Limits { shapes: 2, ..default() }, &two).is_ok());
    assert!(words(at(Limits { shapes: 1, ..default() }, &two)).contains("more than 1 shapes"));
    let pages = document("<Pages><Page ID='1'/><Page ID='2'/></Pages>");
    assert!(at(Limits { pages: 2, ..default() }, &pages).is_ok());
    assert!(words(at(Limits { pages: 1, ..default() }, &pages)).contains("more than 1 pages"));
    let masters = document("<Masters><Master ID='1'/><Master ID='2'/></Masters>");
    assert!(at(Limits { masters: 2, ..default() }, &masters).is_ok());
    assert!(words(at(Limits { masters: 1, ..default() }, &masters)).contains("more than 1 masters"));
    let styles = document("<StyleSheets><StyleSheet ID='1'/><StyleSheet ID='2'/></StyleSheets>");
    assert!(at(Limits { styles: 3, ..default() }, &styles).is_ok(), "the drawing's own style is one");
    assert!(words(at(Limits { styles: 2, ..default() }, &styles)).contains("more than 2 styles"));
    let cells = with_shapes("", "<Shape ID='1'><XForm><PinX>1</PinX><PinY>1</PinY></XForm></Shape>");
    assert!(at(Limits { cells: 6, ..default() }, &cells).is_ok(), "the two pins and the four cells that a shape with no size gets");
    assert!(words(at(Limits { cells: 5, ..default() }, &cells)).contains("more than 5 cells"));
    assert!(words(at(Limits { xml_items: 5, ..default() }, &cells)).contains("more than 5 XML items"));
    assert!(words(at(Limits { input_bytes: 10, ..default() }, &cells)).contains("more than 10 bytes"));
}

/// The sides put in for a page whose sheet leaves them out are cells of the drawing, which the limit of cells counts.
#[test]
fn the_sides_put_in_for_a_page_are_counted_as_cells() {
    let xml = document("<Pages><Page ID='0'><PageSheet><PageProps><PageScale>1</PageScale></PageProps></PageSheet></Page></Pages>");
    let at = |cells| read(xml.as_bytes(), &Limits { cells, ..Limits::default() }).map(|_| ()).map_err(|error| error.to_string());
    assert_eq!(at(3), Ok(()), "the scale and the two sides");
    assert_eq!(at(2), Err("the file holds more than 2 cells".to_owned()));
}

/// A read holds no more than it is given, and says so where it cannot.
#[test]
fn a_read_with_no_memory_is_refused_before_a_tree_is_made() {
    let xml = with_shapes("", "<Shape ID='1'><XForm><PinX F='1+1'>2</PinX></XForm><Text>text</Text></Shape>");
    let with = |memory: u64| read(xml.as_bytes(), &Limits { memory, ..Limits::default() });
    for memory in [0, xml.len() as u64, 4_000, 8_000] {
        assert!(matches!(with(memory), Err(Error::NoRoom)), "{memory}");
    }
    assert!(with(200_000).is_ok());
}

/// Pictures past the limit of one, and of all of them, are left out one by one.
#[test]
fn pictures_past_the_limits_are_left_out_and_told() {
    let icon = |id: u32| format!("<Master ID='{id}'><Icon>AAABAAEA</Icon></Master>");
    let xml = document(&format!("<Masters>{}{}</Masters>", icon(1), icon(2)));
    let icons = |limits: Limits| {
        let (doc, report) = read(xml.as_bytes(), &limits).unwrap().into_parts();
        (doc.masters.iter().filter(|master| master.icon.is_some()).count(), report.count("vdx_binary_invalid"))
    };
    assert_eq!(icons(Limits::default()), (2, 0));
    assert_eq!(icons(Limits { binary_bytes: 5, ..Limits::default() }), (0, 2));
    assert_eq!(icons(Limits { all_binary_bytes: 6, ..Limits::default() }), (1, 1));
}

/// An element may declare as many prefixes as any writer does, and not a million.
#[test]
fn a_crowd_of_prefixes_on_one_element_is_refused() {
    let declared: String = (0..2_000).map(|n| format!(" xmlns:p{n}='urn:p'")).collect();
    assert!(refused(&document(&format!("<Pages{declared}/>"))).contains("namespace prefixes"));
}

/// Damage anywhere gives an answer: every cut of a file, and every byte of it changed.
#[test]
fn no_cut_and_no_changed_byte_makes_a_read_fail_to_answer() {
    let xml = with_shapes(
        "<Colors><ColorEntry IX='2' RGB='#123456'/></Colors><FaceNames><FaceName ID='4' Name='S'/></FaceNames>",
        "<Shape ID='1' Type='Foreign'><ForeignData ForeignType='Bitmap'>KAAAAAEAAAABAAAA</ForeignData><Char IX='0'><Font>4</Font></Char><Tabs><Tab IX='1'><Position>1</Position></Tab></Tabs>\
         <Geom IX='0'><MoveTo IX='1'><X F='Width*1'>0</X></MoveTo></Geom><Text><cp IX='0'/>a</Text></Shape>",
    );
    let bytes = xml.as_bytes();
    for end in 0..bytes.len() {
        let cut = &bytes[..end];
        let _ = sniff(cut);
        assert!(read(cut, &Limits::default()).is_err(), "cut at {end}");
    }
    for at in 0..bytes.len() {
        for value in [0, b'<', b'\'', 0xFF, b'9'] {
            let mut changed = bytes.to_vec();
            changed[at] = value;
            let _ = read(&changed, &Limits::default());
        }
    }
}
