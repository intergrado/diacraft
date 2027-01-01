//! What a report becomes as a Word document: read back through the shared reader, and as the XML of its parts.

use std::cell::Cell as Count;
use std::collections::HashSet;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

use craft_wordmodel::numbering::Counters;
use craft_wordmodel::section::NumFormat;
use craft_wordmodel::{Block, Document, InlineObject, Paragraph};
use diacraft_docx::{Error, Options, Paper, write};
use diacraft_opc::xml::{El, parse};
use diacraft_opc::{Limits, Package, TargetMode};
use diacraft_report::{Outline, Report, TextKind};
use diacraft_testkit_base::tool;

use crate::sample::{Pictures, heading, options, sample, words, written};

const PARAGRAPH: Order = &[
    &["pStyle"],
    &["keepNext"],
    &["keepLines"],
    &["pageBreakBefore"],
    &["framePr"],
    &["widowControl"],
    &["numPr"],
    &["suppressLineNumbers"],
    &["pBdr"],
    &["shd"],
    &["tabs"],
    &["suppressAutoHyphens"],
    &["kinsoku"],
    &["wordWrap"],
    &["overflowPunct"],
    &["topLinePunct"],
    &["autoSpaceDE"],
    &["autoSpaceDN"],
    &["bidi"],
    &["adjustRightInd"],
    &["snapToGrid"],
    &["spacing"],
    &["ind"],
    &["contextualSpacing"],
    &["mirrorIndents"],
    &["suppressOverlap"],
    &["jc"],
    &["textDirection"],
    &["textAlignment"],
    &["textboxTightWrap"],
    &["outlineLvl"],
    &["divId"],
    &["cnfStyle"],
    &["rPr"],
    &["sectPr"],
    &["pPrChange"],
];

const RUN: Order = &[
    &["rStyle"],
    &["rFonts"],
    &["b"],
    &["bCs"],
    &["i"],
    &["iCs"],
    &["caps"],
    &["smallCaps"],
    &["strike"],
    &["dstrike"],
    &["outline"],
    &["shadow"],
    &["emboss"],
    &["imprint"],
    &["noProof"],
    &["snapToGrid"],
    &["vanish"],
    &["webHidden"],
    &["color"],
    &["spacing"],
    &["w"],
    &["kern"],
    &["position"],
    &["sz"],
    &["szCs"],
    &["highlight"],
    &["u"],
    &["effect"],
    &["bdr"],
    &["shd"],
    &["fitText"],
    &["vertAlign"],
    &["rtl"],
    &["cs"],
    &["em"],
    &["lang"],
    &["eastAsianLayout"],
    &["specVanish"],
    &["oMath"],
];

const SECTION: Order = &[
    &["headerReference", "footerReference"],
    &["footnotePr"],
    &["endnotePr"],
    &["type"],
    &["pgSz"],
    &["pgMar"],
    &["paperSrc"],
    &["pgBorders"],
    &["lnNumType"],
    &["pgNumType"],
    &["cols"],
    &["formProt"],
    &["vAlign"],
    &["noEndnote"],
    &["titlePg"],
    &["textDirection"],
    &["bidi"],
    &["rtlGutter"],
    &["docGrid"],
    &["printerSettings"],
    &["sectPrChange"],
];

const LEVEL: Order = &[
    &["start"],
    &["numFmt"],
    &["lvlRestart"],
    &["pStyle"],
    &["isLgl"],
    &["suff"],
    &["lvlText"],
    &["lvlPicBulletId"],
    &["legacy"],
    &["lvlJc"],
    &["pPr"],
    &["rPr"],
];

const STYLE: Order = &[
    &["name"],
    &["aliases"],
    &["basedOn"],
    &["next"],
    &["link"],
    &["autoRedefine"],
    &["hidden"],
    &["uiPriority"],
    &["semiHidden"],
    &["unhideWhenUsed"],
    &["qFormat"],
    &["locked"],
    &["personal"],
    &["personalCompose"],
    &["personalReply"],
    &["rsid"],
    &["pPr"],
    &["rPr"],
    &["tblPr"],
    &["trPr"],
    &["tcPr"],
    &["tblStylePr"],
];

