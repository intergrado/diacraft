//! The fuzz target's law (`crates/bpsim/fuzz/src/lib.rs`), run on crafted markup and on bytes made from a seed.

#[path = "../../../../crates/bpsim/fuzz/src/lib.rs"]
mod law;

use diacraft_testkit_base::rng::xorshift_bytes;

#[test]
fn the_law_holds_for_bytes_made_from_seeds() {
    for seed in 0..6_000_u64 {
        law::exercise(&xorshift_bytes(seed, 8 + usize::try_from(seed % 160).unwrap()));
    }
}

#[test]
fn the_law_holds_for_crafted_markup() {
    for text in [
        "",
        "<b:BPSimData xmlns:b=\"http://www.bpsim.org/schemas/2.0\"/>",
        "<BPSimData xmlns=\"http://www.bpsim.org/schemas/2.0\"><Scenario/></BPSimData>",
        "<BPSimData xmlns=\"http://www.bpsim.org/schemas/2.0\"><Scenario id=\"S1\"><ElementParameters elementRef=\"\"/></Scenario> </BPSimData>x",
        "<!--a--><BPSimData/>",
    ] {
        law::exercise(text.as_bytes());
        for at in 0..text.len() {
            law::exercise(&text.as_bytes()[..at]);
        }
    }
}

/// The words of a whole scenario: its parameters, an entry with a time and a cost, a role with a selection and an extension, then every edit.
#[test]
fn the_law_holds_for_every_edit_of_a_whole_scenario() {
    let scenario =
        [0, 5, 8, 49, 61, 61, 10, 16, 22, 43, 48, 61, 61, 19, 32, 46, 61, 61, 61, 12, 18, 28, 52, 61, 61, 61, 36, 60, 61, 38, 40, 61, 61, 61, 1, 61];
    for kind in 0..=255_u8 {
        for more in 0..8_u8 {
            let edits = [0, 1, kind, more, kind / 9, more / 2, kind / 27, 1, 4, 2, more, kind];
            law::exercise(&[&scenario[..], &edits[..]].concat());
        }
    }
}

/// Found by the fuzzer (`bpsim_edit`): the parameter of a value held another program's vendor extension with comments in it, and setting the value took the extension for the value.
#[test]
fn the_law_holds_for_the_input_in_which_a_value_replaced_an_extension() {
    law::exercise(&[
        58, 58, 58, 58, 3, 13, 115, 115, 115, 115, 115, 115, 115, 115, 115, 115, 115, 115, 83, 49, 50, 93, 58, 58, 58, 58, 58, 37, 58, 58, 62, 0, 93,
        62, 13, 115, 115, 115, 115, 115, 115, 115, 115, 115, 115, 115, 115, 83, 49, 50, 93, 58, 58, 58, 58, 58, 37, 58, 58, 62, 0, 93, 62, 0, 93, 0,
        58, 58, 62, 239, 0, 93, 0, 58, 58, 62, 239, 137,
    ]);
}

/// Found by the fuzzer (`bpsim_edit`): data whose elements stand in the default namespace, to which an edit adds an entry. The law knew BPSim by its prefixes alone and took the new elements
/// for another program's.
#[test]
fn the_law_holds_for_the_inputs_that_edit_data_in_the_default_namespace() {
    law::exercise(&[3, 246]);
    law::exercise(&[255, 126]);
}
