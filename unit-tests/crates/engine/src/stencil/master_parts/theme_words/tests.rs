//! The table against the masters themselves: each master of the BPMN and the UML stencils is built, and those whose name stands on the group itself are the ones that ask the theme.

use std::collections::BTreeMap;

use diacraft_doc::{FormulaSlot, Lookup, ShapeType, TextPart};

use super::*;
use crate::stencil::{MasterSpec, Units, all_masters, build_master_in};

/// Whether the shape has a word or a field to show.
fn has_words(shape: &Shape) -> bool {
    let shows = |part: &TextPart| match part {
        TextPart::Chars(words) => !words.is_empty(),
        TextPart::Fld { .. } => true,
        _ => false,
    };
    shape.text.as_ref().is_some_and(|text| text.parts.iter().any(shows))
}

/// The shape of the master `spec`, built, where it is a group whose name stands on the group itself: one that has words of its own or takes what is typed on it (`IsTextEditTarget`), or one with no
/// words on any member, so that what a command writes on it is its name.
fn named_group(spec: &MasterSpec) -> Option<Arc<Shape>> {
    let master = build_master_in(spec, 1, Units::Metric);
    let shape = master.shapes.get(0).expect("the master's shape");
    let takes_typing = shape.sheet.cell("IsTextEditTarget").and_then(|cell| cell.value.as_ref()).and_then(Value::number) != Some(0.0);
    let is_named = has_words(shape) || takes_typing || !shape.children.iter().any(|member| has_words(member));
    (shape.kind == ShapeType::Group && is_named).then(|| Arc::clone(shape))
}

/// The formula of a cell of the first `Character` row that the shape holds itself.
fn formula_of_the_words(shape: &Shape, cell: &str) -> Option<String> {
    let addr = CellAddr::in_row("Character", None, RowKey::Ix(0), cell);
    let Lookup::Found(cell) = shape.sheet.lookup(&addr) else { return None };
    let FormulaSlot::Local(formula) = &cell.formula else { return None };
    Some(formula.source.to_string())
}

#[test]
fn the_table_is_in_the_order_of_the_ids_so_that_the_search_finds_every_one() {
    assert!(NAMED.windows(2).all(|pair| pair[0] < pair[1]), "sorted, no id twice");
}

#[test]
fn each_group_of_the_bpmn_and_the_uml_stencils_that_holds_its_name_itself_asks_the_theme_for_its_colour_and_its_face() {
    let mut found = Vec::new();
    let asked = |id: &str| id.starts_with("bpmn.") || id.starts_with("uml-") || NAMED.binary_search(&id).is_ok();
    for spec in all_masters().filter(|spec| asked(spec.id)) {
        let Some(shape) = named_group(spec) else { continue };
        found.push(spec.id);
        for cell in ["Color", "Font"] {
            assert_eq!(formula_of_the_words(&shape, cell).as_deref(), Some("THEMEVAL()"), "{}: the {cell} of its name", spec.id);
        }
    }
    found.sort_unstable();
    assert_eq!(found, NAMED, "the masters found against the table");
}

/// The groups of every other stencil go by the rule of words that can be read alone: their words are the root style's black where it reads, in the drawing's own face.
#[test]
#[ignore = "builds every master there is, and prints the groups of the other stencils that hold their name themselves and do not ask the theme, run by hand"]
fn prints_the_named_groups_of_every_other_stencil() {
    let mut stencils = BTreeMap::<&str, Vec<&str>>::new();
    for spec in all_masters().filter(|spec| NAMED.binary_search(&spec.id).is_err()) {
        if named_group(spec).is_some_and(|shape| formula_of_the_words(&shape, "Color").is_none()) {
            let (stencil, master) = spec.id.split_once('.').unwrap_or(("", spec.id));
            stencils.entry(stencil).or_default().push(master);
        }
    }
    for (stencil, masters) in &stencils {
        eprintln!("{stencil}: {} of its masters: {}", masters.len(), masters.join(", "));
    }
    eprintln!("{} stencils", stencils.len());
}
