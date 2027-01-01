//! No text the window paints is one it laid out for an earlier picture of the letters. egui draws every letter into one picture and a laid out text points at its letters there; the picture is
//! made anew when the theme changes how letters are smoothed, and when it is nearly full. A text kept from before then shows pieces of other letters.

use std::path::Path;

use diacraft_ui_egui::Pane;
use egui::epaint::text::Galley;
use egui::{FontId, Shape};
use serde_json::json;

use crate::edit::text::editing::{drag_tile_to, edit_window};
use crate::support::{Rest, Window, run_command};

/// The fields of the window's types that hold a laid out text, each with why none is painted in a later frame than its own.
const HELD: [(&str, &str, &str); 4] = [
    ("edit/typing/text.rs", "galley: Arc<Galley>", "the text being typed: read for the places of its letters, never painted from there"),
    ("edit/typing/text_menu.rs", "shown: Option<(&Galley, Pos2)>", "borrowed for a frame"),
    ("edit/typing/text_view/text_canvas.rs", "pub galley: Arc<Galley>", "handed from the layout to the painting of one frame"),
    ("edit/typing/text_view/text_canvas.rs", "pub galley: &'a Galley", "borrowed for a frame"),
];

/// The places of a text's letters in the picture of the letters, row by row.
fn places(galley: &Galley) -> Vec<(u32, u32)> {
    let letters = galley.rows.iter().flat_map(|row| &row.visuals.mesh.vertices[row.visuals.glyph_vertex_range.clone()]);
    letters.map(|corner| (corner.uv.x.to_bits(), corner.uv.y.to_bits())).collect()
}

/// The texts the last frame painted whose letters are not where egui has them now, and how many texts it painted.
pub(crate) fn stale_texts(w: &Window) -> (Vec<String>, usize) {
    fn walk<'a>(shape: &'a Shape, found: &mut Vec<&'a Galley>) {
        match shape {
            Shape::Text(text) => found.push(&text.galley),
            Shape::Vec(inner) => inner.iter().for_each(|shape| walk(shape, found)),
            _ => {}
        }
    }
    let mut painted = Vec::new();
    w.output().shapes.iter().for_each(|clipped| walk(&clipped.shape, &mut painted));
    let stale = painted.iter().filter(|galley| {
        let now = w.ctx.fonts_mut(|fonts| fonts.layout_job((*galley.job).clone()));
        places(galley) != places(&now)
    });
    (stale.map(|galley| galley.job.text.clone()).collect(), painted.len())
}

/// Has egui make its picture of the letters anew, as it does in a window that has shown many letters of many sizes: the picture is filled, and the next frame finds it full.
pub(crate) fn fill_the_picture_of_letters(w: &mut Window) {
    let full = |w: &Window| w.ctx.fonts_mut(|fonts| fonts.font_atlas_fill_ratio()) > 0.8;
    for size in 90..250_u16 {
        if full(w) {
            break;
        }
        let letters = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz".to_owned();
        w.ctx.fonts_mut(|fonts| fonts.layout_no_wrap(letters, FontId::proportional(f32::from(size)), egui::Color32::PLACEHOLDER));
    }
    assert!(full(w), "the picture of the letters is not full");
    // A number of frames, not a rest: a dialog with a turning wheel never rests.
    w.run_steps(4);
    assert!(!full(w), "egui made no new picture of the letters");
}

/// Every place of the window a person goes to: the command that shows it and what it is given.
fn walk() -> Vec<(&'static str, serde_json::Value)> {
    let pages = ["Home", "New", "Open", "Info", "Print", "close"].map(|page| ("window.backstage", json!({ "page": page })));
    let tabs = ["Insert", "Draw", "Design", "Data", "Process", "Review", "View", "Developer", "Help", "Home"]
        .map(|tab| ("window.tab", json!({ "tab": tab })));
    let panes = Pane::ALL.into_iter().map(|pane| ("window.pane", json!({ "pane": pane.word(), "shown": true })));
    pages.into_iter().chain(tabs).chain(panes).collect()
}

/// Goes to every place of the window and says which texts there are stale.
fn look_everywhere(w: &mut Window, when: &str, wrong: &mut Vec<String>) {
    for (command, params) in walk() {
        // A pane that needs something the drawing has not is refused.
        if w.state_mut().execute(command, &params).is_err() {
            assert_eq!(command, "window.pane", "{params} is refused");
            continue;
        }
        w.rest();
        let (stale, painted) = stale_texts(w);
        assert!(painted > 5, "{when}, {command} {params}: {painted} texts painted");
        if !stale.is_empty() {
            wrong.push(format!("{when}, {command} {params}: {stale:?}"));
        }
    }
}

#[test]
fn every_place_of_the_window_shows_its_letters_after_a_change_of_the_theme_and_after_a_new_picture_of_the_letters() {
    let mut w = edit_window([1400.0, 1000.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    run_command(&mut w, "window.developer", json!({"on": true}));
    let mut wrong = Vec::new();
    for theme in ["light", "dark", "light"] {
        run_command(&mut w, "window.theme", json!({ "theme": theme }));
        look_everywhere(&mut w, theme, &mut wrong);
    }
    fill_the_picture_of_letters(&mut w);
    look_everywhere(&mut w, "a new picture of the letters", &mut wrong);
    assert!(wrong.is_empty(), "these show pieces of other letters:\n{}", wrong.join("\n"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Whether `line` is a field of a type, or a part of one on a line of its own, that names a laid out text.
fn holds_a_laid_out_text(line: &str) -> bool {
    let code = line.split("//").next().unwrap_or_default().trim();
    let field = code.ends_with(',') && code.contains(": ") && !code.contains("fn ") && !code.contains("= ") && !code.contains('|');
    let words: Vec<&str> = code.split(|c: char| !c.is_alphanumeric() && c != '_').collect();
    field && ["Galley", "TextShape", "ClippedShape", "ClippedPrimitive"].iter().any(|kind| words.contains(kind))
}

#[test]
fn no_type_of_the_window_keeps_a_laid_out_text_but_the_ones_named_here() {
    fn walk(dir: &Path, root: &Path, found: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, root, found);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let file = path.strip_prefix(root).unwrap().display().to_string().replace('\\', "/");
                let text = std::fs::read_to_string(&path).unwrap();
                found.extend(
                    text.lines().filter(|line| holds_a_laid_out_text(line)).map(|line| (file.clone(), line.trim().trim_end_matches(',').to_owned())),
                );
            }
        }
    }
    assert!(holds_a_laid_out_text("    labels: Vec<(&'static str, Arc<Galley>)>,"), "the scan sees a list of laid out texts");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    walk(&root, &root, &mut found);
    found.sort();
    let mut held: Vec<(String, String)> = HELD.iter().map(|(file, field, _)| ((*file).to_owned(), (*field).to_owned())).collect();
    held.sort();
    assert_eq!(
        found, held,
        "a laid out text kept from one frame to the next shows pieces of other letters once egui makes its picture of the letters anew: lay it out in each frame"
    );
}
