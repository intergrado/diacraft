//! Lines of a file made at random, glued at random: the file that is saved draws what the session drew.

use diacraft_testkit::door::rng::Rng;
use diacraft_testkit_base::parts::Part;
use serde_json::json;

use super::{deep, element_of, glued_to, holds};
use crate::io::formats::odgfile::odg_file::{found_by_the_check, save_loose};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, content_of, open_bytes_in, open_drawing, rect};

/// How many drawings are made.
const DRAWINGS: usize = 120;

/// The line ends of the common styles.
const MARKERS: &str = r#"<draw:marker draw:name="Arrow" svg:viewBox="0 0 20 30" svg:d="M10 0l-10 30h20z"/><draw:marker draw:name="Disc" svg:viewBox="0 0 1131 1131" svg:d="M462 1118l-102-29-102-51-93-72-72-93-51-102-29-102-13-105 13-102 29-106 51-102 72-89 93-72 102-50 102-34 106-9 101 9 106 34 98 50 93 72 72 89 51 102 29 106 13 102-13 105-29 102-51 102-72 93-93 72-98 51-106 29-101 13z"/><draw:stroke-dash draw:name="Dash" draw:style="rect" draw:dots1="1" draw:dots1-length="0.3cm" draw:distance="0.15cm"/>"#;

/// A number of centimetres from `lo` to `hi`, a whole one, one of two decimals or one with many.
fn length(rng: &mut Rng, lo: usize, hi: usize) -> f64 {
    let whole = f64::from(u32::try_from(rng.between(lo, hi)).unwrap());
    match rng.below(3) {
        0 => whole,
        1 => whole + f64::from(u32::try_from(rng.below(100)).unwrap()) / 100.0,
        _ => whole + f64::from(u32::try_from(rng.below(7)).unwrap()) / 7.0,
    }
}

/// `centimetres` as a length in the unit `unit`.
fn text(centimetres: f64, unit: usize) -> String {
    match unit {
        0 => format!("{centimetres}cm"),
        1 => format!("{}mm", centimetres * 10.0),
        _ => format!("{}in", centimetres / 2.54),
    }
}

