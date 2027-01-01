//! Texts of random paragraphs, runs and rows, saved into an `.odg` and read again: each character has the look it had, by both writers.
//! The letters are Latin, Chinese, Arabic and Hebrew, the rows hold formulas, are alike or are used by nothing, and the paragraphs of the file lean on styles
//! that say a look of their own.

use std::fmt::Write as _;
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, Document, FormulaSlot, Owner, Resolver, Row, RowKey, Section, ShapeRef, SheetRef, Text, TextPart, Value, root_text,
};
use diacraft_odg::{Limits, WriteError, WriteOptions, read, write_with};
use diacraft_testkit_base::rng::SplitMix;

use crate::support::drawing::Drawing;
use crate::write::model::text_model::model_text::without_extension;
use crate::write::plan::write_core::{Open, open, open_bytes, part, real, shape_mut};
use crate::write::text::write_runs::{id_of, set_parts, shape, the_shape};

/// What a run's look is made of, and what a paragraph's is.
const RUN: [&str; 14] = [
    "Size",
    "Style",
    "DblUnderline",
    "Strikethru",
    "DoubleStrikethrough",
    "Overline",
    "Case",
    "Pos",
    "Color",
    "Letterspace",
    "FontScale",
    "Font",
    "AsianFont",
    "LangID",
];
/// The cells that name a face, and the one that shows a bullet, by the section they are in: no attribute of a style says that there is none.
const NONES: [(&str, &[&str]); 2] = [("Character", &["Font", "AsianFont", "ComplexScriptFont"]), ("Paragraph", &["Bullet"])];
const PARAGRAPH: [&str; 10] = ["HorzAlign", "Flags", "IndLeft", "IndRight", "IndFirst", "SpBefore", "SpAfter", "SpLine", "Bullet", "BulletStr"];

/// The styles the paragraphs and spans of the file name: an italic paragraph style, one of a size, a span style with a slanted parent, a bold red one and one of a size.
const AUTO: &str = r##"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/><style:text-properties fo:font-style="italic"/></style:style><style:style style:name="P2" style:family="paragraph"><style:paragraph-properties fo:margin-left="0.5cm"/><style:text-properties fo:font-size="20pt" fo:color="#00aa00"/></style:style><style:style style:name="P3" style:family="paragraph"><style:paragraph-properties fo:text-align="end"/></style:style><style:style style:name="T1" style:family="text" style:parent-style-name="Em"><style:text-properties style:text-underline-style="solid"/></style:style><style:style style:name="T2" style:family="text"><style:text-properties fo:font-weight="bold" fo:color="#cc0000"/></style:style><style:style style:name="T3" style:family="text"><style:text-properties fo:font-size="9pt"/></style:style>"##;
const COMMON: &str =
    r#"<style:style style:name="Em" style:family="text"><style:text-properties fo:font-style="italic" fo:letter-spacing="0.05cm"/></style:style>"#;

/// The default style of a drawing as other programs write it, with a language for each type of script: the reader then gives the letters of each type a run of their own.
const LANGUAGES: &str = r#"<style:default-style style:family="graphic"><style:text-properties fo:language="en" fo:country="US" style:language-asian="zh" style:country-asian="CN" style:language-complex="ar" style:country-complex="SA"/></style:default-style>"#;

const LETTERS: [&[char]; 5] = [&['a', 'b', 'c'], &['漢', '字', '文'], &['ا', 'ب', 'ت'], &['א', 'ב', 'ג'], &['1', ' ', '.']];

/// One character of a text, with the rows it is on.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Glyph {
    c: char,
    run: u32,
    paragraph: u32,
}

fn pick<T: Copy>(rng: &mut SplitMix, from: &[T]) -> T {
    from[rng.below(from.len())]
}

fn one_in(rng: &mut SplitMix, n: usize) -> bool {
    rng.below(n) == 0
}

