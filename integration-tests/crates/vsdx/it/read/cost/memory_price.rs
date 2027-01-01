//! The read's memory, held to its price and to the 3 GB of an address-space limit. **A scenario is a file made in code, read in a process of its
//! own**: the parent makes the bytes and starts the test binary again as a child (`child`), writing the length of the file and then the file to its
//! input, under `ulimit -v 3000000` where the case says so; the child prints the peak the read added to its process (`VmHWM` after a reset, less what
//! was resident before), the address space it reached (`VmPeak`), and the bytes the read charged to its pool at the most (`Stats::memory_peak`).
//!
//! **A read is charged for at least what it adds** (`the_price_*`: for each kind of file measured, the bytes charged and the package are never under
//! the growth of the process), and **a read that would pass the pool is refused in words** (`under_the_limit_*`: every hostile case ends as a read or
//! a refusal with its class, never as an abort). The cost of each charge, counted, is in `memory_charges.rs`, and what the model keeps is held to its
//! charge by the allocator's count in `memory_counted.rs`; these tests hold the peak of a whole read, which no count of what is kept sees. The
//! figures printed make the table of `limits.rs`: `probe` runs scenarios by hand, free and under the limit, and prints a line each.
//! The memory limit of a child process is a thing of Unix.

mod scenarios;

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::Instant;

use diacraft_testkit::package::{
    CT_MASTER, CT_MASTERS, MasterSpec, NS_2012, NS_R, PageSpec, Pkg, VIS, VsdxBuilder, cell, cell_f, cell_u, nested_shapes, shape, shape_with,
};
use diacraft_testkit_base::cost;
use diacraft_vsdx::{Limits, read_partial};

/// The environment variables of a child run by hand: a file to read in place of the input, and the limits to apply (`field=value,...`).
const INPUT: &str = "DIACRAFT_VSDX_MEMORY_INPUT";
const LIMITS: &str = "DIACRAFT_VSDX_MEMORY_LIMITS";

// --------------------------------------------------------------------------------------------------------------- every case under the limit

/// The address space a read may reach, in KiB, and the limit a child is run under.
const LIMIT_KIB: u64 = 3_000_000;

/// The refusal a read that would pass the pool is.
const REFUSED_FOR_MEMORY: &str = "refused:too_much_memory";

/// The limits of a child that reads every page from its tree, however large it is: what the price of a tree is measured on.
const FROM_TREES: &str = "stream_from=18446744073709551615";

/// What the child prints, parsed.
#[derive(Debug, Default)]
pub(crate) struct Outcome {
    pub ended_well: bool,
    pub stdout: String,
}

impl Outcome {
    /// The number printed after `key` (`ADDED 123`).
    pub fn number(&self, key: &str) -> u64 {
        self.stdout
            .lines()
            .find_map(|l| l.find(key).map(|at| &l[at + key.len()..]))
            .and_then(|v| v.split_whitespace().next()?.parse().ok())
            .unwrap_or_else(|| panic!("no {key} in {}", self.stdout))
    }

    /// The word printed after `key`.
    pub fn word(&self, key: &str) -> String {
        self.stdout
            .lines()
            .find_map(|l| l.find(key).map(|at| &l[at + key.len()..]))
            .and_then(|v| v.split_whitespace().next().map(str::to_owned))
            .unwrap_or_else(|| panic!("no {key} in {}", self.stdout))
    }
}

/// Runs the child on `bytes`, under `ulimit -v limit_kib` (`None`: no limit), with `limits` (`default`, or a comma-separated `field=value` list the child
/// applies to the default limits). The file goes in by the child's input, its length first, so that the child holds exactly the file and nothing is written to disk.
pub(crate) fn run_child(name: &str, bytes: &[u8], limit_kib: Option<u64>, limits: &str) -> Outcome {
    let exe = std::env::current_exe().expect("the path of this test binary");
    let ulimit = limit_kib.map_or(String::new(), |kib| format!("ulimit -v {kib} && "));
    let script = format!("{ulimit}exec \"$0\" --exact read::cost::memory_price::child --ignored --nocapture --test-threads=1");
    let mut child = Command::new("sh")
        .arg("-c")
        .arg(script)
        .arg(exe)
        .env(LIMITS, limits)
        .env_remove(INPUT)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start the test binary");
    let mut input = child.stdin.take().expect("the child's input");
    // A child that aborts while it reads closes its input: the write fails, and the child's own end is what is reported.
    let _ = input.write_all(&(bytes.len() as u64).to_le_bytes());
    let _ = input.write_all(bytes);
    drop(input);
    let out = child.wait_with_output().expect("the child's end");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    if !out.status.success() {
        eprintln!("[child {name}] did not end well: {:?}\n{stdout}\n{}", out.status, String::from_utf8_lossy(&out.stderr));
    }
    Outcome { ended_well: out.status.success(), stdout }
}

/// The file a child reads: the one named in the environment (a run by hand), else what the parent writes to its input.
pub(crate) fn child_input() -> Vec<u8> {
    if let Ok(path) = std::env::var(INPUT) {
        return std::fs::read(path).expect("the input read");
    }
    let mut stdin = std::io::stdin().lock();
    let mut len = [0u8; 8];
    stdin.read_exact(&mut len).expect("the length of the file");
    let len = usize::try_from(u64::from_le_bytes(len)).expect("a length that fits");
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(len).expect("room for the file");
    bytes.resize(len, 0);
    stdin.read_exact(&mut bytes).expect("the file");
    bytes
}