/// The style `ln` of a line at random: its stroke, its width, its colour, its two ends and its words.
fn style(rng: &mut Rng) -> String {
    let mut says = String::new();
    let mut say = |rng: &mut Rng, one_in: usize, what: &[&str]| {
        if rng.one_in(one_in) {
            says.push(' ');
            says.push_str(rng.pick(what).unwrap());
        }
    };
    say(rng, 2, &[r#"draw:stroke="dash" draw:stroke-dash="Dash""#, r#"draw:stroke="solid""#, r#"draw:stroke="none""#]);
    say(rng, 2, &[r#"svg:stroke-width="0cm""#, r#"svg:stroke-width="0.1cm""#, r#"svg:stroke-width="0.035cm""#]);
    say(rng, 2, &[r##"svg:stroke-color="#ff0000""##, r##"svg:stroke-color="#123456" svg:stroke-opacity="40%""##]);
    say(rng, 2, &[r#"draw:marker-start="Arrow""#, r#"draw:marker-start="Disc" draw:marker-start-width="0.4cm""#]);
    say(rng, 2, &[r#"draw:marker-end="Arrow" draw:marker-end-width="0.3cm""#, r#"draw:marker-end="Disc" draw:marker-end-center="true""#]);
    say(rng, 3, &[r#"svg:stroke-linecap="round""#, r#"svg:stroke-linecap="square""#, r#"svg:stroke-linecap="butt""#]);
    say(
        rng,
        4,
        &[
            r#"draw:textarea-vertical-align="top""#,
            r#"draw:textarea-horizontal-align="left""#,
            r#"fo:padding="0.2cm""#,
            r#"fo:wrap-option="no-wrap""#,
        ],
    );
    let words = rng.pick(&["", r##"<style:text-properties fo:color="#0000c0" fo:font-size="14pt"/>"##]).unwrap();
    format!(r#"<style:style style:name="ln" style:family="graphic"><style:graphic-properties{says}/>{words}</style:style>"#)
}

/// A line called `l` at random: its place, its unit, its layer, its words, a turn of its own, and the groups round it.
fn a_line(rng: &mut Rng) -> String {
    let unit = rng.below(3);
    let (x1, y1) = (length(rng, 1, 16), length(rng, 1, 24));
    let (x2, y2) = match rng.below(6) {
        0 => (length(rng, 1, 16), y1),
        1 => (x1, length(rng, 1, 24)),
        _ => (length(rng, 1, 16), length(rng, 1, 24)),
    };
    let place = if rng.one_in(5) {
        let (turn, dx, dy) = (length(rng, 0, 5), text(x1, unit), text(y1, unit));
        format!(
            r#"draw:transform="rotate ({turn}) translate ({dx} {dy})" svg:x1="0cm" svg:y1="0cm" svg:x2="{}" svg:y2="{}""#,
            text(3.0, unit),
            text(0.5, unit)
        )
    } else {
        format!(r#"svg:x1="{}" svg:y1="{}" svg:x2="{}" svg:y2="{}""#, text(x1, unit), text(y1, unit), text(x2, unit), text(y2, unit))
    };
    let layer = rng.pick(&[r#"draw:layer="layout""#, r#"draw:layer="controls""#, ""]).unwrap();
    let id = rng.pick(&["", r#"xml:id="way" draw:id="way""#]).unwrap();
    let inside = rng
        .pick(&["", "<text:p/>", "<text:p>seven</text:p>", "<text:p>words that go on for some way along the line</text:p><text:p>two</text:p>"])
        .unwrap();
    let mut out = format!(r#"<draw:line draw:style-name="ln" draw:text-style-name="P1" {layer} draw:name="l" {id} {place}>{inside}</draw:line>"#);
    for depth in 0..rng.below(3) {
        let beside = rect(&format!("beside{depth}"), (length(rng, 1, 14), length(rng, 1, 22), 2.0, 1.5), "");
        out = if rng.one_in(2) { format!("<draw:g>{out}{beside}</draw:g>") } else { format!("<draw:g>{beside}{out}</draw:g>") };
    }
    out
}

/// One drawing: glued, saved, opened again and moved; then the other end, or the end let go, and the same.
fn one(case: usize) -> Result<(), String> {
    let mut rng = Rng::for_case(0x31, "a line glued", case);
    let mut drawing = Drawing::new().common(MARKERS);
    drawing.auto.push_str(&style(&mut rng));
    let shapes = [("A", (10.0, 4.0, 4.0, 2.0)), ("B", (3.0, 17.0, 3.0, 3.0))].map(|(name, frame)| rect(name, frame, name));
    let drawing = drawing.page(&format!("{}{}{}", shapes[0], a_line(&mut rng), shapes[1]));
    let dir = Dir::new();
    let flat = rng.one_in(5);
    let file = if flat { "a.fodg" } else { "a.odg" };
    let mut s = if flat { open_bytes_in(&dir, file, &drawing.flat_bytes()) } else { open_drawing(&dir, &drawing) };
    for round in 0..3 {
        if let Some(group) = s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|x| !x.children.is_empty()).map(|x| x.id)
            && rng.one_in(3)
        {
            run(&mut s, "shape.rotate", json!({ "ids": [group], "by": rng.between(1, 359) }));
        }
        let (line, _) = deep(s.document().unwrap(), "l");
        for end in ["begin", "end"] {
            if round > 0 && rng.one_in(3) {
                run(
                    &mut s,
                    "connector.reconnect",
                    json!({ "id": line, "end": end, "target": { "x": length(&mut rng, 1, 6), "y": length(&mut rng, 1, 10) } }),
                );
            } else if rng.one_in(2) || (round == 0 && end == "end" && glued_to(s.document().unwrap(), "l") == [None, None]) {
                let point = if rng.one_in(4) { None } else { u32::try_from(rng.below(4)).ok() };
                let name = *rng.pick(&["A", "B"]).unwrap();
                // (Two ends are not glued to one place.)
                let other = glued_to(s.document().unwrap(), "l")[usize::from(end == "begin")].clone();
                let taken = other.is_some_and(|(held, part)| held == name && part == point.map_or(3, |point| 100 + point));
                let to = deep(s.document().unwrap(), if taken { if name == "A" { "B" } else { "A" } } else { name }).0;
                let target = point.map_or_else(|| json!({ "id": to }), |point| json!({ "id": to, "point": point }));
                run(&mut s, "connector.reconnect", json!({ "id": line, "end": end, "target": target }));
            }
        }
        let saved = save_loose(&mut s);
        if saved["checked"]["classes"].as_array().is_none_or(|classes| !classes.is_empty()) {
            return Err(format!("round {round}: the check after the save: {}{}", saved["checked"], found_by_the_check(&s, &saved)));
        }
        holds(&dir, &mut s, file).map_err(|why| format!("round {round}: {why}"))?;
        if save_loose(&mut s)["edited"] != false {
            return Err(format!("round {round}: a second save is an edit"));
        }
        if !flat && element_of(&content_of(&dir.read(file)), "l").0 != "draw:connector" {
            return Err(format!("round {round}: the element"));
        }
        if rng.one_in(2) {
            s = opened(&dir.path(file));
        }
    }
    Ok(())
}

fn a_line_glued_at_random_is_drawn_again(part: Part) {
    let misses: Vec<String> = part.of(0..DRAWINGS).filter_map(|case| one(case).err().map(|why| format!("drawing {case}: {why}"))).collect();
    assert!(misses.is_empty(), "{} misses:\n{}", misses.len(), misses.join("\n"));
}
diacraft_testkit_base::in_parts!(a_line_glued_at_random_is_drawn_again: part_1, part_2, part_3);