fn number(rng: &mut SplitMix, from: &[f64]) -> Value {
    Value::from_number(pick(rng, from)).unwrap()
}

/// A value a row may hold for the cell `name`.
fn value(rng: &mut SplitMix, name: &str) -> Value {
    match name {
        "Size" => number(rng, &[0.0, 0.125, 0.25, 0.5]),
        "Style" => Value::from_number(rng.below(64) as f64).unwrap(),
        "Case" | "Pos" => number(rng, &[0.0, 1.0, 2.0]),
        "Color" => Value::from_text(pick(rng, &["#ff0000", "#0000ff", "#808080", "0"])),
        "Letterspace" => number(rng, &[0.0, 0.05]),
        "FontScale" => number(rng, &[1.0, 0.75]),
        "Font" | "AsianFont" => Value::from_text(pick(rng, &["Liberation Serif", "DejaVu Sans"])),
        "LangID" => Value::from_text(pick(rng, &["de-DE", "zh-CN", "ar-SA"])),
        "HorzAlign" => number(rng, &[0.0, 1.0, 2.0, 3.0]),
        "IndLeft" | "IndRight" | "IndFirst" | "SpBefore" | "SpAfter" => number(rng, &[0.0, 0.25]),
        "SpLine" => number(rng, &[-1.2, -1.0, 0.0, 0.4]),
        "Bullet" => number(rng, &[0.0, 0.0, 1.0]),
        "BulletStr" => Value::from_text(pick(rng, &["", "*"])),
        _ => number(rng, &[0.0, 1.0]),
    }
}

/// A row of some of the cells `names`, now and then with a formula in one of them.
fn random_row(rng: &mut SplitMix, ix: u32, names: &[&str]) -> Row {
    let mut row = Row { ix: Some(ix), ..Row::default() };
    let share = pick(rng, &[2, 4, 12]);
    for name in names {
        if one_in(rng, share) {
            let value = value(rng, name);
            let cell = if one_in(rng, 12) { Cell::with_formula("Scratch.A1", Some(value)) } else { Cell::constant(value) };
            row.cells.insert(CellName::new(name), cell);
        }
    }
    row
}

fn put_rows(o: &mut Open, name: &str, rows: Vec<Row>) {
    let id = id_of(&o.doc);
    let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
    sheet.sections.retain(|s| s.name.as_str() != name);
    if !rows.is_empty() {
        let mut section = Section::new(name, None);
        section.rows = rows.into_iter().map(Arc::new).collect();
        sheet.sections.push(Arc::new(section));
    }
}

fn rows_of(o: &Open, name: &str) -> Vec<Row> {
    the_shape(&o.doc).sheet.sections.iter().filter(|s| s.name.as_str() == name).flat_map(|s| s.rows.iter().map(|r| Row::clone(r))).collect()
}

/// The characters of the shape's text with their rows: the paragraph's is the one in force at its end.
fn glyphs(doc: &Document) -> Vec<Glyph> {
    let (mut run, mut paragraph, mut from) = (0, 0, 0);
    let mut out: Vec<Glyph> = Vec::new();
    for part in the_shape(doc).text.iter().flat_map(|t| t.parts.iter()) {
        match part {
            TextPart::Cp(ix) => run = *ix,
            TextPart::Pp(ix) => paragraph = *ix,
            TextPart::Chars(chars) => {
                for c in chars.chars() {
                    out.push(Glyph { c, run, paragraph });
                    if c == '\n' {
                        out[from..].iter_mut().for_each(|g| g.paragraph = paragraph);
                        from = out.len();
                    }
                }
            }
            _ => {}
        }
    }
    out[from..].iter_mut().for_each(|g| g.paragraph = paragraph);
    out
}