/// The order of the children of an element, by the schema of WordprocessingML. Names that stand in one group may stand in any order.
type Order = &'static [&'static [&'static str]];

fn read(report: &Report) -> Document {
    craft_docx::read(&written(report)).unwrap()
}

fn package(bytes: &[u8]) -> Package {
    Package::read(bytes, &Limits::default()).unwrap()
}

fn part(package: &Package, name: &str) -> El {
    parse(package.part(name).unwrap_or_else(|| panic!("no part {name}"))).unwrap()
}

/// Every element of the tree of `root`, itself included.
fn all(root: &El) -> Vec<&El> {
    let mut found = vec![root];
    let mut at = 0;
    while let Some(el) = found.get(at).copied() {
        found.extend(el.elements());
        at += 1;
    }
    found
}

fn named<'a>(root: &'a El, local: &str) -> Vec<&'a El> {
    all(root).into_iter().filter(|el| el.local() == local).collect()
}

/// Every paragraph of `blocks` in order, those of the cells of tables among them.
fn paragraphs(blocks: &[Arc<Block>]) -> Vec<&Paragraph> {
    let mut found = Vec::new();
    for block in blocks {
        match block.as_ref() {
            Block::Para(paragraph) => found.push(paragraph),
            Block::Table(table) => found.extend(table.rows.iter().flat_map(|row| &row.cells).flat_map(|cell| paragraphs(&cell.blocks))),
        }
    }
    found
}

fn style(paragraph: &Paragraph) -> &str {
    paragraph.props.style.as_deref().unwrap_or_default()
}

fn paragraph<'a>(document: &'a Document, words: &str) -> &'a Paragraph {
    let found = paragraphs(&document.body).into_iter().find(|paragraph| paragraph.plain_text() == words);
    found.unwrap_or_else(|| panic!("no paragraph {words:?}"))
}

/// The number each listed heading of `document` shows, counted as Word counts, with its words.
fn heading_numbers(document: &Document) -> Vec<(String, String)> {
    let mut counters = Counters::default();
    let mut shown = Vec::new();
    for paragraph in paragraphs(&document.body) {
        let Some(numbering) = paragraph.props.numbering else { continue };
        let Some((label, _)) = counters.next_label(&document.numbering, numbering.num, numbering.level) else { continue };
        if style(paragraph).starts_with("Heading") {
            shown.push((label, paragraph.plain_text()));
        }
    }
    shown
}

fn outlined(report: &Report) -> Vec<(String, String)> {
    Outline::of(report).entries().iter().map(|entry| (entry.number.clone(), entry.text.clone())).collect()
}

#[test]
fn every_kind_of_block_reads_back_in_order() {
    let document = read(&sample());
    let texts: Vec<String> = paragraphs(&document.body).iter().map(|paragraph| paragraph.plain_text()).collect();
    let expected = [
        "Order process",
        "How an order is handled",
        "Author: A. Person",
        "Contents",
        "1 Order handling",
        "1.1 Steps",
        "1.2 The picture",
        "2 After the order",
        "Order handling",
        "An order is checked priced faxed pack() the list the steps",
        "Check twice, send once.",
        "Receive the order",
        "Stamp the time it came.",
        "By mail or by phone",
        "Price the order",
        "Steps",
        "Step",
        "Kind",
        "Price",
        "User task",
        "Ship",
        "Service task",
        "A note",
        "The steps run in order.",
        "The picture",
        "Figure of the process",
        "After the order",
        "The fifth thing",
        "The end.",
    ];
    let mut rest = texts.iter();
    for words in expected {
        assert!(rest.any(|text| text == words), "{words:?} is not there, or out of order, in {texts:?}");
    }
    assert!(texts.iter().any(|text| text == "let total = price * count;\nship(total);"), "{texts:?}");
    assert_eq!(style(paragraph(&document, "Check twice, send once.")), "Quote");
    assert_eq!(style(paragraph(&document, "let total = price * count;\nship(total);")), "Code");
}

