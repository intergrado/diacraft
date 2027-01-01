//! Repeat with nothing selected after a format: it gives that format to the shapes drawn next, as choosing the format with nothing selected does, and leaves the shapes on the page alone.

use super::*;

fn first_page(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn look(w: &Window, id: u32) -> diacraft_engine::formatting::ShapeLook {
    let doc = w.state().session().document().unwrap();
    look_of(doc, doc.pages.get(0).unwrap().id, &[id]).unwrap().remove(0)
}

#[test]
fn a_fill_with_nothing_selected_repeats_as_the_next_shapes_fill() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_rectangle(&mut w, 2.0, 6.0);
    let b = drop_rectangle(&mut w, 5.0, 6.0);
    select(&mut w, &[a]);
    run_command(&mut w, "format.shape", json!({"fill": "#FF0000"}));
    let first = fill_of(&w, a);
    assert_eq!(first, Some(Rgb(255, 0, 0)));
    click_at(&mut w, EMPTY.0, EMPTY.1);
    assert!(selected(&w).is_empty());
    let before = steps(&w);
    repeat_key(&mut w);
    assert_eq!(steps(&w), before + 1, "one undo step, as choosing the fill with nothing selected");
    assert_eq!(names(&w)[0], "Fill Color");
    assert!(says(&w, "Repeat Fill Color") && button_on(&w), "the button still offers Repeat: {:?}", names(&w));
    assert_eq!(fill_of(&w, a), first, "the first shape has not changed");
    assert!(w.state().notice().is_none(), "it says nothing: {:?}", w.state().notice());
    select(&mut w, &[b]);
    let selected_steps = steps(&w);
    repeat_key(&mut w);
    assert_eq!((fill_of(&w, b), steps(&w)), (first, selected_steps + 1), "with a shape selected, F4 formats it: {:?}", names(&w));
    assert_eq!(fill_of(&w, a), first, "the first shape still has not changed");
    click_at(&mut w, EMPTY.0, EMPTY.1);
    let c = draw_rectangle(&mut w, (7.0, 1.0), (9.0, 2.0));
    assert_eq!(fill_of(&w, c), Some(Rgb(255, 0, 0)), "the rectangle drawn next takes the fill");
    assert_eq!(fill_of(&w, a), first, "the first rectangle has not changed");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_bold_with_nothing_selected_repeats_as_the_next_shapes_text() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_rectangle(&mut w, 2.0, 6.0);
    let b = drop_rectangle(&mut w, 5.0, 6.0);
    select(&mut w, &[a]);
    run_command(&mut w, "format.text", json!({"bold": true}));
    assert!(look(&w, a).bold);
    click_at(&mut w, EMPTY.0, EMPTY.1);
    assert!(selected(&w).is_empty());
    let before = steps(&w);
    repeat_key(&mut w);
    assert_eq!(steps(&w), before + 1, "one undo step, as choosing bold with nothing selected");
    assert_eq!(names(&w)[0], "Bold");
    assert!(says(&w, "Repeat Bold") && button_on(&w), "the button still offers Repeat: {:?}", names(&w));
    assert!(look(&w, a).bold, "the first shape has not changed");
    select(&mut w, &[b]);
    repeat_key(&mut w);
    assert!(look(&w, b).bold, "with a shape selected, F4 formats it: {:?}", names(&w));
    click_at(&mut w, EMPTY.0, EMPTY.1);
    let c = draw_rectangle(&mut w, (7.0, 1.0), (9.0, 2.0));
    assert!(look(&w, c).bold, "the rectangle drawn next is bold");
    assert!(look(&w, a).bold, "the first rectangle has not changed");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_batch_of_formats_with_nothing_selected_repeats_as_the_next_shapes_format_in_one_step() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_rectangle(&mut w, 2.0, 6.0);
    let page = first_page(&w);
    select(&mut w, &[a]);
    let batch = json!({
        "commands": [
            {"command": "shape.format", "params": {"ids": [a], "page": page, "fill": "#FF0000"}},
            {"command": "text.format", "params": {"ids": [a], "page": page, "bold": true}},
        ],
        "label": "Paste Format",
    });
    run_command(&mut w, "command.batch", batch);
    let first = (fill_of(&w, a), look(&w, a).bold);
    assert_eq!(first, (Some(Rgb(255, 0, 0)), true));
    click_at(&mut w, EMPTY.0, EMPTY.1);
    let before = steps(&w);
    repeat_key(&mut w);
    assert_eq!(steps(&w), before + 1, "one undo step for the batch, as a format chosen with nothing selected");
    assert_eq!(names(&w)[0], "Paste Format");
    assert_eq!((fill_of(&w, a), look(&w, a).bold), first, "the first shape has not changed");
    let c = draw_rectangle(&mut w, (7.0, 1.0), (9.0, 2.0));
    assert_eq!((fill_of(&w, c), look(&w, c).bold), (Some(Rgb(255, 0, 0)), true), "the rectangle drawn next takes both");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_gradient_with_nothing_selected_refuses_as_today() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_rectangle(&mut w, 2.0, 6.0);
    select(&mut w, &[a]);
    run_command(&mut w, "format.gradient", json!({"kind": "linear", "angle": 90}));
    click_at(&mut w, EMPTY.0, EMPTY.1);
    assert!(selected(&w).is_empty());
    let before = steps(&w);
    repeat_key(&mut w);
    assert_eq!(steps(&w), before, "a gradient with nothing selected makes no step");
    let notice = w.state().notice().unwrap_or_default().to_lowercase();
    assert!(notice.contains("nothing is selected"), "{notice}");
    assert_eq!(w.state().ui_panics(), 0);
}