/// Puts `glyphs` on the shape as its text, a marker where a row changes and now and then where none does (a paragraph is on the row its first character has). What the text held of its file goes with it or stays.
fn put_glyphs(rng: &mut SplitMix, o: &mut Open, glyphs: &[Glyph]) {
    let mut parts: Vec<TextPart> = Vec::new();
    let mut before: Option<Glyph> = None;
    let mut chars = String::new();
    for g in glyphs {
        let opens = before.is_none_or(|b| b.c == '\n');
        let moves = before.is_none_or(|b| b.run != g.run) || one_in(rng, 12);
        let steps = opens && (before.is_none_or(|b| b.paragraph != g.paragraph) || one_in(rng, 6));
        if (moves || steps) && !chars.is_empty() {
            parts.push(TextPart::Chars(Arc::from(std::mem::take(&mut chars))));
        }
        if moves {
            parts.push(TextPart::Cp(g.run));
        }
        if steps {
            parts.push(TextPart::Pp(g.paragraph));
        }
        chars.push(g.c);
        before = Some(*g);
    }
    if !chars.is_empty() {
        parts.push(TextPart::Chars(Arc::from(chars)));
    }
    let id = id_of(&o.doc);
    let shape = shape_mut(&mut o.doc, 0, id);
    let held = if one_in(rng, 2) { shape.text.as_ref().map(|t| t.ext.clone()).unwrap_or_default() } else { Default::default() };
    shape.text = Some(Arc::new(Text { parts, ext: held }));
}

/// What the rows of one character come to, as they are shown: each cell as the shape gives it, two cells that say one line taken together.
fn look(res: &Resolver<'_>, at: &SheetRef, section: &str, ix: u32, names: &[&str]) -> String {
    let found = |name: &str| {
        let cell = res.resolve_or_root(at, &CellAddr::in_row(section, None, RowKey::Ix(ix), name)).and_then(|r| r.value.cell);
        let assumed = || root_text::CELLS.iter().find(|c| c.section == Some(section) && c.name == name).map_or("0", |c| c.value);
        let formula = cell.and_then(|c| if let FormulaSlot::Local(_) = c.formula { c.formula.text().map(str::to_owned) } else { None });
        (cell.and_then(|c| c.value.clone()).unwrap_or_else(|| Value::from_text(assumed())), formula)
    };
    let on = |name: &str| found(name).0.number().unwrap_or(0.0) != 0.0;
    let mut out = String::new();
    for name in names {
        let (value, formula) = found(name);
        let shown = match *name {
            "Style" => {
                let bits = value.number().unwrap_or(0.0) as u32;
                format!("{}", if on("DblUnderline") { bits | 4 } else { bits })
            }
            "Strikethru" => format!("{}", on("Strikethru") || on("DoubleStrikethrough")),
            "Color" if value.number() == Some(0.0) => "#000000".to_owned(),
            "Color" => value.text().to_ascii_lowercase(),
            "Font" | "AsianFont" | "ComplexScriptFont" | "LangID" | "BulletStr" => value.text().to_owned(),
            _ => format!("{:.4}", value.number().unwrap_or(0.0) + 0.0),
        };
        write!(out, "{name}={shown};").unwrap();
        if let Some(formula) = formula {
            write!(out, "{name}:{formula};").unwrap();
        }
    }
    out
}

/// Each character of the shape's text with its look and its paragraph's. A line's end shows nothing. In a drawing that states a language for each type of script (`spoken`), a row that names none
/// is in the language of its letters once it is read, and the language is no part of the look.
fn looks(doc: &Document, spoken: bool) -> Vec<(char, String, String)> {
    let run_cells: Vec<&str> = RUN.into_iter().filter(|name| !spoken || *name != "LangID").chain(["ComplexScriptFont"]).collect();
    let res = Resolver::new(doc);
    let page = doc.pages.get(0).unwrap();
    let place = page.shapes.iter().position(|s| s.id == id_of(doc)).unwrap();
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(page.id), u32::try_from(place).unwrap()));
    let mut run_looks = std::collections::HashMap::new();
    let mut paragraph_looks = std::collections::HashMap::new();
    glyphs(doc)
        .iter()
        .map(|g| {
            let run = if g.c == '\n' {
                String::new()
            } else {
                run_looks.entry(g.run).or_insert_with(|| look(&res, &at, "Character", g.run, &run_cells)).clone()
            };
            let paragraph = paragraph_looks.entry(g.paragraph).or_insert_with(|| look(&res, &at, "Paragraph", g.paragraph, &PARAGRAPH)).clone();
            (g.c, run, paragraph)
        })
        .collect()
}