#[test]
fn listed_headings_are_heading_styles_with_the_numbers_of_the_outline() {
    let report = sample();
    let document = read(&report);
    assert_eq!(heading_numbers(&document), outlined(&report));
    let styles: Vec<&str> = paragraphs(&document.body).into_iter().map(style).filter(|style| style.starts_with("Heading")).collect();
    assert_eq!(styles, ["Heading1", "Heading2", "Heading2", "Heading1"]);
}

#[test]
fn a_skipped_level_and_a_deep_one_are_numbered_as_the_outline_numbers_them() {
    let mut report = Report::default();
    for (at, level) in [1, 3, 2, 1, 4, 7, 9, 2].into_iter().enumerate() {
        heading(&mut report, level, &format!("Heading {at}"), u32::try_from(at).unwrap());
    }
    let document = read(&report);
    assert_eq!(heading_numbers(&document), outlined(&report));
}

#[test]
fn a_heading_without_a_number_is_a_bold_paragraph() {
    let document = read(&sample());
    let note = paragraph(&document, "A note");
    assert_eq!(style(note), "");
    assert!(note.props.numbering.is_none() && note.props.outline_level.is_none());
    assert!(note.runs.iter().any(|run| run.props.bold == Some(true)));
}

#[test]
fn lists_keep_their_levels_and_their_starts() {
    let document = read(&sample());
    let item = |words: &str| {
        let numbering = paragraph(&document, words).props.numbering.unwrap();
        let level = document.numbering.level(numbering.num, numbering.level).unwrap();
        (numbering.num, numbering.level, level.format == NumFormat::Bullet, level.start)
    };
    let (first, second, nested, fifth) = (item("Receive the order"), item("Price the order"), item("By mail or by phone"), item("The fifth thing"));
    assert_eq!((first.1, first.2, first.3), (0, false, 1));
    assert_eq!((nested.1, nested.2), (1, true));
    assert_eq!(second.0, first.0, "the second item goes on in the list of the first");
    assert_eq!(nested.0, first.0);
    assert_ne!(fifth.0, first.0);
    assert_eq!((fifth.1, fifth.2, fifth.3), (0, false, 5));
    let more = paragraph(&document, "Stamp the time it came.");
    assert!(more.props.numbering.is_none());
    assert_eq!(more.props.indent_left, Some(36.0));
}

#[test]
fn links_go_to_their_addresses_and_bookmarks() {
    let document = read(&sample());
    let sentence = paragraph(&document, "An order is checked priced faxed pack() the list the steps");
    let links: Vec<&str> = sentence.runs.iter().filter_map(|run| run.props.link.as_deref()).collect();
    assert_eq!(links, ["https://example.org/list", "#r_2"]);
}

#[test]
fn a_wide_picture_stands_on_a_landscape_page_of_its_own() {
    let document = read(&sample());
    let sections: Vec<_> = paragraphs(&document.body).into_iter().filter_map(|paragraph| paragraph.section.as_deref()).collect();
    assert_eq!(sections.len(), 2);
    let turned: Vec<bool> = sections.iter().chain([&&document.last_section]).map(|section| section.page_w > section.page_h).collect();
    assert_eq!(turned, [false, true, false]);
    assert!(sections.iter().chain([&&document.last_section]).all(|section| section.footers.default.is_some()));
}

#[test]
fn two_wide_pictures_in_a_row_have_no_empty_page_between_them() {
    let mut report = sample_of_wide_pictures(2);
    words(&mut report, TextKind::Paragraph, "After.");
    let document = read(&report);
    let sections: Vec<_> = paragraphs(&document.body).into_iter().filter_map(|paragraph| paragraph.section.as_deref()).collect();
    let turned: Vec<bool> = sections.iter().map(|section| section.page_w > section.page_h).collect();
    assert_eq!(turned, [false, true, true], "no upright section between the two turned ones");
}

/// A paragraph and then `count` wide pictures.
fn sample_of_wide_pictures(count: u32) -> Report {
    let mut report = Report::default();
    words(&mut report, TextKind::Paragraph, "Before.");
    for slot in 0..count {
        let picture = diacraft_report::Picture { slot, alt: "Wide".to_owned(), caption: Vec::new(), width: 10.0, height: 5.0, wide: true };
        report.push(diacraft_report::Block::Picture(picture)).unwrap();
    }
    report
}