/// The child: reads its input and prints what the read cost. `ignored`, so that a plain run of the suite does not run it.
#[test]
#[ignore = "run as a child of the tests that measure a read"]
fn child() {
    if std::env::var(LIMITS).is_err() {
        return;
    }
    let bytes = child_input();
    let mut limits = Limits::default();
    let mut stream_from = None;
    for pair in std::env::var(LIMITS).unwrap_or_default().split(',').filter(|p| !p.is_empty() && *p != "default") {
        let (field, value) = pair.split_once('=').expect("a field and a value");
        let value: u64 = value.parse().expect("a number");
        match field {
            "max_memory" => limits.max_memory = value,
            "max_items" => limits.max_items = value as usize,
            "max_cells" => limits.max_cells = value as usize,
            "max_shapes" => limits.max_shapes = value as usize,
            "max_media_bytes" => limits.max_media_bytes = value,
            "stream_from" => stream_from = Some(value as usize),
            other => panic!("no limit {other}"),
        }
    }
    let _ = std::fs::write("/proc/self/clear_refs", "5");
    let before = cost::measured_kib("VmRSS:");
    let begun = Instant::now();
    let (result, report) = match stream_from {
        Some(bytes_of_part) => diacraft_vsdx::work::streaming_from(bytes_of_part, || read_partial(&bytes, &limits)),
        None => read_partial(&bytes, &limits),
    };
    let seconds = begun.elapsed().as_secs_f64();
    let after_hwm = cost::measured_kib("VmHWM:");
    let peak = cost::measured_kib("VmPeak:");
    let added = after_hwm.zip(before).map(|(after, before)| after.saturating_sub(before));
    let measured = |kib: Option<u64>| kib.map_or_else(|| "unavailable".to_owned(), |n| n.to_string());
    let outcome = match &result {
        Ok(_) => "read".to_owned(),
        Err(e) => format!("refused:{}", e.class()),
    };
    let s = &report.stats;
    println!();
    println!("OUTCOME {outcome}");
    println!("SECONDS {seconds:.1}");
    println!("ADDED {}", measured(added));
    println!("VMPEAK {}", measured(peak));
    println!("FILE {}", bytes.len());
    println!("PACKAGE {}", s.uncompressed_bytes);
    println!("CHARGED_PEAK {}", s.memory_peak);
    println!("CHARGED_END {}", s.memory_bytes);
    println!("ITEMS {}", s.items);
    println!("CELLS {}", s.cells);
    println!("SHAPES {}", s.shapes);
    println!("MAX_XML_ITEMS {}", s.max_xml_items);
    println!("MAX_TREE_BYTES {}", s.max_tree_bytes);
    println!("MEDIA_LEFT_OUT {}", report.warning_count("media_over_budget"));
    println!("HELD_PARTS {}", report.held_parts);
    println!("HELD_BYTES {}", report.held_bytes);
    println!("FORMULA_NODES {}", s.formula_nodes);
    if let Err(e) = &result {
        println!("MESSAGE {e}");
    }
    drop(result);
}

// ----------------------------------------------------------------------------------------------------------------------------- the files

fn pages_of(shapes: &str, pages: u32) -> Vec<u8> {
    let mut b = VsdxBuilder::new();
    for k in 1..=pages {
        b = b.page(PageSpec::new(k, "P").shapes(shapes));
    }
    b.build()
}

/// The shape a diagram is made of, as much as a drawing of boxes holds: fourteen cells (six of them formulas), a path of five rows of two cells, a text. **Its sheet and its path are
/// its own** (a place and a value in the path that depend on `id`): a reader that shares what is equal shares nothing of these, which is the worst a file can make.
pub(crate) fn typical_shape(id: u32) -> String {
    let direct = [
        cell_u("PinX", &format!("{id}.5"), "IN"),
        cell_u("PinY", "2.25", "IN"),
        cell_u("Width", "1", "IN"),
        cell_u("Height", "0.75", "IN"),
        cell_f("LocPinX", "0.5", "Width*0.5"),
        cell_f("LocPinY", "0.375", "Height*0.5"),
        cell("Angle", "0"),
        cell("FlipX", "0"),
        cell("FlipY", "0"),
        cell_u("LineWeight", "0.01", "IN"),
        cell("LineColor", "0"),
        cell("FillForegnd", "#ffffff"),
        cell_f("TxtPinX", "0.5", "Width*0.5"),
        cell_f("TxtPinY", "0.375", "Height*0.5"),
    ]
    .concat();
    let rows: String = (1..=5)
        .map(|r| {
            format!(
                "<Row T=\"LineTo\" IX=\"{r}\"><Cell N=\"X\" V=\"{r}\" U=\"IN\" F=\"Width*{r}\"/><Cell N=\"Y\" V=\"{id}\" U=\"IN\" F=\"Height*1\"/></Row>"
            )
        })
        .collect();
    let geometry = format!("<Section N=\"Geometry\" IX=\"0\"><Cell N=\"NoFill\" V=\"0\"/><Cell N=\"NoLine\" V=\"0\"/>{rows}</Section>");
    shape_with(
        id,
        " Type=\"Shape\" Name=\"Box\" NameU=\"Box\" LineStyle=\"0\" FillStyle=\"0\" TextStyle=\"0\"",
        &format!("{direct}{geometry}<Text><cp IX=\"0\"/>Hello world</Text>"),
    )
}

