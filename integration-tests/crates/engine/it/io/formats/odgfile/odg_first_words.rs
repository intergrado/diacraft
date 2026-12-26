//! **Words that a file gives no style of their own, before words that have one, are measured as they are drawn**: a frame that grows with
//! its words is as wide as they are, so words which are taken for smaller ones wrap in a frame that has room for them, and stand on one line when the file is opened again.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_frame_units::named;
use crate::io::formats::odgfile::odg_page_drawn::drawn_again;
use crate::run;
use crate::support::lines_drawn::lines_drawn;
use crate::support::odg_build::{Dir, Drawing, open_drawing};

/// How the later words differ from the first ones.
const LATER: [(&str, &str); 5] = [
    ("raised", r#"style:text-position="super 58%""#),
    ("small", r#"fo:font-size="6pt""#),
    ("large", r#"fo:font-size="24pt""#),
    ("bold", r#"fo:font-weight="bold""#),
    ("red", r##"fo:color="#cc2222""##),
];

/// A frame 6 cm wide and as high as its words, which stand at the side `align`: "Berth 14/left", "b" as `later` has it, and a blank with no style. The first words have a style that says only their
/// size, or none.
fn drawing(later: &str, align: &str, first_has_a_style: bool) -> Drawing {
    let new = Drawing::new();
    let auto = format!(
        concat!(
            "{}",
            r#"<style:style style:name="grows" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="none" draw:textarea-horizontal-align="{}" draw:auto-grow-height="true"/></style:style>"#,
            r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-size="14pt"/></style:style>"#,
            r#"<style:style style:name="T2" style:family="text"><style:text-properties {}/></style:style>"#,
        ),
        new.auto, align, later
    );
    let usual = r#"<style:default-style style:family="graphic"><style:text-properties fo:font-size="14pt" fo:font-family="'Liberation Sans'"/></style:default-style>"#;
    let named = if first_has_a_style { r#" text:style-name="T1""# } else { "" };
    let frame = format!(
        r#"<draw:frame draw:name="label" draw:style-name="grows" svg:x="3cm" svg:y="3cm" svg:width="6cm"><draw:text-box><text:p><text:span{named}>Berth 14/left</text:span><text:span text:style-name="T2">b</text:span><text:span> </text:span></text:p></draw:text-box></draw:frame>"#
    );
    Drawing { auto, ..new }.common(usual).page(&frame)
}

fn block_width(s: &Session) -> f64 {
    let sheet = &named(s.document().unwrap(), "label").sheet;
    sheet.cell("TxtWidth").and_then(|cell| cell.value.as_ref()?.number()).expect("a block as wide as its words")
}

#[test]
fn odg_a_frame_is_as_wide_as_its_words_whether_the_first_ones_have_a_style_or_not() {
    for (name, later) in LATER {
        let [plain, styled] = [false, true].map(|styled| {
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &drawing(later, "left", styled));
            let lines = lines_drawn(&mut s, &dir);
            assert!(lines.iter().any(|(_, line)| line.starts_with("Berth 14/left")), "{name}, a style {styled}: the frame has room for {lines:?}");
            block_width(&s)
        });
        assert!((plain - styled).abs() < 1e-6, "{name}: {plain} inch, and {styled} where the first words name their size");
    }
}

#[test]
fn odg_a_frame_of_words_in_two_styles_is_drawn_alike_when_the_file_is_opened_again() {
    let edits: [(&str, Value); 4] = [
        ("text.format", json!({ "bold": true })),
        ("text.format", json!({ "size": 20 })),
        ("text.format", json!({ "italic": true, "start": 0, "end": 5 })),
        ("shape.move", json!({ "dx": 0.5, "dy": 0.25 })),
    ];
    for (name, later) in LATER {
        for align in ["left", "center", "right"] {
            for (command, params) in &edits {
                for native in [false, true] {
                    let dir = Dir::new();
                    let mut s = open_drawing(&dir, &drawing(later, align, false));
                    if native {
                        run(&mut s, "file.save_as", json!({ "path": dir.path("between.diacraft") }));
                        s = Session::isolated();
                        run(&mut s, "file.open", json!({ "path": dir.path("between.diacraft") }));
                    }
                    let mut params = params.clone();
                    params["ids"] = json!([named(s.document().unwrap(), "label").id]);
                    run(&mut s, command, params.clone());
                    if native {
                        run(&mut s, "file.save_as", json!({ "path": dir.path("after.odg") }));
                    }
                    drawn_again(
                        &mut s,
                        &dir,
                        &format!("the later words {name}, at the {align}, {command} {params}, by way of a .diacraft file {native}"),
                    );
                }
            }
        }
    }
}