/// The paragraphs of the file: up to three, each of stretches that are raw or in a span of one of the styles.
fn markup(rng: &mut SplitMix) -> String {
    let mut out = String::new();
    for _ in 0..=rng.below(3) {
        let style = pick(rng, &["", " text:style-name=\"P1\"", " text:style-name=\"P2\"", " text:style-name=\"P3\""]);
        let mut inner = String::new();
        for _ in 0..rng.below(4) {
            let mut letters = String::new();
            for _ in 0..=rng.below(3) {
                let script = pick(rng, &LETTERS[..4]);
                letters.push(pick(rng, script));
            }
            match pick(rng, &["", "T1", "T2", "T3"]) {
                "" => inner.push_str(&letters),
                name => write!(inner, "<text:span text:style-name=\"{name}\">{letters}</text:span>").unwrap(),
            }
        }
        // Now and then the stretch ends in a link, which has the looks of its letters as any have.
        if !inner.is_empty() && one_in(rng, 3) {
            let link = format!("{}<text:span text:style-name=\"T1\">{}</text:span>", pick(rng, LETTERS[0]), pick(rng, LETTERS[1]));
            write!(inner, "<text:a xlink:href=\"https://example.org\">{link}</text:a>").unwrap();
        }
        write!(out, "<text:p{style}>{inner}</text:p>").unwrap();
    }
    out
}

/// A text of up to four paragraphs on `runs` rows and `paragraphs` rows.
fn random_glyphs(rng: &mut SplitMix, runs: usize, paragraphs: usize) -> Vec<Glyph> {
    let mut out = Vec::new();
    for k in 0..=rng.below(4) {
        let paragraph = rng.below(paragraphs) as u32;
        if k > 0 {
            let last: Glyph = out.last().copied().unwrap_or(Glyph { c: 'a', run: 0, paragraph });
            out.push(Glyph { c: '\n', ..last });
        }
        for _ in 0..rng.below(4) {
            let (run, letters) = (rng.below(runs) as u32, pick(rng, &LETTERS));
            for _ in 0..=rng.below(3) {
                out.push(Glyph { c: pick(rng, letters), run, paragraph });
            }
        }
    }
    out
}

/// Rows of both kinds, some alike and some that no character uses, and a text on them.
fn put_random_text(rng: &mut SplitMix, o: &mut Open) {
    let (runs, paragraphs) = (1 + rng.below(4), 1 + rng.below(3));
    for (section, count, names) in [("Character", runs, &RUN[..]), ("Paragraph", paragraphs, &PARAGRAPH[..])] {
        let mut rows: Vec<Row> = Vec::new();
        for ix in 0..count as u32 {
            let row = match rows.last() {
                Some(alike) if one_in(rng, 3) => Row { ix: Some(ix), ..alike.clone() },
                _ => random_row(rng, ix, names),
            };
            rows.push(row);
        }
        put_rows(o, section, rows);
    }
    let text = random_glyphs(rng, runs, paragraphs);
    put_glyphs(rng, o, &text);
}