/// `pages` pages that hold `per_page` typical shapes each.
pub(crate) fn typical_pages(per_page: usize, pages: u32) -> Vec<u8> {
    let mut b = VsdxBuilder::new();
    for k in 1..=pages {
        // An `ID` of its own for each shape of each page, so that no page is another's.
        let shapes: String = (0..per_page as u32).map(|i| typical_shape((k - 1) * per_page as u32 + i)).collect();
        b = b.page(PageSpec::new(k, "P").shapes(&shapes));
    }
    b.build()
}

/// A masters index of `n` rows that all name one master part of one shape, with the relationships part that says so.
fn masters_pkg(n: u32) -> Pkg {
    let mut rows = String::new();
    let mut rels = String::new();
    for i in 0..n {
        rows.push_str(&format!("<Master ID=\"{i}\" NameU=\"M{i}\" UniqueID=\"{{GUID-{i}}}\"><Rel r:id=\"rId{}\"/></Master>", 100_000 - i));
        rels.push_str(&format!("<Relationship Id=\"rId{}\" Type=\"{VIS}master\" Target=\"master1.xml\"/>", 100_000 - i));
    }
    let masters = format!("<Masters xmlns=\"{NS_2012}\" xmlns:r=\"{NS_R}\">{rows}</Masters>");
    let rels_xml = format!(
        "<?xml version=\"1.0\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{rels}</Relationships>"
    );
    let master = format!("<MasterContents xmlns=\"{NS_2012}\"><Shapes>{}</Shapes></MasterContents>", shape(4, ""));
    Pkg::new()
        .part("/visio/masters/masters.xml", CT_MASTERS, masters)
        .rel("/visio/document.xml", "rId60", &format!("{VIS}masters"), "masters/masters.xml")
        .part("/visio/masters/master1.xml", CT_MASTER, master)
        .part("/visio/masters/_rels/masters.xml.rels", "application/vnd.openxmlformats-package.relationships+xml", rels_xml)
}

/// A page part whose one shape holds `n` chains of 190 nested elements, one child each: the tree that costs the most for its items, because a list of children has
/// room for four and an element that has one child holds the room of four.
fn chains_part(n: usize) -> String {
    let chain = format!("{}{}", "<a>".repeat(190), "</a>".repeat(190));
    format!("<PageContents xmlns=\"{NS_2012}\"><Shapes><Shape ID=\"1\">{}</Shape></Shapes></PageContents>", chain.repeat(n))
}

/// `count` characters of the CJK block, three bytes each in UTF-8 and two in UTF-16, from a set of sixteen at random so that a deflater cannot take the file under
/// the ratio the container allows.
fn cjk_noise(count: usize) -> String {
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut text = String::with_capacity(count.saturating_mul(3));
    for _ in 0..count {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        text.extend(char::from_u32(0x4E00 + ((seed >> 40) as u32 & 0xF)));
    }
    text
}