#[test]
fn the_header_row_is_marked_and_the_row_heads_are_bold() {
    let document = read(&sample());
    let table = document.body.iter().find_map(|block| block.as_table()).unwrap();
    assert!(table.rows[0].props.header && table.rows[0].props.cant_split);
    assert!(!table.rows[1].props.header);
    let bold = |row: usize, column: usize| {
        let cell = paragraphs(&table.rows[row].cells[column].blocks);
        cell[0].runs.iter().any(|run| run.props.bold == Some(true))
    };
    assert!(bold(0, 1) && bold(1, 0) && !bold(1, 1));
    assert!(table.grid[1] > 2.9 * table.grid[0] && table.grid[1] < 3.1 * table.grid[0], "{:?}", table.grid);
}

#[test]
fn a_picture_keeps_its_description_and_fits_between_the_margins() {
    let document = read(&sample());
    let pictures: Vec<(&str, f32)> = paragraphs(&document.body)
        .into_iter()
        .flat_map(|paragraph| &paragraph.objects)
        .filter_map(|object| match object {
            InlineObject::Image { alt, w, .. } => Some((alt.as_str(), *w)),
            _ => None,
        })
        .collect();
    assert_eq!(pictures.iter().map(|(alt, _)| *alt).collect::<Vec<_>>(), ["The process", "A small part"]);
    assert!(pictures[0].1 <= 727.0 && pictures[0].1 > 700.0, "as wide as the turned page takes: {}", pictures[0].1);
    assert!((pictures[1].1 - 432.0).abs() < 1.0, "a small picture is made half as large again and no more: {}", pictures[1].1);
}

