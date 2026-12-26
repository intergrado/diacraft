//! The laws of the fuzz targets (`crates/bpmn/fuzz/src/lib.rs`), run on crafted bytes and on bytes made from a seed.

#[path = "../../../../crates/bpmn/fuzz/src/lib.rs"]
pub mod law;

use diacraft_testkit_base::rng::xorshift_bytes;

/// Elements that the files made from seeds hold between them, so that the law is held to every kind of thing.
const WRITTEN: [&str; 22] = [
    "transaction",
    "adHocSubProcess",
    "callActivity",
    "globalUserTask",
    "boundaryEvent",
    "timerEventDefinition",
    "eventBasedGateway",
    "dataStoreReference",
    "dataObject",
    "dataInput",
    "dataOutputAssociation",
    "textAnnotation",
    "group",
    "categoryValue",
    "message",
    "messageFlow",
    "association",
    "conditionExpression",
    "performer",
    "resource",
    "participantMultiplicity",
    "lane",
];

/// The pieces that open and close all their elements, by their numbers.
fn whole_pieces() -> Vec<u8> {
    let pieces = u8::try_from(law::PIECES.len()).unwrap();
    (0..pieces).filter(|at| is_balanced(law::PIECES[usize::from(*at)])).collect()
}

/// The bytes of `seed`, each but the first the number of one of `pieces`.
fn of_pieces(seed: u64, pieces: &[u8]) -> Vec<u8> {
    let mut data = xorshift_bytes(seed, 4 + usize::try_from(seed % 40).unwrap());
    data.iter_mut().skip(1).for_each(|byte| *byte = pieces[usize::from(*byte) % pieces.len()]);
    data
}

/// Models whose every element is whole: the pieces that only open or only close one are left out.
#[test]
fn the_law_holds_for_models_made_from_seeds() {
    let whole = whole_pieces();
    assert!(whole.len() > 40 && whole.len() < law::PIECES.len());
    let mut read = 0;
    for seed in 0..3_000_u64 {
        let data = of_pieces(seed, &whole);
        law::exercise(&data);
        read += law::files(&data).iter().filter(|file| diacraft_bpmn::read(file, 1 << 28).is_ok()).count();
    }
    assert!(read > 2_000, "{read} of the models are read");
}

/// Each of these files declares all its prefixes, so each setting has the declarations that it needs. What the settings say is `s3cret` in several places, and no note has it.
#[test]
fn the_settings_of_models_made_from_seeds_stand_alone_and_no_note_says_what_they_say() {
    let whole = whole_pieces();
    let mut kept = 0;
    for seed in 0..1_000 {
        let file = law::files(&of_pieces(seed, &whole)).pop().unwrap();
        let Ok(mut drawing) = diacraft_bpmn::read(&file, 1 << 28) else { continue };
        assert!(!drawing.notes.iter().any(|(_, noted)| noted.cases.iter().any(|case| case.contains("s3cret"))), "{seed}: {:?}", drawing.notes);
        let settings = law::settings::take(&mut drawing);
        assert!(settings.iter().all(law::settings::stand_alone), "{seed}: {settings:?}");
        kept += settings.iter().flat_map(|held| &held.parts).filter(|part| !part.attributes.is_empty() || !part.content.is_empty()).count();
    }
    assert!(kept > 100, "{kept} parts are kept");
}

/// The technical details of the standard stand alone in the same way, and so do the root elements that they lead to. The law of the reader says of each that it is one its element may have.
#[test]
fn the_details_of_models_made_from_seeds_stand_alone_and_no_note_says_what_they_say() {
    let whole = whole_pieces();
    let (mut kept, mut led, mut roots) = (0, 0, 0);
    for seed in 0..1_000 {
        let file = law::files(&of_pieces(seed, &whole)).pop().unwrap();
        law::exercise(&file);
        let Ok(mut drawing) = diacraft_bpmn::read(&file, 1 << 28) else { continue };
        assert!(!drawing.notes.iter().any(|(_, noted)| noted.cases.iter().any(|case| case.contains("s3cret"))), "{seed}: {:?}", drawing.notes);
        roots += drawing.roots.len();
        let of_roots: Vec<_> = drawing.roots.iter().map(|root| root.settings.clone()).collect();
        let settings = law::settings::take(&mut drawing);
        assert!(settings.iter().chain(&of_roots).all(law::settings::stand_alone), "{seed}: {settings:?} {of_roots:?}");
        kept += settings.iter().flat_map(|held| &held.parts).filter(|part| part.details.is_some()).count();
        led += settings.iter().chain(&of_roots).map(|held| held.names.len()).sum::<usize>();
    }
    assert!(kept > 1_000 && led > 500 && roots > 400, "{kept} parts have details, which name {led} of {roots} root elements");
}

/// Whether every element `piece` opens it closes.
fn is_balanced(piece: &str) -> bool {
    let (opened, closed, alone) =
        (piece.matches('<').count() - piece.matches("</").count(), piece.matches("</").count(), piece.matches("/>").count());
    opened == closed + alone
}

#[test]
fn the_law_holds_for_bytes_made_from_seeds() {
    for seed in 0..1_000_u64 {
        let mut data = xorshift_bytes(seed, 4 + usize::try_from(seed % 120).unwrap());
        if seed % 3 != 0 {
            data.iter_mut().for_each(|byte| *byte %= 70);
        }
        law::exercise(&data);
    }
}

