//! **The size of a line end comes back from a whole new `.odg`** where the weight of the line, or the size, is a style sheet's: the width of the marker is worked out for the weight the file gives the
//! line, and a width the file held for a theme that is gone does not stand.

use diacraft_engine::{Session, check};
use serde_json::{Value, json};

use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, open_drawing};

/// The number and the size of both ends of the shapes `ids` of the page `page`, as DiaCraft shows them.
fn ends(s: &mut Session, page: u32, ids: &[u32]) -> Vec<[Value; 4]> {
    let shown = run(s, "shape.formatting", json!({ "page": page, "ids": ids }));
    let shapes = shown["shapes"].as_array().unwrap();
    shapes.iter().map(|shape| ["begin_arrow", "begin_arrow_size", "end_arrow", "end_arrow_size"].map(|name| shape[name].clone())).collect()
}

/// Saves `s` as a `.diacraft` file, opens that and saves it as a whole new `.odg`, whose check tells no difference: the new file, opened.
fn through_a_diacraft_file(s: &mut Session, dir: &Dir, what: &str) -> Session {
    run(s, "file.save_as", json!({ "path": dir.path("between.diacraft") }));
    let mut between = opened(&dir.path("between.diacraft"));
    let said = run(&mut between, "file.save_as", json!({ "path": dir.path("new.odg") }));
    let new = opened(&dir.path("new.odg"));
    let differs = || check::explain_odg(between.document().unwrap(), new.document().unwrap());
    assert_eq!(said["checked"]["classes"], json!([]), "{what}: {said}: {:#?}", differs());
    new
}

#[test]
fn odg_line_end_sizes_stay_on_a_line_whose_style_gives_its_weight() {
    for weight in ["0cm", "0.1cm", "0.3cm"] {
        let common = format!(
            r#"<style:style style:name="Heavy" style:family="graphic"><style:graphic-properties draw:stroke="solid" svg:stroke-width="{weight}" svg:stroke-linecap="round"/></style:style>"#
        );
        let auto = r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="Heavy"><style:graphic-properties draw:fill="none"/></style:style>"#;
        let page = r#"<draw:line draw:style-name="gr1" svg:x1="2cm" svg:y1="2cm" svg:x2="8cm" svg:y2="2cm"/><draw:connector draw:type="line" draw:style-name="gr1" svg:x1="2cm" svg:y1="4cm" svg:x2="8cm" svg:y2="4cm"/>"#;
        for size in [0, 2, 4, 6] {
            let what = format!("a line of {weight}, size {size}");
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &Drawing { auto: auto.to_owned(), ..Drawing::new() }.common(&common).page(page));
            let (page, ids) = {
                let page = s.document().unwrap().pages.get(0).unwrap();
                (page.id, page.shapes.iter().map(|shape| shape.id).collect::<Vec<_>>())
            };
            let both = json!({ "page": page, "ids": ids, "begin_arrow": 13, "begin_arrow_size": size, "end_arrow": 4, "end_arrow_size": size });
            run(&mut s, "shape.format", both);
            let shown = ends(&mut s, page, &ids);
            assert_eq!(shown, vec![[json!(13), json!(size), json!(4), json!(size)]; 2], "{what}");
            let mut new = through_a_diacraft_file(&mut s, &dir, &what);
            assert_eq!(ends(&mut new, page, &ids), shown, "{what}");
        }
    }
}