#[test]
fn the_contents_are_a_field_over_the_levels_1_to_4() {
    let package = package(&written(&sample()));
    let document = part(&package, "/word/document.xml");
    let instructions: Vec<String> = named(&document, "instrText").iter().map(|el| el.text()).collect();
    assert!(instructions.iter().any(|instruction| instruction.contains(r#"TOC \o "1-4" \h \z \u"#)), "{instructions:?}");
    let galleries: Vec<_> = named(&document, "docPartGallery").iter().filter_map(|el| el.attr_local("val")).collect();
    assert_eq!(galleries, ["Table of Contents"]);
    let settings = part(&package, "/word/settings.xml");
    assert!(named(&settings, "updateFields").is_empty(), "nothing puts a question before the person on opening");
}

#[test]
fn a_report_that_asks_for_no_contents_has_none_and_keeps_its_numbers() {
    let mut report = sample();
    report.without_contents = true;
    let package = package(&written(&report));
    let document = part(&package, "/word/document.xml");
    assert!(!named(&document, "instrText").iter().any(|el| el.text().contains("TOC")));
    assert_eq!(heading_numbers(&read(&report)), outlined(&report));
}

#[test]
fn the_foot_of_the_pages_holds_the_page_number_as_a_field() {
    let package = package(&written(&sample()));
    let footer = package.parts().find(|name| name.starts_with("/word/footer")).unwrap().to_owned();
    let instructions: Vec<String> = named(&part(&package, &footer), "instrText").iter().map(|el| el.text().trim().to_owned()).collect();
    assert_eq!(instructions, ["PAGE"]);
}

#[test]
fn every_relationship_has_its_part_and_every_part_of_xml_parses() {
    let package = package(&written(&sample()));
    let parts: Vec<String> = package.parts().map(str::to_owned).collect();
    for source in std::iter::once("/").chain(parts.iter().map(String::as_str).filter(|name| !name.ends_with(".rels"))) {
        for row in package.rels(source).unwrap().items {
            if row.mode == TargetMode::Internal {
                let target = row.target.unwrap_or_else(|| panic!("{source}: {} names no part", row.target_raw));
                assert!(package.part(&target).is_some(), "{source}: {target} is missing");
            }
        }
    }
    for name in &parts {
        assert!(package.content_type(name).is_some(), "{name} has no content type");
        if name.ends_with(".xml") || name.ends_with(".rels") {
            parse(package.part(name).unwrap()).unwrap_or_else(|why| panic!("{name}: {why}"));
        }
    }
}

#[test]
fn every_bookmark_a_link_names_is_in_the_document() {
    let package = package(&written(&sample()));
    let document = part(&package, "/word/document.xml");
    let bookmarks: Vec<&str> = named(&document, "bookmarkStart").iter().filter_map(|el| el.attr_local("name")).collect();
    let links: Vec<&str> = named(&document, "hyperlink").iter().filter_map(|el| el.attr_local("anchor")).collect();
    assert!(links.len() >= 5, "four entries of the contents and a link of the text: {links:?}");
    for link in links {
        assert!(bookmarks.contains(&link), "{link} of {bookmarks:?}");
    }
    assert_eq!(bookmarks.len(), bookmarks.iter().collect::<HashSet<_>>().len());
}

/// Asserts that the children of `el` stand in the order of the schema; names the order does not have are passed over.
fn check_order(part: &str, el: &El, order: Order) {
    let place = |local: &str| order.iter().position(|group| group.contains(&local));
    let places: Vec<usize> = el.elements().filter_map(|child| place(child.local())).collect();
    let names: Vec<&str> = el.elements().map(El::local).collect();
    assert!(places.windows(2).all(|pair| pair[0] <= pair[1]), "{part}: {} holds {names:?}", el.name);
}

#[test]
fn the_elements_of_the_parts_stand_in_the_order_of_the_schema() {
    let package = package(&written(&sample()));
    let kinds = [("pPr", PARAGRAPH), ("rPr", RUN), ("sectPr", SECTION), ("lvl", LEVEL), ("style", STYLE)];
    let changed = |name: &&str| {
        ["/word/document.xml", "/word/styles.xml", "/word/numbering.xml"].iter().any(|part| part == name) || name.starts_with("/word/footer")
    };
    for name in package.parts().filter(changed) {
        let root = part(&package, name);
        for (local, order) in kinds {
            for el in named(&root, local) {
                check_order(name, el, order);
            }
        }
    }
}

#[test]
fn no_part_names_another_program_or_its_fonts() {
    let mut without_language = sample();
    without_language.lang = None;
    for bytes in [written(&sample()), written(&without_language), written(&Report::default())] {
        let package = package(&bytes);
        let mut texts = vec![("[Content_Types].xml".to_owned(), package.content_types_bytes().to_vec())];
        for name in package.parts() {
            texts.push((name.to_owned(), package.part(name).unwrap().to_vec()));
        }
        for (name, content) in texts {
            let found = format!("{name}\n{}", String::from_utf8_lossy(&content)).to_lowercase();
            for word in ["wordcraft", "artcraft", "aptos", "calibri"] {
                assert!(!found.contains(word), "{name} says {word}");
            }
        }
    }
}

#[test]
fn the_properties_name_diacraft_and_the_title_and_no_person() {
    let package = package(&written(&sample()));
    let application = part(&package, "/docProps/app.xml");
    assert_eq!(named(&application, "Application").iter().map(|el| el.text()).collect::<Vec<_>>(), ["DiaCraft"]);
    assert!(named(&application, "Company").is_empty() && named(&application, "Manager").is_empty());
    let core = part(&package, "/docProps/core.xml");
    assert_eq!(named(&core, "title").iter().map(|el| el.text()).collect::<Vec<_>>(), ["Order process"]);
    for name in ["creator", "lastModifiedBy", "created", "modified"] {
        assert!(named(&core, name).is_empty(), "{name}");
    }
}

#[test]
fn the_same_report_gives_the_same_bytes() {
    assert_eq!(written(&sample()), written(&sample()));
}

#[test]
fn pictures_are_asked_one_at_a_time_in_the_order_of_the_report() {
    let mut pictures = Pictures::default();
    write(&sample(), &mut pictures, &options(&|| true)).unwrap();
    assert_eq!(pictures.asked, [0, 1]);
}

#[test]
fn a_file_over_the_limit_is_refused() {
    let limited = Options { paper: Paper::A4, max_bytes: 400, go_on: &|| true };
    assert_eq!(write(&sample(), &mut Pictures::default(), &limited), Err(Error::TooLarge));
    let tiny = Options { paper: Paper::A4, max_bytes: 10, go_on: &|| true };
    let mut pictures = Pictures::default();
    assert_eq!(write(&sample(), &mut pictures, &tiny), Err(Error::TooLarge));
    assert_eq!(pictures.asked, [0], "the pictures alone pass the limit at the first");
    assert_eq!(Error::TooLarge.to_string(), "the file would be larger than allowed");
}

#[test]
fn a_stop_is_heeded_at_the_start_and_before_each_picture() {
    for go in [0_usize, 1, 2] {
        let asked = Count::new(0);
        let go_on = || {
            asked.set(asked.get() + 1);
            asked.get() <= go
        };
        let mut pictures = Pictures::default();
        assert_eq!(write(&sample(), &mut pictures, &options(&go_on)), Err(Error::Stopped), "stops after {go} answers of yes");
        assert_eq!(pictures.asked.len(), go.saturating_sub(1));
    }
    assert_eq!(Error::Stopped.to_string(), "the writing was stopped");
}

#[test]
fn a_picture_that_fails_ends_the_writing_in_its_words() {
    let mut pictures = Pictures { refusal: Some("the page cannot be drawn".to_owned()), ..Pictures::default() };
    let failed = write(&sample(), &mut pictures, &options(&|| true)).unwrap_err();
    assert_eq!(failed.to_string(), "the page cannot be drawn");
    assert_eq!(pictures.asked, [0]);
}

#[test]
fn an_empty_report_is_a_document_that_reads_back() {
    let document = read(&Report::default());
    assert!(paragraphs(&document.body).iter().all(|paragraph| paragraph.plain_text().is_empty()));
}

#[test]
fn letter_paper_gives_letter_pages() {
    let letter = Options { paper: Paper::Letter, max_bytes: usize::MAX, go_on: &|| true };
    let bytes = write(&sample(), &mut Pictures::default(), &letter).unwrap();
    let document = craft_docx::read(&bytes).unwrap();
    assert!((document.last_section.page_w - 612.0).abs() < 1.0 && (document.last_section.page_h - 792.0).abs() < 1.0);
}

/// The file a person opens in Word, and LibreOffice's PDF of it. The PDF is made and read only where both programs are.
#[test]
#[ignore = "writes a document for a person to open and for LibreOffice to convert, run by hand with DOCX_LOOK_DIR set to an empty folder"]
fn a_document_to_look_at_and_its_headings_in_the_pdf_of_libreoffice() {
    let folder = PathBuf::from(std::env::var_os("DOCX_LOOK_DIR").expect("DOCX_LOOK_DIR names an empty folder"));
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("report.docx");
    std::fs::write(&file, written(&sample())).unwrap();
    if !(tool::is_here("soffice") && tool::is_here("pdftotext")) {
        return;
    }
    // LibreOffice, a black box, with a profile of its own in the folder.
    let converted = Command::new("soffice")
        .arg(format!("-env:UserInstallation=file://{}/profile", folder.display()))
        .args(["--headless", "--norestore", "--convert-to", "pdf", "--outdir"])
        .arg(&folder)
        .arg(&file)
        .output()
        .expect("soffice runs");
    let pdf = folder.join("report.pdf");
    assert!(converted.status.success() && pdf.exists(), "{}", String::from_utf8_lossy(&converted.stderr));
    let text = Command::new("pdftotext").arg(&pdf).arg("-").output().expect("pdftotext runs");
    let text = String::from_utf8_lossy(&text.stdout);
    // The contents first, then the headings themselves.
    let mut rest = text.as_ref();
    for title in ["Order handling", "Steps", "The picture", "After the order"].into_iter().cycle().take(8) {
        let at = rest.find(title).unwrap_or_else(|| panic!("{title:?} is not there, or out of order, in {text}"));
        rest = &rest[at + title.len()..];
    }
}
