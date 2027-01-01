//! **What a tree of a part weighs beside the text of the part is no more than a read says it holds for it** (`ReadCost::transient_bytes`: so much for each item of the tree, and the bytes of the part): a save
//! counts the two apart, and a read inside it is given what they leave. Each kind of node by itself, and a page of a drawing.

use diacraft_container::Work;
use diacraft_container::xml::{XmlLimits, parse_measured};
use diacraft_odg::ReadCost;
use diacraft_testkit_base::cost::run_child;
use stats_alloc::Region;

use super::need;
use crate::support::drawing::Drawing;

const KIND: &str = "ODG_TREE_KIND";

/// The nodes of each kind.
const NODES: usize = 50_000;

/// The markup of `kind`.
fn markup(kind: &str) -> String {
    let one = match kind {
        "element" => "<a/>".to_owned(),
        "attribute" => "<a b=\"c\"/>".to_owned(),
        "attributes" => (0..20).fold("<a".to_owned(), |tag, at| tag + &format!(" b{at}=\"c\"")) + "/>",
        "text" => "<a>b</a>".to_owned(),
        "mixed" => "<a>b<c/>d<!--e--></a>".to_owned(),
        "nested" => "<a><b><c><d e=\"f\"/></c></b></a>".to_owned(),
        _ => "<draw:g svg:x=\"1.234cm\" svg:y=\"2.345cm\"><text:p>words</text:p></draw:g>".to_owned(),
    };
    let spaces = ["draw", "svg", "text"].map(|prefix| format!(" xmlns:{prefix}=\"urn:{prefix}\"")).concat();
    format!("<r{spaces}>{}</r>", one.repeat(NODES))
}

/// Prints the bytes and the allocations that the tree of the markup keeps, its items, and the bytes of the markup.
#[test]
#[ignore = "a child process of the test below"]
fn tree_child() {
    let Ok(kind) = std::env::var(KIND) else { return };
    let text = if kind == "drawing" {
        Drawing::a4().page(&"<draw:rect draw:style-name=\"gr1\" draw:layer=\"layout\" svg:width=\"4cm\" svg:height=\"2cm\" svg:x=\"2cm\" svg:y=\"3cm\"><text:p>Ship</text:p></draw:rect>".repeat(NODES)).content_xml()
    } else {
        markup(&kind)
    };
    let region = Region::new(crate::GLOBAL);
    let (tree, items) = parse_measured(text.as_bytes(), &XmlLimits::default(), &mut Work::default()).unwrap();
    let change = region.change();
    println!("TREE {} {} {items} {}", change.bytes_allocated - change.bytes_deallocated, change.allocations - change.deallocations, text.len());
    drop(tree);
}

#[test]
fn a_tree_is_charged_what_it_keeps_beside_its_text() {
    let mut less = Vec::new();
    for kind in ["element", "attribute", "attributes", "text", "mixed", "nested", "prefixed", "drawing"] {
        let (is_done, printed) = run_child("read::memory_counted::trees::tree_child", KIND, kind, 4_000_000);
        assert!(is_done, "{kind}: {printed}");
        let line = printed.lines().find_map(|line| line.get(line.find("TREE ")? + 5..)).unwrap_or_else(|| panic!("{kind}: {printed}"));
        let numbers: Vec<u64> = line.split_whitespace().map(|number| number.parse().unwrap()).collect();
        let [kept, blocks, items, text] = numbers[..] else { panic!("{kind}: {line}") };
        let charged = ReadCost { tree_nodes: items, inflated_bytes: text, ..ReadCost::default() }.transient_bytes();
        let said = format!(
            "{kind:<10} {items} items: {:.1} bytes each by the law, {:.1} without the text, charged {:.1}",
            need(kept, blocks) as f64 / items as f64,
            need(kept, blocks).saturating_sub(text) as f64 / items as f64,
            charged as f64 / items as f64
        );
        eprintln!("{said}");
        if charged < need(kept, blocks) {
            less.push(said);
        }
    }
    assert!(less.is_empty(), "{less:#?}");
}
