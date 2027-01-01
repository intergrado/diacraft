//! **A move of shapes leaves a VSDX file as many cells, rows and marks as it had**, over the drawing of every built-in template and every shape of the built-in stencils. The guard of edits takes a move
//! to add no more than the longer numbers (`diacraft_vsdx::moved_shapes`), which holds for as long as no pass of the writer reads where a shape stands.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Page, Shape, ShapeList, Value};
use diacraft_engine::Session;
use diacraft_engine::stencil::{ensure_master, stencils};
use diacraft_testkit_base::parts::Part;
use diacraft_vsdx::{Moved, content_sizes, moved_shapes};
use serde_json::json;

use crate::run;

/// The cells of a shape that a move gives another number.
const PLACE: [&str; 6] = ["PinX", "PinY", "BeginX", "BeginY", "EndX", "EndY"];

/// Gives the place of every shape of `shapes`, and of every member, another number. → how many cells got one.
fn move_all(shapes: &mut ShapeList, moved: &mut u32) {
    for at in 0..shapes.len() {
        let shape = Arc::make_mut(shapes.get_mut(at).expect("a shape"));
        for name in PLACE {
            let Some(cell) = shape.sheet.cells.get(name).filter(|cell| cell.value.as_ref().is_some_and(|value| value.number().is_some())) else {
                continue;
            };
            *moved += 1;
            // Longer and shorter numbers, on both sides of 0.
            let number = [0.0, -7.0, 1.0 / 3.0, 40_000.062_5, -1.0e-9][*moved as usize % 5] * f64::from(*moved % 17);
            let cell = Cell { value: Value::from_number(number), ..cell.clone() };
            Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), cell);
        }
        move_all(&mut shape.children, moved);
    }
}

/// Moves every shape of `doc` and looks at what a file has of it before and after. → how many cells the move changed.
#[track_caller]
fn assert_a_move_adds_its_numbers(doc: &Document, what: &str) -> u32 {
    let (mut next, mut cells) = (doc.clone(), 0);
    for at in 0..next.pages.len() {
        move_all(&mut Arc::make_mut(next.pages.get_mut(at).expect("a page")).shapes, &mut cells);
    }
    if cells == 0 {
        return 0;
    }
    let Some(Moved { unmoved, bytes, .. }) = moved_shapes(doc, &next) else { panic!("{what}: no shape is said to have moved") };
    for whole in [None, Some(false)] {
        let [before, after] = [&unmoved, &next].map(|doc| content_sizes(doc, whole).unwrap_or_else(|| panic!("{what}: the pages are not made")));
        for (part, (was, now)) in before.iter().zip(&after).enumerate() {
            assert_eq!(now.items, was.items, "{what}: the items of part {part} ({whole:?})");
            assert!(
                now.bytes <= was.bytes + bytes,
                "{what}: part {part} had {} bytes and has {}, and {bytes} more are said ({whole:?})",
                was.bytes,
                now.bytes
            );
        }
    }
    cells
}

fn templates(part: Part) {
    let mut cells = 0;
    for template in part.of(diacraft_engine::template::templates().iter()) {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "template": template.id }));
        cells += assert_a_move_adds_its_numbers(s.document().expect("the drawing"), template.id);
    }
    assert!(cells > 20, "{cells} cells of places");
}

diacraft_testkit_base::in_parts!(templates: templates_part_1, templates_part_2);

/// Each master of a stencil as an instance, and its shapes as shapes of the page.
fn stencil_shapes(part: Part) {
    let mut cells = 0;
    for stencil in part.of(stencils().iter()).filter(|stencil| !stencil.masters().is_empty()) {
        let mut doc = Document::new_blank();
        for spec in stencil.masters() {
            ensure_master(&mut doc, spec).unwrap_or_else(|why| panic!("{}: {why}", spec.id));
        }
        let mut page = Page::new(1, "Page");
        for master in doc.masters.iter() {
            let mut instance = Shape { master: Some(master.id), ..Shape::new(1) };
            for (name, number) in [("PinX", 2.0), ("PinY", 3.0), ("Width", 1.5)] {
                Arc::make_mut(&mut instance.sheet).cells.insert(CellName::new(name), Cell::number(number));
            }
            page.shapes.push(Arc::new(instance));
            for shape in master.shapes.iter() {
                page.shapes.push(Arc::clone(shape));
            }
        }
        doc.pages = std::iter::once(Arc::new(page)).collect();
        cells += assert_a_move_adds_its_numbers(&doc, stencil.id);
    }
    assert!(cells > 1_000, "{cells} cells of places");
}

diacraft_testkit_base::in_parts!(stencil_shapes: stencils_part_1, stencils_part_2, stencils_part_3, stencils_part_4);