/// One edit as a person makes it: letters or a break typed, a stretch taken out, or a stretch given a look, on a row of all its source shows and the cell changed.
fn edit_text(rng: &mut SplitMix, o: &mut Open) {
    let mut text = glyphs(&o.doc);
    let at = rng.below(text.len() + 1);
    let beside = at.checked_sub(1).and_then(|k| text.get(k)).or(text.first()).copied().unwrap_or(Glyph { c: 'a', run: 0, paragraph: 0 });
    let paragraph = text[at..].iter().find(|g| g.c == '\n').or(text.last()).map_or(0, |g| g.paragraph);
    let end = (at + 1 + rng.below(4)).min(text.len());
    match rng.below(4) {
        0 => {
            let letters = pick(rng, &LETTERS);
            let typed: Vec<Glyph> = (0..=rng.below(3)).map(|_| Glyph { c: pick(rng, letters), run: beside.run, paragraph }).collect();
            text.splice(at..at, typed);
        }
        1 => text.insert(at, Glyph { c: '\n', run: beside.run, paragraph }),
        2 if at < end => {
            text.drain(at..end);
        }
        _ if at < end => {
            let mut rows = rows_of(o, "Character");
            let source = text[at].run;
            let ix = rows.iter().filter_map(|r| r.ix).max().map_or(1, |ix| ix + 1);
            let mut row = whole_row(&o.doc, source, ix);
            let name = pick(rng, &["Size", "Style", "Color", "Strikethru", "Letterspace"]);
            row.cells.insert(CellName::new(name), Cell::constant(value(rng, name)));
            if !rows.iter().any(|r| r.ix == Some(0)) {
                rows.insert(0, Row { ix: Some(0), ..Row::default() });
            }
            rows.push(row);
            put_rows(o, "Character", rows);
            text[at..end].iter_mut().filter(|g| g.run == source).for_each(|g| g.run = ix);
        }
        _ => {}
    }
    put_glyphs(rng, o, &text);
}

/// The row `ix` of every cell that row `source` shows, as the engine makes one for a stretch it formats.
fn whole_row(doc: &Document, source: u32, ix: u32) -> Row {
    let res = Resolver::new(doc);
    let page = doc.pages.get(0).unwrap();
    let place = page.shapes.iter().position(|s| s.id == id_of(doc)).unwrap();
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(page.id), u32::try_from(place).unwrap()));
    let mut row = Row { ix: Some(ix), ..Row::default() };
    for name in RUN {
        let found = res.resolve_or_root(&at, &CellAddr::in_row("Character", None, RowKey::Ix(source), name)).and_then(|r| r.value.cell);
        let assumed = root_text::CELLS.iter().find(|c| c.section == Some("Character") && c.name == name).map(|c| Value::from_text(c.value));
        if let Some(value) = found.and_then(|c| c.value.clone()).or(assumed) {
            row.cells.insert(CellName::new(name), Cell::constant(value));
        }
    }
    row
}

/// The places where the looks of two texts differ, in words.
fn differences(was: &[(char, String, String)], now: &[(char, String, String)]) -> Vec<String> {
    let text = |looks: &[(char, String, String)]| looks.iter().map(|(c, ..)| *c).collect::<String>();
    if text(was) != text(now) {
        return vec![format!("the text {:?} is {:?}", text(was), text(now))];
    }
    let cells = |a: &str, b: &str| -> String {
        let of = |s: &str| s.split(';').map(str::to_owned).collect::<Vec<_>>();
        let (a, b) = (of(a), of(b));
        let gone: Vec<&String> = a.iter().filter(|x| !b.contains(x)).collect();
        let come: Vec<&String> = b.iter().filter(|x| !a.contains(x)).collect();
        format!("{gone:?} is {come:?}")
    };
    let mut out = Vec::new();
    for (k, (a, b)) in was.iter().zip(now).enumerate() {
        if a.1 != b.1 {
            out.push(format!("character {k} ({:?}): {}", a.0, cells(&a.1, &b.1)));
        }
        if a.2 != b.2 {
            out.push(format!("the paragraph of character {k}: {}", cells(&a.2, &b.2)));
        }
    }
    out
}