/// The marker of another program has a size by the weight of the line, and the line keeps the size that it had, whatever weights it is given between two saves of one session.
#[test]
fn odg_line_end_sizes_of_another_program_stay_through_one_weight_after_another() {
    let common = r#"<draw:marker draw:name="Tip" svg:viewBox="0 0 20 30" svg:d="M10 0l-10 30h20z"/><style:style style:name="Ended" style:family="graphic"><style:graphic-properties draw:stroke="solid" draw:marker-end="Tip"/></style:style>"#;
    let auto = r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:stroke="solid" draw:marker-end="Tip" draw:marker-end-width="0.3cm"/></style:style><style:style style:name="gr2" style:family="graphic" style:parent-style-name="Ended"><style:graphic-properties draw:fill="none"/></style:style>"#;
    let line = |style: &str, y: u32| format!(r#"<draw:line draw:style-name="{style}" svg:x1="2cm" svg:y1="{y}cm" svg:x2="8cm" svg:y2="{y}cm"/>"#);
    for weights in [["8 pt", "0.24 pt", "3 pt"], ["3 pt", "8 pt", "0.5 pt"]] {
        let dir = Dir::new();
        let drawing = Drawing { auto: auto.to_owned(), ..Drawing::new() }.common(common).page(&(line("gr1", 2) + &line("gr2", 4)));
        let mut s = open_drawing(&dir, &drawing);
        let (page, ids) = {
            let page = s.document().unwrap().pages.get(0).unwrap();
            (page.id, page.shapes.iter().map(|shape| shape.id).collect::<Vec<_>>())
        };
        let shown = ends(&mut s, page, &ids);
        assert!(shown.iter().all(|[_, _, end, _]| *end == json!(13)), "the premise: {shown:?}");
        for weight in weights {
            for id in &ids {
                run(&mut s, "sheet.set_cell", json!({ "page": page, "id": id, "cell": "LineWeight", "formula": weight }));
            }
            run(&mut s, "file.save", json!({}));
            assert_eq!(ends(&mut s, page, &ids), shown, "{weight} of {weights:?}: the session");
            assert_eq!(ends(&mut opened(&dir.path("a.odg")), page, &ids), shown, "{weight} of {weights:?}: the file");
        }
    }
}

#[test]
fn odg_line_end_sizes_follow_a_theme_that_goes_and_the_save_tells_no_difference() {
    for (theme, variant) in [("cinderglow", 2), ("fernwood", 3), ("tidepool", 1)] {
        let what = format!("{theme} {variant}");
        let dir = Dir::new();
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "units": "us" }));
        for x in [2.0, 5.0] {
            run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "basic", "master": "rectangle", "x": x, "y": 9.0 }));
        }
        run(&mut s, "connector.add", json!({ "page": 1, "from": { "id": 1 }, "to": { "id": 2 } }));
        run(&mut s, "shape.format", json!({ "ids": [3], "end_arrow": 4 }));
        run(&mut s, "theme.apply", json!({ "theme": theme, "variant": variant }));
        run(&mut s, "file.save_as", json!({ "path": dir.path("themed.odg") }));
        let mut s = opened(&dir.path("themed.odg"));
        run(&mut s, "theme.apply", json!({ "theme": "none" }));
        let shown = ends(&mut s, 1, &[3]);
        let mut new = through_a_diacraft_file(&mut s, &dir, &what);
        assert_eq!(ends(&mut new, 1, &[3]), shown, "{what}");
    }
}

/// An arrowhead of DiaCraft's own that a style above names, with a width that the line's own style says alone, keeps its size through a new line weight saved in place.
#[test]
fn odg_line_end_sizes_of_an_end_of_a_common_style_with_its_own_width_stay_through_a_new_weight() {
    let common = r#"<draw:marker draw:name="DiaCraft_20_end_20_4" draw:display-name="DiaCraft end 4" svg:viewBox="0 0 20 30" svg:d="M10 0l-10 30h20z"/><style:style style:name="Ended" style:family="graphic"><style:graphic-properties draw:stroke="solid" svg:stroke-width="0.05cm" draw:marker-end="DiaCraft_20_end_20_4"/></style:style>"#;
    let auto = r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="Ended"><style:graphic-properties draw:fill="none" draw:marker-end-width="0.3cm"/></style:style>"#;
    let page = r#"<draw:line draw:style-name="gr1" svg:x1="2cm" svg:y1="2cm" svg:x2="8cm" svg:y2="2cm"/><draw:connector draw:type="line" draw:style-name="gr1" svg:x1="2cm" svg:y1="4cm" svg:x2="8cm" svg:y2="4cm"/>"#;
    for weights in [["8 pt", "0.24 pt", "3 pt"], ["3 pt", "8 pt", "0.5 pt"]] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &Drawing { auto: auto.to_owned(), ..Drawing::new() }.common(common).page(page));
        let (page, ids) = {
            let page = s.document().unwrap().pages.get(0).unwrap();
            (page.id, page.shapes.iter().map(|shape| shape.id).collect::<Vec<_>>())
        };
        let shown = ends(&mut s, page, &ids);
        assert!(shown.iter().all(|[_, _, end, _]| *end == json!(4)), "the premise: {shown:?}");
        for weight in weights {
            for id in &ids {
                run(&mut s, "sheet.set_cell", json!({ "page": page, "id": id, "cell": "LineWeight", "formula": weight }));
            }
            let said = run(&mut s, "file.save", json!({}))["checked"]["classes"].clone();
            assert_eq!(said, json!([]), "{weight} of {weights:?}: the check after the save");
            assert_eq!(ends(&mut s, page, &ids), shown, "{weight} of {weights:?}: the session");
            assert_eq!(ends(&mut opened(&dir.path("a.odg")), page, &ids), shown, "{weight} of {weights:?}: the file");
        }
    }
}