#[test]
fn the_law_holds_for_a_file_cut_anywhere() {
    let file = law::files(&[&[1], whole_pieces().as_slice()].concat()).pop().unwrap();
    assert!(diacraft_bpmn::read(&file, 1 << 28).is_ok(), "{:?}", diacraft_bpmn::read(&file, 1 << 28).map(drop));
    for at in (0..file.len()).step_by(7) {
        law::exercise(&file[..at]);
    }
}

/// The bytes of `seed`, of which the first says how many things of the file are broken.
fn to_write(seed: u64, broken: u8) -> Vec<u8> {
    let mut data = xorshift_bytes(seed, 100 + usize::try_from(seed % 900).unwrap());
    data[0] = broken;
    data
}

/// The bytes of `seed` for a file of which `broken` things are broken, with one to seven entries and with `roots` root elements that these may name.
fn with_entries(seed: u64, broken: u8, roots: u8) -> Vec<u8> {
    let entries = 1 + u8::try_from(seed % 7).unwrap();
    let mut random = xorshift_bytes(seed, 2_500).into_iter();
    let mut data = vec![broken + 4 * entries + 32 * roots];
    data.extend(random.by_ref().take(3 * usize::from(broken)));
    for _ in 0..entries + roots {
        let length = 40 + random.next().unwrap() % 90;
        data.push(length);
        data.extend(random.by_ref().take(usize::from(length)));
    }
    data.extend(random.take(100 + usize::try_from(seed % 900).unwrap()));
    data
}

/// The file that `data` stands for as it is written, when it is.
fn written(data: &[u8]) -> Option<diacraft_bpmn::write::Written> {
    let (file, _) = law::write::file(data).unwrap();
    diacraft_bpmn::write(&file, &diacraft_bpmn::write::Ids::of(&file), None).ok()
}

/// The text of the file that `data` stands for, when it is written.
fn text_of(data: &[u8]) -> Option<String> {
    written(data).map(|written| String::from_utf8(written.bytes).unwrap())
}

#[test]
fn the_law_of_the_writer_holds_for_files_made_from_seeds() {
    let mut missing = WRITTEN.to_vec();
    for seed in 0..1_000 {
        let data = to_write(seed, 0);
        law::write::exercise(&data);
        let text = text_of(&data).unwrap_or_else(|| panic!("{seed}: a small file in which nothing is broken is written"));
        missing.retain(|element| !text.contains(&format!("<bpmn:{element}")));
    }
    assert!(missing.is_empty(), "no file holds {missing:?}");
}

#[test]
fn the_law_of_the_writer_holds_for_files_that_are_broken_on_purpose() {
    let mut written = 0;
    for seed in 0..1_000 {
        let data = to_write(seed, 1 + u8::try_from(seed % 3).unwrap());
        law::write::exercise(&data);
        written += usize::from(text_of(&data).is_some());
    }
    assert!((100..900).contains(&written), "{written} of the files are written");
}

/// The things of a file may have settings of any bytes. Some are written and some may not be, and neither changes anything that the file says of the process.
#[test]
fn the_law_of_the_writer_holds_for_entries_of_any_bytes() {
    let (mut kept, mut left_out) = (0, 0);
    for seed in 0..1_000 {
        let data = with_entries(seed, u8::try_from(seed % 4).unwrap(), 0);
        law::write::exercise(&data);
        if let Some(written) = written(&data) {
            kept += usize::from(!written.settings.namespaces.is_empty());
            left_out += usize::from(!written.settings.left_out.is_empty());
        }
    }
    assert!(kept > 100 && left_out > 100, "{kept} of the files have settings, and {left_out} lack some");
}

/// The things of a file may have technical details of any bytes, which may name each of its root elements, and those one another. None adds anything to the drawing, whatever it says.
#[test]
fn the_law_of_the_writer_holds_for_details_of_any_bytes() {
    let (mut kept, mut left_out, mut led) = (0, 0, 0);
    for seed in 1_000..3_000 {
        let data = with_entries(seed, u8::try_from(seed / 7 % 4).unwrap(), 1 + u8::try_from(seed % 3).unwrap());
        law::write::exercise(&data);
        if let Some(written) = written(&data) {
            kept += usize::from(written.details.written > 0);
            left_out += usize::from(!written.details.left_out.is_empty());
            led += usize::from(String::from_utf8(written.bytes).unwrap().contains("\"Root"));
        }
    }
    assert!(kept > 400 && left_out > 400 && led > 200, "{kept} of the files have details, {left_out} lack some, and {led} have a root element");
}

/// A step that the bytes end in adds nothing, so that what is made so far is whole.
#[test]
fn the_law_of_the_writer_holds_for_bytes_cut_anywhere() {
    for seed in [1, 200, 300] {
        let data = to_write(seed, 0);
        for at in 0..data.len() {
            law::write::exercise(&data[..at]);
        }
    }
}

/// The fuzzer's input in which a setting on a process whose notes are white space alone changed what is told of the model.
#[test]
fn the_law_of_the_writer_holds_for_the_input_in_which_a_setting_changed_a_note() {
    law::write::exercise(&[
        4, 14, 95, 144, 0, 97, 154, 153, 80, 153, 102, 209, 141, 141, 102, 209, 141, 141, 141, 141, 141, 0, 102, 102, 102, 102, 102, 102, 72, 0, 72,
        0, 151, 255, 83, 83, 83, 83, 83, 255, 255, 255, 255, 255, 255, 255, 72, 41,
    ]);
}