/// Saves of random texts, tried until `cases` are made: what each lost, with the seed it is made again from. A save refused in words loses nothing, and most must be made.
fn lost(first_seed: u64, cases: u64, one: impl Fn(&mut SplitMix) -> Result<(Vec<String>, String), WriteError>) {
    let (mut made, mut words) = (0u64, std::collections::BTreeMap::new());
    let mut lost: Vec<String> = Vec::new();
    for seed in first_seed..first_seed + cases {
        match one(&mut SplitMix(seed)) {
            Ok((differences, content)) => {
                made += 1;
                if !differences.is_empty() {
                    lost.push(format!("seed {seed}: {}\n{content}", differences.join("\n    ")));
                }
            }
            Err(WriteError::Unsupported(why)) => *words.entry(why).or_insert(0u64) += 1,
            Err(other) => lost.push(format!("seed {seed}: {other}")),
        }
    }
    assert!(lost.is_empty(), "{} of {made} saves lost a look (refused: {words:?})\n{}", lost.len(), lost[..lost.len().min(4)].join("\n\n"));
    assert!(made * 2 > cases, "only {made} of {cases} were saved: {words:?}");
}

/// The part of the content that says the shape and its styles.
fn told(bytes: &[u8]) -> String {
    let content = part(bytes, "content.xml");
    let from = content.find("<office:automatic-styles>").unwrap_or(0);
    content[from..].to_owned()
}

/// A drawing with a text of one shape. Every second one states its languages.
fn a_drawing(rng: &mut SplitMix) -> Open {
    let languages = if rng.0.is_multiple_of(2) { LANGUAGES } else { "" };
    open(&Drawing::a4().auto(AUTO).common(languages).common(COMMON).page(&shape("x", "1cm", &markup(rng))))
}

/// A drawing whose styles all show, for a save into its file: one empty paragraph with a style is made again, for the first text put in it takes that style, which the drawing does not show
/// while the text is empty.
fn a_drawing_that_shows_its_styles(rng: &mut SplitMix) -> Open {
    loop {
        let o = a_drawing(rng);
        if !glyphs(&o.doc).is_empty() || !part(&o.bytes, "content.xml").contains("<text:p text:style-name") {
            return o;
        }
    }
}

/// A drawing whose styles name faces: the paragraph's, a span's, the parent of a span's, and that of the shape in every second one.
fn a_drawing_of_faces(rng: &mut SplitMix) -> Open {
    let faces = r#"fo:font-family="Arial" style:font-family-asian="SimSun""#;
    let auto = AUTO.replace("fo:font-size=\"20pt\"", &format!("fo:font-size=\"20pt\" {faces}"));
    let auto = auto.replace("fo:font-weight=\"bold\"", "fo:font-weight=\"bold\" style:font-family-complex=\"Arial\"");
    let common = COMMON.replace("fo:font-style=\"italic\"", &format!("fo:font-style=\"italic\" {faces}"));
    let shape_style =
        r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="Faced"><style:graphic-properties/></style:style>"#;
    let faced = format!("<style:style style:name=\"Faced\" style:family=\"graphic\"><style:text-properties {faces}/></style:style>");
    let styled = if one_in(rng, 2) { "draw:name=\"x\" draw:style-name=\"gr1\"" } else { "draw:name=\"x\"" };
    loop {
        let body = shape("x", "1cm", &markup(rng)).replacen("draw:name=\"x\"", styled, 1);
        let o = open(&Drawing::a4().auto(&auto).auto(shape_style).common(&common).common(&faced).page(&body));
        if !glyphs(&o.doc).is_empty() {
            return o;
        }
    }
}

/// Gives every row each of the cells of [`NONES`], as the rows that the text commands make hold them: "none" more often than not.
fn put_nones(rng: &mut SplitMix, o: &mut Open) {
    for (section, names) in NONES {
        let mut rows = rows_of(o, section);
        for row in &mut rows {
            for name in names {
                let value = Value::from_text(pick(rng, if *name == "Bullet" { &["0", "0", "1"] } else { &["0", "0", "DejaVu Sans"] }));
                row.cells.insert(CellName::new(name), Cell::constant(value));
            }
        }
        put_rows(o, section, rows);
    }
}