/// `text` as UTF-16 with a byte order mark, little endian.
fn utf16_le(text: &str) -> Vec<u8> {
    let mut out = vec![0xFF, 0xFE];
    for unit in text.encode_utf16() {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out
}

/// A page part that is one text of `count` CJK characters and a line break written as CR LF, as a UTF-16 part of the package: the part that is `2 * count` bytes
/// in the package and 3 * `count` bytes of text for the parse.
fn utf16_text_page(pkg: Pkg, page: u32, count: usize) -> Pkg {
    let wanted = format!("pages/page{page}.xml");
    pkg.map_parts(|name, bytes| {
        if name.ends_with(&wanted) {
            let text = format!("<PageContents xmlns=\"{NS_2012}\">{}\r\nend</PageContents>", cjk_noise(count));
            *bytes = utf16_le(&text);
        }
    })
}

/// Two pages of a thousand shapes with `cells` empty cells each, then a page of 250 MB of UTF-16 text.
fn utf16_text_after_cells(cells: usize) -> Vec<u8> {
    let cells: String = (0..cells).map(|i| format!("<Cell N=\"C{i}\"/>")).collect();
    let shapes: String = (0..1_000).map(|i| shape(i, &cells)).collect();
    let mut b = VsdxBuilder::new();
    for k in 1..=2u32 {
        b = b.page(PageSpec::new(k, "P").shapes(&shapes));
    }
    utf16_text_page(b.page(PageSpec::new(3, "L").part("<PageContents/>")).pkg(), 3, 125_000_000).build()
}

/// The files the cases read, by name. `typical_p<shapes>_<pages>` is that many pages of that many shapes of a diagram each.
pub(crate) fn scenario(name: &str) -> Vec<u8> {
    if let Some(rest) = name.strip_prefix("typical_p") {
        let (per_page, pages) = rest.split_once('_').expect("shapes and pages");
        return typical_pages(per_page.parse().expect("a number of shapes"), pages.parse().expect("a number of pages"));
    }
    match name {
        "unknown_million" => scenarios::scenario_unknown_million(),
        "unknown_one_part_of_six_million" => scenarios::scenario_unknown_one_part_of_six_million(),
        "unknown_four_parts" => scenarios::scenario_unknown_four_parts(),
        "unknown_in_sixty_thousand_shapes" => scenarios::scenario_unknown_in_sixty_thousand_shapes(),
        "chains_in_thirty_thousand_shapes" => scenarios::scenario_chains_in_thirty_thousand_shapes(),
        "empty_cells_million" => scenarios::scenario_empty_cells_million(),
        "empty_cells_four_parts" => scenarios::scenario_empty_cells_four_parts(),
        "empty_rows_million" => scenarios::scenario_empty_rows_million(),
        "valued_cells" => scenarios::scenario_valued_cells(),
        "kept_attributes" => scenarios::scenario_kept_attributes(),
        "empty_shapes_million" => scenarios::scenario_empty_shapes_million(),
        "sections" => scenarios::scenario_sections(),
        "text" => scenarios::scenario_text(),
        "connects" => scenarios::scenario_connects(),
        "pages_sharing_one_part" => scenarios::scenario_pages_sharing_one_part(),
        "masters" => scenarios::scenario_masters(),
        "master_instances" => scenarios::scenario_master_instances(),
        "long_formulas" => scenarios::scenario_long_formulas(),
        "pictures" => scenarios::scenario_pictures(),
        "long_values_600" | "long_values_900" => scenarios::scenario_long_values(name),
        "formula_strings_3" | "formula_strings_8" => scenarios::scenario_formula_strings(name),
        "document_passthrough" => scenarios::scenario_document_passthrough(),
        "cell_extra" => scenarios::scenario_cell_extra(),
        "deep_groups" => scenarios::scenario_deep_groups(),
        "styles_65k" => scenarios::scenario_styles_65k(),
        "foreign_many" => scenarios::scenario_foreign_many(),
        "typ_bare" | "typ_direct" | "typ_direct_f" | "typ_rows" | "typ_rows_f" | "typ_text" => scenarios::scenario_typ(name),
        "fn_none" | "fn_refs" | "fn_calls" | "fn_nums" | "fn_names" => scenarios::scenario_fn(name),
        "typical_20k" => scenarios::scenario_typical_20k(),
        "typical_60k" => scenarios::scenario_typical_60k(),
        "typical_80k" => scenarios::scenario_typical_80k(),
        "typical_100k" => scenarios::scenario_typical_100k(),
        "typical_120k" => scenarios::scenario_typical_120k(),
        "typical_140k" => scenarios::scenario_typical_140k(),
        "gigabyte" | "gigabyte_dear_parts" => scenarios::scenario_gigabyte(name),
        "embeddings_three_stored" | "embeddings_five_of_200_stored" => scenarios::scenario_embeddings(name),
        "pictures_gigabyte" => scenarios::scenario_pictures_gigabyte(),
        "every_budget" => scenarios::scenario_every_budget(),
        "chains_after_unknown_elements" => scenarios::scenario_chains_after_unknown_elements(),
        "utf16_text_after_cells_2500k" => scenarios::scenario_utf16_text_after_cells_2500k(),
        "utf16_text_after_cells_3500k" => scenarios::scenario_utf16_text_after_cells_3500k(),
        "utf16_text_alone" => scenarios::scenario_utf16_text_alone(),
        "part_of_equal_sheets" => scenarios::scenario_part_of_equal_sheets(),
        "part_of_unknown_elements" => scenarios::scenario_part_of_unknown_elements(),
        "part_of_chains" => scenarios::scenario_part_of_chains(),
        "most_items_in_equal_sheets" => scenarios::scenario_most_items_in_equal_sheets(),
        "most_cells_in_equal_sheets" => scenarios::scenario_most_cells_in_equal_sheets(),
        "most_cells_in_sheets_of_their_own" => scenarios::scenario_most_cells_in_sheets_of_their_own(),
        "two_pages_of_250_mib" => scenarios::scenario_two_pages_of_250_mib(),
        other => panic!("no scenario {other}"),
    }
}

// ------------------------------------------------------------------------------------------------------------------------------ the probe

/// Makes the scenarios named in `DIACRAFT_VSDX_MEMORY_PROBE` and runs a child on each, free and under the limit, and prints one line each: the probe the table of
/// `limits.rs` is made from. Run by hand, in release.
#[test]
#[ignore = "a probe, run by hand in release"]
fn probe() {
    let Ok(names) = std::env::var("DIACRAFT_VSDX_MEMORY_PROBE") else { return };
    for name in names.split(',') {
        let bytes = scenario(name);
        for limit in [None, Some(3_000_000u64)] {
            let out = run_child(name, &bytes, limit, "default");
            let get = |key: &str| {
                if out.ended_well {
                    out.stdout.lines().find_map(|l| l.strip_prefix(key)).unwrap_or("?").trim().to_owned()
                } else {
                    "ABORT".to_owned()
                }
            };
            println!(
                "\nPROBE {name} limit={limit:?} outcome={} seconds={} added={} vmpeak={} file={} package={} charged_peak={} charged_end={} items={} cells={} shapes={} xml_items={} tree={} nodes={}",
                get("OUTCOME "),
                get("SECONDS "),
                get("ADDED "),
                get("VMPEAK "),
                get("FILE "),
                get("PACKAGE "),
                get("CHARGED_PEAK "),
                get("CHARGED_END "),
                get("ITEMS "),
                get("CELLS "),
                get("SHAPES "),
                get("MAX_XML_ITEMS "),
                get("MAX_TREE_BYTES "),
                get("FORMULA_NODES "),
            );
        }
    }
}

/// Writes the files of the scenarios named in `DIACRAFT_VSDX_MEMORY_SAVE` to the folder `DIACRAFT_VSDX_MEMORY_DIR`, so that a child can be run on each by hand at
/// any limit (`DIACRAFT_VSDX_MEMORY_INPUT=file DIACRAFT_VSDX_MEMORY_LIMITS=default ... --exact read::cost::memory_price::child`).
#[test]
#[ignore = "a probe, run by hand in release"]
fn save_inputs() {
    let (Ok(names), Ok(dir)) = (std::env::var("DIACRAFT_VSDX_MEMORY_SAVE"), std::env::var("DIACRAFT_VSDX_MEMORY_DIR")) else { return };
    for name in names.split(',') {
        std::fs::write(std::path::Path::new(&dir).join(format!("{name}.vsdx")), scenario(name)).expect("the input written");
    }
}

// ---------------------------------------------------------------------------------------------------------- the price is not under the growth

/// A kind of file read in a process of its own with no limit: **the bytes charged to the pool at the most, with the package they were read from, are not under
/// the growth of the process at its peak** (the package is inflated during the read, so it is in the growth), and not more than twice it either, so that a price
/// that has run away is found too. The figures of the report are these. Every page is read from its tree, the dearest way to read it: [`shape_by_shape_the_price_is_not_under`] is the other.
fn the_price_holds(name: &str, least_growth: u64) {
    let out = run_child(name, &scenario(name), None, FROM_TREES);
    assert!(out.ended_well, "{name}: the child did not end well");
    assert_eq!(out.word("OUTCOME "), "read", "{name}: {}", out.stdout);
    let growth = out.number("ADDED ") * 1024;
    let charged = out.number("CHARGED_PEAK ") + out.number("PACKAGE ");
    // A list that grows holds the old beside the new for a moment, which the pool keeps back (`GROWTH_BYTES`) and the price does not hold.
    let growth_room = diacraft_vsdx::cost::GROWTH_BYTES;
    eprintln!(
        "[memory] {name}: the process grew {growth}, {charged} charged and held in the package ({:.2} times), {} items, {} cells, {} shapes, the largest tree {}",
        charged as f64 / growth as f64,
        out.number("ITEMS "),
        out.number("CELLS "),
        out.number("SHAPES "),
        out.number("MAX_TREE_BYTES ")
    );
    assert!(growth >= least_growth, "{name}: the file is too small to measure ({growth} bytes)");
    assert!(charged + growth_room >= growth, "{name}: {charged} bytes charged and held, and the process grew {growth}");
    assert!(charged <= growth.saturating_mul(2), "{name}: {charged} bytes charged and held, and the process grew only {growth}");
}

/// A kind of file whose page is read shape by shape in a process of its own with no limit: the bytes charged at the most, with the package, are not under the growth of the process. (They may be more
/// than twice it: a model is charged at its worst, and no tree, which is charged at what it is, stands beside it.)
fn shape_by_shape_the_price_is_not_under(name: &str, least_growth: u64) {
    let out = run_child(name, &scenario(name), None, "stream_from=0");
    assert!(out.ended_well, "{name}: the child did not end well");
    assert_eq!(out.word("OUTCOME "), "read", "{name}: {}", out.stdout);
    let (growth, charged) = (out.number("ADDED ") * 1024, out.number("CHARGED_PEAK ") + out.number("PACKAGE "));
    eprintln!(
        "[memory] {name}, shape by shape: the process grew {growth}, {charged} charged and held in the package ({:.2} times), the largest tree {}",
        charged as f64 / growth as f64,
        out.number("MAX_TREE_BYTES ")
    );
    assert!(growth >= least_growth, "{name}: the file is too small to measure ({growth} bytes)");
    assert!(charged + diacraft_vsdx::cost::GROWTH_BYTES >= growth, "{name}: {charged} bytes charged and held, and the process grew {growth}");
    assert!(out.number("MAX_TREE_BYTES ") < 8_000_000, "{name}: one child at a time: {}", out.stdout);
}

#[test]
#[cfg_attr(any(target_os = "macos", target_os = "freebsd"), ignore = "the growth of the process needs the Linux VmRSS and VmHWM counters")]
fn the_price_of_a_page_read_shape_by_shape_is_not_under_what_it_adds() {
    for name in ["typical_20k", "empty_shapes_million", "text", "connects"] {
        shape_by_shape_the_price_is_not_under(name, 50_000_000);
    }
}

#[test]
#[cfg_attr(any(target_os = "macos", target_os = "freebsd"), ignore = "the growth of the process needs the Linux VmRSS and VmHWM counters")]
fn the_price_of_a_million_unknown_elements_is_not_under_what_they_add() {
    the_price_holds("unknown_million", 100_000_000);
}

#[test]
#[cfg_attr(any(target_os = "macos", target_os = "freebsd"), ignore = "the growth of the process needs the Linux VmRSS and VmHWM counters")]
fn the_price_of_a_million_empty_cells_is_not_under_what_they_add() {
    the_price_holds("empty_cells_million", 100_000_000);
}

#[test]
#[cfg_attr(any(target_os = "macos", target_os = "freebsd"), ignore = "the growth of the process needs the Linux VmRSS and VmHWM counters")]
fn the_price_of_a_million_empty_rows_is_not_under_what_they_add() {
    the_price_holds("empty_rows_million", 100_000_000);
}

#[test]
#[cfg_attr(any(target_os = "macos", target_os = "freebsd"), ignore = "the growth of the process needs the Linux VmRSS and VmHWM counters")]
fn the_price_of_a_million_empty_shapes_is_not_under_what_they_add() {
    the_price_holds("empty_shapes_million", 100_000_000);
}

#[test]
#[cfg_attr(any(target_os = "macos", target_os = "freebsd"), ignore = "the growth of the process needs the Linux VmRSS and VmHWM counters")]
fn the_price_of_cells_with_a_value_a_unit_and_a_formula_is_not_under_what_they_add() {
    the_price_holds("valued_cells", 100_000_000);
}

#[test]
#[cfg_attr(any(target_os = "macos", target_os = "freebsd"), ignore = "the growth of the process needs the Linux VmRSS and VmHWM counters")]
fn the_price_of_cells_that_keep_attributes_is_not_under_what_they_add() {
    the_price_holds("kept_attributes", 100_000_000);
}

#[test]
#[cfg_attr(any(target_os = "macos", target_os = "freebsd"), ignore = "the growth of the process needs the Linux VmRSS and VmHWM counters")]
fn the_price_of_sections_of_distinct_names_is_not_under_what_they_add() {
    the_price_holds("sections", 100_000_000);
}

#[test]
#[cfg_attr(any(target_os = "macos", target_os = "freebsd"), ignore = "the growth of the process needs the Linux VmRSS and VmHWM counters")]
fn the_price_of_text_in_many_parts_is_not_under_what_it_adds() {
    the_price_holds("text", 100_000_000);
}

#[test]
#[cfg_attr(any(target_os = "macos", target_os = "freebsd"), ignore = "the growth of the process needs the Linux VmRSS and VmHWM counters")]
fn the_price_of_cells_that_hold_text_and_markup_is_not_under_what_they_add() {
    the_price_holds("cell_extra", 100_000_000);
}

#[test]
#[cfg_attr(any(target_os = "macos", target_os = "freebsd"), ignore = "the growth of the process needs the Linux VmRSS and VmHWM counters")]
fn the_price_of_formulas_that_are_one_long_string_each_is_not_under_what_they_add() {
    the_price_holds("formula_strings_3", 100_000_000);
}

#[test]
#[cfg_attr(any(target_os = "macos", target_os = "freebsd"), ignore = "the growth of the process needs the Linux VmRSS and VmHWM counters")]
fn the_price_of_connects_is_not_under_what_they_add() {
    the_price_holds("connects", 100_000_000);
}

#[test]
#[cfg_attr(any(target_os = "macos", target_os = "freebsd"), ignore = "the growth of the process needs the Linux VmRSS and VmHWM counters")]
fn the_price_of_twenty_thousand_shapes_of_a_diagram_is_not_under_what_they_add() {
    the_price_holds("typical_20k", 100_000_000);
}

#[test]
#[cfg_attr(any(target_os = "macos", target_os = "freebsd"), ignore = "the growth of the process needs the Linux VmRSS and VmHWM counters")]
fn the_price_of_a_document_part_that_keeps_three_million_unknown_elements_is_not_under_what_it_adds() {
    the_price_holds("document_passthrough", 100_000_000);
}

#[test]
#[cfg_attr(any(target_os = "macos", target_os = "freebsd"), ignore = "the growth of the process needs the Linux VmRSS and VmHWM counters")]
fn the_price_of_two_hundred_thousand_pictures_shown_and_not_there_is_not_under_what_they_add() {
    the_price_holds("foreign_many", 100_000_000);
}

/// A kind of file read in a child under `ulimit -v 3000000`: **it ends**, as a read or as a refusal in words with one of `classes`, and never as an abort, and
/// where the system reports `VmPeak`, the address space it reached leaves room under the limit.
fn under_the_limit(name: &str, classes: &[&str]) -> Outcome {
    under_the_limit_with(name, "default", classes)
}

/// [`under_the_limit`] in a child with these limits.
fn under_the_limit_with(name: &str, limits: &str, classes: &[&str]) -> Outcome {
    let out = run_child(name, &scenario(name), Some(LIMIT_KIB), limits);
    assert!(out.ended_well, "{name}: the child ended in an abort or a crash under `ulimit -v {LIMIT_KIB}`");
    let outcome = out.word("OUTCOME ");
    let peak = match out.word("VMPEAK ").as_str() {
        "unavailable" => None,
        value => Some(value.parse::<u64>().expect("the peak address space in KiB")),
    };
    let space = peak.map_or_else(|| "unavailable (no VmPeak)".to_owned(), |kib| format!("{kib} KiB"));
    eprintln!(
        "[memory] {name}: {outcome}, address space {space}, {} items, {} cells, {} shapes, {} bytes charged at the most beside a file of {} and a package of {}",
        out.number("ITEMS "),
        out.number("CELLS "),
        out.number("SHAPES "),
        out.number("CHARGED_PEAK "),
        out.number("FILE "),
        out.number("PACKAGE ")
    );
    assert!(classes.contains(&outcome.as_str()), "{name}: ended as {outcome}, not one of {classes:?}: {}", out.stdout);
    // The limit is what the process cannot pass, so a peak under it says nothing; the budget leaves a share of it for what no price counts (the allocator's slack, the process's
    // own 143 MB, a list that grows beside its old self), and **a read that has spent more than 90 percent of the limit has spent that share and more**: the budget is
    // too high, or a charge is too low. The widest of these cases is 79 percent.
    if let Some(peak) = peak {
        assert!(peak > 0 && peak < LIMIT_KIB / 100 * 90, "{name}: the address space reached {peak} KiB of the {LIMIT_KIB} the limit allows");
    }
    out
}

#[test]
#[cfg_attr(target_os = "macos", ignore = "macOS cannot set the address-space limit with ulimit -v")]
fn a_small_read_under_the_limit_reports_a_measured_peak_or_marks_it_unavailable() {
    let out = under_the_limit("typical_p1_1", &["read"]);
    if cfg!(target_os = "linux") || cost::status_kib("VmPeak:").is_some() {
        assert!(out.number("VMPEAK ") > 0);
    } else {
        assert_eq!(out.word("VMPEAK "), "unavailable");
    }
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn the_most_items_a_document_may_keep_in_four_parts_of_five_million_are_refused_in_words_under_the_address_limit() {
    let out = under_the_limit("unknown_four_parts", &[REFUSED_FOR_MEMORY]);
    assert!(out.stdout.contains("bytes of memory"), "{}", out.stdout);
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn the_most_empty_cells_a_document_may_keep_in_four_parts_are_refused_in_words_under_the_address_limit() {
    // The reader shares what is equal: the empty sheets of these shapes are one, so the memory these cells take is less, and what refuses the read is the cap of cells. It is made a quarter of what it
    // is, so that the test is short: `the_files_at_the_caps_...` reads as many cells as a document may have.
    under_the_limit_with("empty_cells_four_parts", "max_cells=4000000", &[REFUSED_FOR_MEMORY, "refused:too_many_cells"]);
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn the_worst_a_package_of_a_gigabyte_of_xml_costs_is_refused_in_words_under_the_address_limit() {
    let out = under_the_limit_with("gigabyte", FROM_TREES, &[REFUSED_FOR_MEMORY]);
    assert!(out.number("PACKAGE ") > 1_000_000_000, "the package is a gigabyte of XML: {}", out.number("PACKAGE "));
}

// macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit.
#[cfg(not(target_os = "macos"))]
fn a_gigabyte_of_xml_in_sixteen_parts_read_shape_by_shape_is_refused_in_words_under_the_address_limit(share: diacraft_testkit_base::parts::Part) {
    // Parts of 63 MiB hold no tree to speak of when they are read shape by shape: the parts are read until a budget is spent, the bytes of XML, the shapes of the document or the memory.
    // Each of the two files is a test of its own, so that they run beside each other.
    for name in share.of(["gigabyte", "gigabyte_dear_parts"]) {
        let out = under_the_limit(name, &[REFUSED_FOR_MEMORY, "refused:too_much_xml", "refused:too_many_shapes"]);
        assert!(out.number("PACKAGE ") > 1_000_000_000, "{name}: the package is a gigabyte of XML: {}", out.number("PACKAGE "));
        let (shapes, tree) = (out.number("SHAPES "), out.number("MAX_TREE_BYTES "));
        assert!(shapes > 400_000 && tree < 1_000_000, "{name}: more than a part was read, one shape at a time: {}", out.stdout);
    }
}
#[cfg(not(target_os = "macos"))]
diacraft_testkit_base::in_parts!(a_gigabyte_of_xml_in_sixteen_parts_read_shape_by_shape_is_refused_in_words_under_the_address_limit: part_1, part_2);

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn a_page_of_six_million_items_in_sixty_thousand_shapes_ends_as_a_read_or_a_refusal_in_words_under_the_address_limit() {
    // The most items a tree may have, in small shapes; and the dearest tree for its items, a chain of 190 elements, in each of thirty thousand.
    for (name, items) in [("unknown_in_sixty_thousand_shapes", 5_999_000), ("chains_in_thirty_thousand_shapes", 0)] {
        let out = under_the_limit(name, &["read", REFUSED_FOR_MEMORY]);
        assert!(out.number("MAX_TREE_BYTES ") < 1_000_000, "{name}: one shape at a time: {}", out.stdout);
        assert!(out.word("OUTCOME ") != "read" || out.number("MAX_XML_ITEMS ") > items, "{name}: {}", out.stdout);
    }
}

/// The files that come to a cap of the reader and not over the one before it: the items of a part, in equal sheets, in unknown elements and in the dearest trees, the items of a document, its cells, equal
/// and each of its own, and two parts of nearly the bytes a part may be.
#[test]
#[ignore = "reads some two gigabytes of XML: run by hand, in release"]
fn the_files_at_the_caps_of_items_cells_and_bytes_end_as_a_read_or_a_refusal_in_words_under_the_address_limit() {
    let read = ["read", REFUSED_FOR_MEMORY];
    for (name, classes) in [
        ("part_of_equal_sheets", ["read", "read"]),
        ("part_of_unknown_elements", read),
        ("part_of_chains", read),
        ("most_items_in_equal_sheets", ["refused:too_many_items"; 2]),
        ("most_cells_in_equal_sheets", ["refused:too_many_cells"; 2]),
        ("most_cells_in_sheets_of_their_own", [REFUSED_FOR_MEMORY; 2]),
        ("two_pages_of_250_mib", read),
    ] {
        let out = under_the_limit(name, &classes);
        eprintln!("[memory] {name}: {} seconds", out.word("SECONDS "));
        assert!(out.number("MAX_TREE_BYTES ") < 8_000_000, "{name}: one shape at a time: {}", out.stdout);
    }
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn a_gigabyte_of_xml_in_parts_the_pool_cannot_hold_the_tree_of_is_refused_before_the_first_is_parsed_under_the_address_limit() {
    // 400,000 shapes in a part: the bound of the parse is more than the pool a gigabyte of package leaves, and nothing is made of the part.
    let out = under_the_limit_with("gigabyte_dear_parts", FROM_TREES, &[REFUSED_FOR_MEMORY]);
    assert!(out.number("PACKAGE ") > 1_000_000_000, "the package is a gigabyte of XML: {}", out.number("PACKAGE "));
    assert!(out.number("SHAPES ") == 0, "no part was read: {}", out.stdout);
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn a_file_of_a_gigabyte_of_pictures_is_read_with_the_pictures_the_pool_can_hold_and_the_rest_left_out_under_the_address_limit() {
    let out = under_the_limit("pictures_gigabyte", &["read"]);
    // The pool, less the file and the package (1,048,583,071 and 1,048,580,054 bytes) and the 67.1 MB kept back for a list that grows, is 435.7 MB: one picture of
    // 262.1 MB is copied and the other three are not.
    assert_eq!(out.number("MEDIA_LEFT_OUT "), 3, "{}", out.stdout);
    // The three pictures the model did not copy are parts the document holds, and their bytes are the package's: held, and not counted a second time (F1: before it they were copies, and the file was refused).
    assert_eq!(out.number("HELD_PARTS "), 3, "{}", out.stdout);
    assert!(out.number("HELD_BYTES ") >= 3 * 250 * 1024 * 1024, "{}", out.stdout);
}

/// Review focus 4 of the native format's plan: now the document holds every kept part inflated, and a file near the package cap could have aborted at open.
/// **The bytes of a held part are the package's, moved into the document and not copied beside it** (F1), so a file main reads is read: three parts of 256 MiB and five of
/// 200 MiB, stored, end as a read under `ulimit -v 3000000`, with their bytes held once.
#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn large_embeddings_open_or_refuse_in_a_child_under_ulimit() {
    let big: u64 = 256 * 1024 * 1024;
    let out = under_the_limit("embeddings_three_stored", &["read"]);
    assert_eq!((out.number("HELD_PARTS "), out.number("HELD_BYTES ")), (3, 3 * big), "{}", out.stdout);
    // And a package of five parts of 200 MiB, a gigabyte with its file: the file, the package and the copy of a part, one at a time, are 2.3 GB.
    let out = under_the_limit("embeddings_five_of_200_stored", &["read"]);
    assert_eq!((out.number("HELD_PARTS "), out.number("HELD_BYTES ")), (5, 5 * 200 * 1024 * 1024), "{}", out.stdout);
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn a_hundred_thousand_shapes_of_a_diagram_are_refused_in_words_under_the_address_limit() {
    // Its pages are read shape by shape: what the shapes keep spends the memory.
    under_the_limit("typical_100k", &[REFUSED_FOR_MEMORY]);
    under_the_limit_with("typical_100k", FROM_TREES, &[REFUSED_FOR_MEMORY]);
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn the_most_items_one_part_may_hold_all_kept_as_unknown_elements_are_read_under_the_address_limit() {
    // In one shape: as many as one tree may have, however many the part may.
    under_the_limit("unknown_one_part_of_six_million", &["read"]);
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn nine_hundred_values_of_a_mebibyte_in_six_pages_are_refused_as_xml_or_memory_under_the_address_limit() {
    under_the_limit("long_values_900", &["refused:too_much_xml", REFUSED_FOR_MEMORY]);
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn nine_hundred_and_sixty_formulas_of_a_string_of_a_million_characters_are_read_or_refused_in_words_under_the_address_limit() {
    under_the_limit("formula_strings_8", &["read", REFUSED_FOR_MEMORY, "refused:too_much_xml"]);
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn every_budget_at_once_ends_as_a_read_or_a_refusal_in_words_under_the_address_limit() {
    let out = under_the_limit("every_budget", &["read", REFUSED_FOR_MEMORY, "refused:too_many_items"]);
    // The file is made so that every kind of thing is in it: the budgets it passes are said by the figures.
    assert!(out.number("CELLS ") > 600_000 && out.number("SHAPES ") > 20_000, "{}", out.stdout);
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn seven_pages_of_unknown_elements_and_a_page_of_chains_of_nested_elements_are_refused_in_words_under_the_address_limit() {
    let out = under_the_limit("chains_after_unknown_elements", &[REFUSED_FOR_MEMORY]);
    assert!(out.stdout.contains("bytes of memory"), "{}", out.stdout);
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn two_and_a_half_million_empty_cells_and_a_page_of_utf16_text_of_250_megabytes_are_read_or_refused_in_words_under_the_address_limit() {
    // The pool after the cells holds the page's text and its copy, and the file is read: the parse held 375 MB of text twice, uncounted, and the process was over the limit.
    under_the_limit("utf16_text_after_cells_2500k", &["read", REFUSED_FOR_MEMORY]);
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn three_and_a_half_million_empty_cells_and_a_page_of_utf16_text_of_250_megabytes_are_refused_in_words_under_the_address_limit() {
    // The pool after the cells does not hold the copy of the page's text and the room its tree can take for it (three times the 375 MB), and the part is refused before it
    // is decoded.
    // The reader shares what is equal: the empty sheets of the cells' shapes are one, the model is smaller, and the pool after them holds the copy of the page's
    // text: the file is read, within the address space, or refused in words.
    let out = under_the_limit("utf16_text_after_cells_3500k", &[REFUSED_FOR_MEMORY, "read"]);
    if out.word("OUTCOME ") != "read" {
        assert!(out.stdout.contains("bytes of memory"), "{}", out.stdout);
    }
    assert!(out.number("CELLS ") > 3_000_000, "the cells are all in the model before the page is refused: {}", out.stdout);
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn a_page_of_utf16_text_of_250_megabytes_is_read_under_the_address_limit() {
    under_the_limit("utf16_text_alone", &["read"]);
}
