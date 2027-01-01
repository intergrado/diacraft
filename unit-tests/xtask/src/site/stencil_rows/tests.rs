use super::*;
use crate::site::app::tests::Dir;

/// The file is the committed index: the text of every stencil in the order the index gives, each after a line with its id, within what the program takes.
#[test]
fn the_file_holds_every_stencil_of_the_index_in_its_order() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/engine/stencil-index");
    let packed = String::from_utf8(file(&folder, 4 << 20).unwrap()).unwrap();
    let order = packing::parse_order(&std::fs::read_to_string(folder.join(format::ORDER_FILE)).unwrap()).unwrap();
    let mut rest = packed.as_str();
    for id in &order {
        let text = std::fs::read_to_string(folder.join(format!("{id}{}", format::EXTENSION))).unwrap();
        rest = rest.strip_prefix(&format!("{}\t{id}\n", format::BOUNDARY)).unwrap_or_else(|| panic!("{id} has no line of its own"));
        rest = rest.strip_prefix(&text).unwrap_or_else(|| panic!("the text of {id} is not whole"));
    }
    assert_eq!(rest, "");
    assert!(order.len() > 200, "the index has the built-in stencils: {}", order.len());
}

#[test]
fn an_index_with_no_order_a_missing_file_or_too_many_bytes_is_refused() {
    let index = Dir::new("stencil-rows");
    assert!(file(index.path(), 1024).unwrap_err().contains(format::ORDER_FILE));
    index.write("_catalogue.tsv", "# no stencil\n");
    assert!(file(index.path(), 1024).unwrap_err().contains("no stencil"));
    index.write("_catalogue.tsv", "one\ntwo\n");
    index.write("one.tsv", "a\n".repeat(300));
    assert!(file(index.path(), 1024).unwrap_err().contains("two.tsv"));
    index.write("two.tsv", "b\n".repeat(300));
    assert!(file(index.path(), 1024).unwrap_err().contains("at most 1024"), "together over the limit");
    assert!(file(index.path(), 500).unwrap_err().contains("may be read"), "one over the limit");
    assert_eq!(file(index.path(), 4096).unwrap().len(), 1200 + 2 * "one\n".len() + 2 * (format::BOUNDARY.len() + 1));
    index.write("_catalogue.tsv", "../one\n");
    assert!(file(index.path(), 4096).is_err(), "a name that leaves the folder");
}