/// What the text of `o` lost in the drawing `back`, which is `o` saved and read again.
fn lost_in(o: &Open, back: &Open) -> Vec<String> {
    let spoken = part(&o.bytes, "styles.xml").contains("style:language-asian");
    differences(&looks(&o.doc, spoken), &looks(&back.doc, spoken))
}

/// The save into the file, and what is lost when it is read again.
fn saved_into_the_file(o: &Open) -> Result<(Vec<String>, String), WriteError> {
    let saved = real(&o.doc, &o.bytes, &o.index)?;
    let back = open_bytes(saved.bytes.clone());
    Ok((lost_in(o, &back), told(&saved.bytes)))
}

#[test]
fn a_random_text_saved_into_its_file_has_each_look_on_its_character() {
    lost(1, 300, |rng| {
        let mut o = a_drawing_that_shows_its_styles(rng);
        put_random_text(rng, &mut o);
        saved_into_the_file(&o)
    });
}

#[test]
fn a_random_text_written_from_the_model_has_each_look_on_its_character() {
    lost(10_001, 300, |rng| {
        let mut o = a_drawing(rng);
        put_random_text(rng, &mut o);
        let saved = write_with(&o.doc, None, &WriteOptions::default())?;
        let back = open_bytes(saved.bytes.clone());
        Ok((lost_in(&o, &back), told(&saved.bytes)))
    });
}

/// The text of a file is typed in, broken, cut and formatted, and saved after each edit.
#[test]
fn a_text_of_a_file_keeps_each_look_through_edits_and_saves() {
    lost(20_001, 300, |rng| {
        let mut o = a_drawing_that_shows_its_styles(rng);
        let mut last = (Vec::new(), String::new());
        for _ in 0..3 {
            // (A text cut to nothing leaves one empty paragraph with its style.)
            if glyphs(&o.doc).is_empty() {
                break;
            }
            edit_text(rng, &mut o);
            let saved = real(&o.doc, &o.bytes, &o.index)?;
            let back = open_bytes(saved.bytes.clone());
            last = (lost_in(&o, &back), told(&saved.bytes));
            if !last.0.is_empty() {
                break;
            }
            o = back;
        }
        Ok(last)
    });
}

/// A drawing whose rows ride in DiaCraft's data is opened and edited again: a letter typed, a break or a stretch of another look leaves the rest as it was.
#[test]
fn a_text_that_rides_is_edited_after_it_is_opened_again() {
    lost(30_001, 300, |rng| {
        let mut o = a_drawing_that_shows_its_styles(rng);
        put_random_text(rng, &mut o);
        let saved = real(&o.doc, &o.bytes, &o.index)?;
        let mut o = open_bytes(saved.bytes.clone());
        edit_text(rng, &mut o);
        saved_into_the_file(&o)
    });
}

/// Rows that name no face and show no bullet stay so over the styles of the file that name faces, in the file, in a drawing written anew, and in one written anew from the file.
#[test]
fn a_random_text_of_no_face_over_styles_that_name_one_keeps_each_look() {
    lost(40_001, 300, |rng| {
        let mut o = a_drawing_of_faces(rng);
        put_random_text(rng, &mut o);
        put_nones(rng, &mut o);
        let into = open_bytes(real(&o.doc, &o.bytes, &o.index)?.bytes);
        let mut all = lost_in(&o, &into);
        let mut content = told(&into.bytes);
        for (what, from) in [("written anew", &o), ("written anew from the file", &into)] {
            let anew = open_bytes(write_with(&from.doc, None, &WriteOptions::default())?.bytes);
            let differences = lost_in(&o, &anew);
            if !differences.is_empty() {
                write!(content, "\n{what}:\n{}", told(&anew.bytes)).unwrap();
            }
            all.extend(differences.into_iter().map(|difference| format!("{what}: {difference}")));
        }
        Ok((all, content))
    });
}

