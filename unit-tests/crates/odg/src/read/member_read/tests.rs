//! What the read for a writer gives of the shapes that it lets go of.

use std::sync::Arc;

use diacraft_doc::{CellName, MAX_CELLS_PER_CONTAINER, Shape};

use super::*;
use crate::error::LimitKind;
use crate::index::{ITEM_BYTES, PageShapes, PageSource, TREE_ALONE_BYTES};
use crate::read::read_unscaled_partial;

/// A flat drawing of `count` groups, each a rectangle and a member whose pin is a formula, with words and a dozen cells of its own in DiaCraft's data.
fn groups(count: u32) -> String {
    let cells: String = (1..=12).map(|n| format!("&lt;Cell N=&quot;Own{n}&quot; V=&quot;{n}&quot;/>")).collect();
    let style = |k: u32| {
        format!(
            concat!(
                r#"<style:style style:name="s{k}" style:family="graphic"><style:graphic-properties dcx:version="1" dcx:id="{id}" dcx:cells="&lt;Sheet>"#,
                r#"&lt;Cell N=&quot;PinX&quot; F=&quot;Width*2&quot; V=&quot;2&quot; U=&quot;IN&quot;/>{cells}&lt;/Sheet>" dcx:text="&lt;Text>ab&lt;/Text>"/></style:style>"#
            ),
            k = k,
            id = 10_000 + k,
            cells = cells
        )
    };
    let group = |k: u32| {
        format!(
            concat!(
                r#"<draw:g><draw:rect svg:x="1in" svg:y="{k}in" svg:width="1in" svg:height="1in"/>"#,
                r#"<draw:rect draw:style-name="s{k}" svg:x="2.5in" svg:y="{k}in" svg:width="1in" svg:height="1in"><text:p>ab</text:p></draw:rect></draw:g>"#
            ),
            k = k
        )
    };
    let styles: String = (1..=count).map(style).collect();
    let groups: String = (1..=count).map(group).collect();
    format!(
        concat!(
            r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
            r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
            r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:dcx="urn:app.diacraft:extension" "#,
            r#"office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3"><office:automatic-styles>{styles}</office:automatic-styles>"#,
            r#"<office:body><office:drawing><draw:page draw:name="Page1">{groups}</draw:page></office:drawing></office:body></office:document>"#
        ),
        styles = styles,
        groups = groups
    )
}

/// What the read for a writer gives of every shape of `bytes` within `limits`: of each place the page, the shape's place on it and the numbers, of the words each shape's style. And the items taken.
fn outputs(bytes: &[u8], limits: &Limits) -> Result<(Vec<String>, Vec<String>, u64), OdgError> {
    let (_, report) = read_unscaled_partial(bytes, &Limits::default());
    let page = report.index.page(0).unwrap();
    let all: MemberSelection = page.ordinal_map().values().map(|ordinal| (page.source, *ordinal)).collect();
    let (read, work) = member_outputs(bytes, limits, all.clone(), &all);
    read.map(|read| {
        let places = read.places.iter().map(|m| format!("{:?} {} {} {:?}", m.source, m.ordinal, m.style, m.actual.0)).collect();
        let words = read.words.iter().map(|w| format!("{:?} {} {} {:?}", w.source, w.ordinal, w.style, w.format)).collect();
        (places, words, work.items)
    })
}

/// **The read for a writer holds no drawing**: it gives the places and the formatting of the words where only the trees and a part of the drawing have room, and there it takes what an open of the file
/// takes. A read that keeps the drawing is refused in that room.
#[test]
fn the_outputs_are_read_where_the_drawing_has_no_room() {
    const GROUPS: usize = 300;
    let file = groups(u32::try_from(GROUPS).unwrap());
    let bytes = file.as_bytes();
    let (_, whole) = read_unscaled_partial(bytes, &Limits::default());
    let trees = (whole.work.tree_nodes * TREE_ALONE_BYTES).div_ceil(ITEM_BYTES);
    let held = usize::try_from(trees + whole.work.items / 2).unwrap();
    let little = Limits { max_held_items: held, ..Limits::default() };
    let (kept, _) = read_unscaled_partial(bytes, &little);
    assert!(matches!(&kept, Err(OdgError::Limit { kind: LimitKind::Items, max }) if *max == held as u64), "{:?}", kept.map(|_| ()));
    let (roomy, tight) = (outputs(bytes, &Limits::default()).unwrap(), outputs(bytes, &little).unwrap());
    assert_eq!((roomy.0.len(), roomy.1.len()), (GROUPS, GROUPS));
    assert_eq!(roomy, tight);
    assert!(tight.2 >= whole.work.items, "{} of {} items", tight.2, whole.work.items);
}

/// The sheets of the shapes that are let go of are held to the caps of the model, as those of a drawing that is kept are: the outline that stays says nothing of them.
#[test]
fn a_shape_past_the_caps_of_the_model_is_refused_when_it_is_let_go_of() {
    let mut member = Shape::new(2);
    let sheet = Arc::make_mut(&mut member.sheet);
    for n in 0..=MAX_CELLS_PER_CONTAINER {
        sheet.cells.insert(CellName::new(&format!("Own{n}")), diacraft_doc::Cell::default());
    }
    let mut group = Shape::new(1);
    group.children.push(Arc::new(member));
    let (limits, nothing) = (Limits::default(), MemberSelection::new());
    let index = PageShapes::new(PageSource::Page(0));
    let taken = Asked::of(&nothing).take(&mut Reader::new(&limits), &group, &index);
    assert!(matches!(taken, Err(OdgError::Model(_))), "{taken:?}");
}
