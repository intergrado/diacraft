//! Date Block 1 (M18): the day stands large in the left field of the block, and the month and the year stand beside it in the right one.

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::shown_parts_with;
use diacraft_engine::draw::worked::Worked;
use serde_json::json;

use crate::{blank_session, run};

/// 2030-04-05 12:00 UTC.
const SPRING: i64 = 1_901_620_800;
/// 2030-12-31 12:00 UTC.
const YEARS_END: i64 = 1_924_948_800;
/// Where the divider of the block stands, as a share of its width.
const DIVIDER: f64 = 0.35;

/// What one member of the block shows: its words, the size of its characters and the sides of its box, as shares of the block's width.
#[derive(Debug)]
struct Words {
    text: String,
    size: f64,
    left: f64,
    right: f64,
}

/// The members of the block `block` that show words, the leftmost first.
fn words(s: &Session, block: u32) -> Vec<Words> {
    let doc = s.document().unwrap();
    let page = doc.pages.iter().next().unwrap().id;
    let worked = Worked::new(doc);
    let resolver = Resolver::new(doc);
    let number = |id: u32, addr: &CellAddr| -> Option<f64> {
        let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id)?);
        resolver.resolve(&sheet, addr)?.value.cell?.value.as_ref()?.number()
    };
    let width = number(block, &CellAddr::direct("Width")).unwrap();
    let group = doc.page(page).unwrap().shapes.iter().find(|shape| shape.id == block).unwrap();
    let mut out: Vec<Words> = group
        .children
        .iter()
        .filter_map(|member| {
            let at = doc.find_shape(Owner::Page(page), member.id).unwrap();
            let text: String = shown_parts_with(&worked, &at)
                .iter()
                .filter_map(|part| match part {
                    TextPart::Chars(chars) => Some(chars.to_string()),
                    TextPart::Fld { text, .. } => Some(text.to_string()),
                    _ => None,
                })
                .collect();
            if text.trim().is_empty() {
                return None;
            }
            let size = number(member.id, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")).unwrap_or_default();
            let pin = number(member.id, &CellAddr::direct("PinX")).unwrap();
            let half = number(member.id, &CellAddr::direct("Width")).unwrap() / 2.0;
            Some(Words { text: text.trim().to_owned(), size, left: (pin - half) / width, right: (pin + half) / width })
        })
        .collect();
    out.sort_by(|a, b| a.left.total_cmp(&b.left));
    out
}

/// The block dropped on a blank drawing of `units`, on the day `SPRING`.
fn dropped(units: &str) -> (Session, u32, u32) {
    let mut s = blank_session();
    run(&mut s, "file.new", json!({ "units": units }));
    s.pin_clock(Some(SPRING));
    s.pin_zone(None);
    let page = s.document().unwrap().pages.iter().next().unwrap().id;
    let made = run(&mut s, "shape.drop", json!({"master": "banners.date-block-1", "page": page, "x": 4.0, "y": 4.0}));
    let block = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    (s, block, page)
}

/// `words` are the day `day` large in the left field and `month` beside it in the right one.
fn holds(words: &[Words], day: &str, month: &str, said: &str) {
    let [left, right] = words else { panic!("{said}: one member for the day and one for the month and year, not {words:?}") };
    assert_eq!((left.text.as_str(), right.text.as_str()), (day, month), "{said}");
    assert!(left.size >= right.size * 2.0, "{said}: the day is large: {words:?}");
    assert!(left.right <= DIVIDER + 0.01 && right.left >= DIVIDER - 0.01, "{said}: each stands in its own field: {words:?}");
}

#[test]
fn date_block_1_shows_the_day_large_with_the_month_and_year_beside_it() {
    for units in ["us", "metric"] {
        let (mut s, block, page) = dropped(units);
        holds(&words(&s, block), "5", "April 2030", units);
        s.pin_clock(Some(YEARS_END));
        run(&mut s, "text.update_fields", json!({ "page": page }));
        holds(&words(&s, block), "31", "December 2030", units);
    }
}