/// Each letter of the shape's text that is no field's, with the language its row gives it.
fn languages(doc: &Document) -> Vec<(char, String)> {
    let res = Resolver::new(doc);
    let page = doc.pages.get(0).unwrap();
    let place = page.shapes.iter().position(|s| s.id == id_of(doc)).unwrap();
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(page.id), u32::try_from(place).unwrap()));
    let (mut row, mut out) = (0, Vec::new());
    for part in the_shape(doc).text.iter().flat_map(|t| t.parts.iter()) {
        match part {
            TextPart::Cp(ix) => row = *ix,
            TextPart::Chars(c) => {
                let cell = res.resolve_or_root(&at, &CellAddr::in_row("Character", None, RowKey::Ix(row), "LangID")).and_then(|r| r.value.cell);
                let tag = cell.and_then(|c| c.value.clone()).map_or_else(String::new, |v| v.text().to_owned());
                out.extend(c.chars().map(|letter| (letter, tag.clone())));
            }
            _ => {}
        }
    }
    out
}

/// A row of a section of the cell `name`.
fn one_cell(ix: u32, name: &str, cell: Cell) -> Row {
    Row { ix: Some(ix), cells: [(CellName::new(name), cell)].into_iter().collect(), ..Row::default() }
}

/// Rows of one language each, and stretches of letters of one script with fields among them whose letters are of another: written anew, each letter but a field's has the language of its row, as a
/// program that reads only the standard's markup finds it.
#[test]
fn random_letters_beside_fields_keep_their_language() {
    const TAGS: [&str; 4] = ["de-DE", "zh-CN", "ar-SA", "he-IL"];
    lost(50_001, 300, |rng| {
        let mut o = open(&Drawing::a4().page(&shape("x", "1cm", "<text:p>x</text:p>")));
        let tags: Vec<&str> = (0..=rng.below(3)).map(|_| pick(rng, &TAGS)).collect();
        let rows = (0u32..).zip(&tags).map(|(ix, tag)| one_cell(ix, "LangID", Cell::constant(Value::from_text(tag))));
        put_rows(&mut o, "Character", rows.collect());
        let (mut parts, mut wanted, mut fields) = (Vec::new(), Vec::new(), Vec::new());
        for _ in 0..=rng.below(5) {
            let row = rng.below(tags.len());
            let script = pick(rng, &LETTERS[..4]);
            let letters: String = (0..=rng.below(4)).map(|_| pick(rng, script)).collect();
            wanted.extend(letters.chars().map(|letter| (letter, tags[row].to_owned())));
            parts.push(TextPart::Cp(u32::try_from(row).unwrap()));
            parts.push(TextPart::Chars(Arc::from(letters)));
            if one_in(rng, 2) {
                let other = pick(rng, &LETTERS[..4]);
                let shown: String = (0..=rng.below(12)).map(|_| pick(rng, other)).collect();
                let ix = u32::try_from(fields.len()).unwrap();
                fields.push(one_cell(ix, "Value", Cell::with_formula("FILENAME()", None)));
                parts.push(TextPart::Fld { ix, text: Arc::from(shown) });
            }
        }
        put_rows(&mut o, "Field", fields);
        set_parts(&mut o, parts);
        let saved = write_with(&o.doc, None, &WriteOptions::default())?;
        let (back, _) = read(&without_extension(&saved.bytes), &Limits::default()).unwrap_or_else(|e| panic!("{e}"));
        let found = languages(&back);
        let differences = if found == wanted { Vec::new() } else { vec![format!("{wanted:?} is {found:?}")] };
        Ok((differences, told(&saved.bytes)))
    });
}
