//! The words of the crime scene callouts stand past the end of the line in whatever direction the line points: no pixel of the words is a pixel of the line.

use diacraft_engine::Session;
use diacraft_render::View;
use serde_json::{Value, json};

use super::word_places::dropped;
use crate::draw::shapes::edit::doc;

/// Pixels to the inch of the pictures that are compared.
const PPI: f64 = 200.0;

/// How near (pixels) a letter may come to the line.
const GAP: usize = 2;

fn run(s: &mut Session, command: &str, params: Value) {
    s.execute(command, &params).unwrap_or_else(|why| panic!("{command} {params}: {why}"));
}

/// Where the page is inked, one value for each pixel of a picture of the page on no paper, and the picture's width.
fn ink(s: &Session) -> (Vec<u8>, usize) {
    let d = doc(s);
    let page = d.first_foreground_page().unwrap().id;
    let mut renderer = crate::support::untimed::renderer();
    renderer.set_paper(None);
    let picture = renderer.render(d, page, &View::fit_page(d, page, PPI).unwrap());
    let width = usize::try_from(picture.width).unwrap();
    (picture.rgba_premul.as_chunks::<4>().0.iter().map(|pixel| pixel[3]).collect(), width)
}

/// The pixels of `words` that lie within [`GAP`] of a pixel of `line`.
fn touching(line: &[u8], words: &[u8], width: usize) -> usize {
    let height = words.len() / width;
    let near = |x: usize, y: usize| {
        let mut rows = y.saturating_sub(GAP)..=(y + GAP).min(height - 1);
        rows.any(|j| (x.saturating_sub(GAP)..=(x + GAP).min(width - 1)).any(|i| line[j * width + i] > 32))
    };
    (0..words.len()).filter(|&at| words[at] > 32 && near(at % width, at / width)).count()
}

/// How many geometry sections the figure of the shape `id` has.
fn sections(s: &Session, id: u32) -> usize {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(diacraft_doc::Owner::Page(1), id).unwrap()).unwrap();
    let master = d.master(shape.master.unwrap()).unwrap();
    master.shapes.get(0).unwrap().sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").count()
}

#[test]
fn the_words_of_a_callout_stand_clear_of_its_line_in_every_direction() {
    let mut wrong = Vec::new();
    for id in ["crime-scene-indoor.callout", "crime-scene-outdoor.callout"] {
        for degrees in [0.0_f64, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
            let (mut s, shape) = dropped(id).unwrap();
            let (across, up) = (degrees.to_radians().cos(), degrees.to_radians().sin());
            run(&mut s, "shape.set_end", json!({"page": 1, "id": shape, "end": "end", "x": 4.0, "y": 4.0}));
            run(&mut s, "shape.set_end", json!({"page": 1, "id": shape, "end": "begin", "x": 4.0 - across, "y": 4.0 - up}));
            let geometry = sections(&s, shape);
            run(&mut s, "shape.set_text", json!({"page": 1, "id": shape, "text": ""}));
            let (line, width) = ink(&s);
            run(&mut s, "edit.undo", json!({}));
            for n in 1..=geometry {
                let cell = format!("Geometry{n}.NoShow");
                run(&mut s, "sheet.set_cell", json!({"page": 1, "id": shape, "cell": cell, "formula": "TRUE", "force": true}));
            }
            let (words, _) = ink(&s);
            assert!(line.iter().filter(|a| **a > 32).count() > 100, "{id} at {degrees}: the line is drawn");
            assert!(words.iter().filter(|a| **a > 32).count() > 100, "{id} at {degrees}: the words are drawn");
            let hit = touching(&line, &words, width);
            if hit > 0 {
                wrong.push(format!("{id} at {degrees} degrees: {hit} pixels of the words touch the line"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
