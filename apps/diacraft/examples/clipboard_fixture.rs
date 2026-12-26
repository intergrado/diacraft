//! A fixture for the testers who check shapes through a real system clipboard (the clipboard spec's test matrix). It uses the desktop app's own
//! parts: the engine's copy and fragment, the window's item and read, and the desktop adapter over the system's clipboard. **It talks to the real clipboard of the
//! machine it runs on**: run it only on a test machine.
//!
//! ```text
//! cargo run -p diacraft --example clipboard_fixture -- save <file.diacraft>   the fixture drawing, to open in DiaCraft
//! cargo run -p diacraft --example clipboard_fixture -- copy                   puts the fixture's shapes and their pictures on the clipboard, and holds them
//!                                                                             until Enter
//! cargo run -p diacraft --example clipboard_fixture -- copy-page              the same for a copy with nothing selected: the page and its picture
//! cargo run -p diacraft --example clipboard_fixture -- pictures <folder>      writes each system's picture formats of the selection and of the page as files,
//!                                                                             with a shape beside the selection that its pictures must not show; no clipboard is
//!                                                                             touched
//! cargo run -p diacraft --example clipboard_fixture -- paste [<file>]         reads the clipboard, pastes into a new drawing and says what came
//! ```
//!
//! The fixture is the spec's: rectangle A (2 by 1 inches, red, `Alpha`), rectangle B (2 by 1, blue, dashed 2 pt, `Ünïcødé ✓`), a connector from A to B glued at
//! both ends with an arrow at B, and a group of two circles of half an inch.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

use std::process::ExitCode;
use std::time::{Duration, Instant};

use diacraft_desktop::system_clipboard::Desktop;
use diacraft_engine::Session;
use diacraft_engine::doc::{Owner, TextPart};
use diacraft_engine::draw::worked::Worked;
use diacraft_engine::draw::{self, shown_parts_with};
use diacraft_ui_egui::SystemClipboard;
use diacraft_ui_egui::clipboard::labels_of;
use diacraft_ui_egui::system_clipboard::{Platform, Put, ShapesOffer, copy_item};
use serde_json::{Value, json};

/// How long the fixture waits for the system clipboard.
const WAIT: Duration = Duration::from_secs(10);

fn run(session: &mut Session, command: &str, params: Value) -> Result<Value, String> {
    session.execute(command, &params).map_err(|e| format!("{command}: {e}"))
}

fn id_of(answer: &Value) -> Result<u64, String> {
    answer["id"].as_u64().ok_or_else(|| format!("no id in {answer}"))
}

/// The fixture drawing and the four shapes to copy.
fn fixture() -> Result<(Session, Vec<u64>), String> {
    diacraft_engine::measure::use_system_fonts();
    let mut s = Session::new();
    run(&mut s, "file.new", json!({}))?;
    let drop = |s: &mut Session, master: &str, x: f64, y: f64, w: f64, h: f64| -> Result<u64, String> {
        let id = id_of(&run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}))?)?;
        run(s, "shape.resize", json!({"id": id, "x": x - w / 2.0, "y": y - h / 2.0, "width": w, "height": h}))?;
        Ok(id)
    };
    let a = drop(&mut s, "rectangle", 2.0, 6.0, 2.0, 1.0)?;
    let b = drop(&mut s, "rectangle", 6.0, 6.0, 2.0, 1.0)?;
    let c = drop(&mut s, "ellipse", 2.0, 3.0, 0.5, 0.5)?;
    let d = drop(&mut s, "ellipse", 3.0, 3.0, 0.5, 0.5)?;
    run(&mut s, "shape.set_text", json!({"id": a, "text": "Alpha"}))?;
    run(&mut s, "shape.set_text", json!({"id": b, "text": "Ünïcødé ✓"}))?;
    run(&mut s, "shape.format", json!({"ids": [a], "fill": "#FF0000"}))?;
    run(&mut s, "shape.format", json!({"ids": [b], "fill": "#0000FF", "pattern": 2, "weight": 2.0}))?;
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}))?)?;
    run(&mut s, "shape.format", json!({"ids": [connector], "end_arrow": 4}))?;
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [c, d]}))?)?;
    Ok((s, vec![a, b, connector, group]))
}

fn save(path: &str) -> Result<(), String> {
    let (mut s, _) = fixture()?;
    run(&mut s, "file.save_as", json!({"path": path}))?;
    println!("saved the fixture to {path}");
    Ok(())
}

/// The session's copy of the fixture (`whole_page`: with nothing selected), and its labels; with `beside`, a magenta shape between A and B that is not
/// selected, which a picture of the selection must not show.
fn copied(whole_page: bool, beside: bool) -> Result<(Session, Vec<u8>, String), String> {
    let (mut s, ids) = fixture()?;
    if beside {
        let id = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 6.0}))?)?;
        run(&mut s, "shape.resize", json!({"id": id, "x": 3.6, "y": 5.0, "width": 0.8, "height": 2.0}))?;
        run(&mut s, "shape.set_text", json!({"id": id, "text": "Not selected"}))?;
        run(&mut s, "shape.format", json!({"ids": [id], "fill": "#FF00FF"}))?;
    }
    let params = if whole_page { json!({"page": 1}) } else { json!({"ids": ids}) };
    run(&mut s, "edit.copy", params)?;
    let copied = s.clipboard_fragment().map_err(|e| e.to_string())?.ok_or("nothing copied")?;
    if let Some(why) = copied.not_carried {
        return Err(why);
    }
    let fragment = copied.fragment;
    let doc = s.document().ok_or("no drawing")?;
    let shapes: Vec<u32> = if whole_page {
        draw::page_shapes(doc, 1).map_err(|e| format!("{e:?}"))?
    } else {
        ids.iter().filter_map(|id| u32::try_from(*id).ok()).collect()
    };
    let labels = labels_of(doc, 1, &shapes);
    Ok((s, fragment, labels))
}

/// What each system's item gives, written under `folder` as `<system>-<what>-<number>.<type>`, read back by nothing: a tester opens the files.
fn pictures(folder: &str) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    for (what, whole_page) in [("selection", false), ("page", true)] {
        let (s, fragment, labels) = copied(whole_page, true)?;
        for (system, platform) in [("windows", Platform::Windows), ("mac", Platform::Mac), ("unix", Platform::Unix)] {
            let picture = s.clipboard_picture().ok_or("the copy has no picture")?;
            let (mut item, notes) = copy_item(Some(&fragment), &labels, Some(&picture), platform);
            println!("{system} {what}: formats {:?}; notes {notes:?}", item.formats());
            for (n, format) in item.formats().iter().enumerate() {
                let deadline = Instant::now() + WAIT;
                match item.fetch(format, deadline) {
                    Ok(Some(bytes)) => {
                        let (extension, bytes) = file_of(format.mac_name(), &bytes);
                        let path = format!("{folder}/{system}-{what}-{n}.{extension}");
                        std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
                        println!(
                            "  {n}: {} bytes in {path} ({:?})",
                            item.fetch(format, deadline).ok().flatten().map_or(0, |b| b.len()),
                            format.windows_name()
                        );
                    }
                    Ok(None) => println!("  {n}: not offered"),
                    Err(why) => println!("  {n}: {why}"),
                }
            }
        }
    }
    Ok(())
}

/// The file type of a format by its macOS name, and its bytes as a file: a Windows bitmap gets a BMP file header in front.
fn file_of(mac: &str, bytes: &[u8]) -> (&'static str, Vec<u8>) {
    match mac {
        "public.png" => ("png", bytes.to_vec()),
        "public.svg-image" => ("svg", bytes.to_vec()),
        "com.adobe.pdf" => ("pdf", bytes.to_vec()),
        "public.tiff" => ("tiff", bytes.to_vec()),
        "public.html" => ("html", bytes.to_vec()),
        "public.utf8-plain-text" => ("txt", bytes.to_vec()),
        "" => {
            let mut file = b"BM".to_vec();
            file.extend_from_slice(&u32::try_from(bytes.len().saturating_add(14)).unwrap_or(u32::MAX).to_le_bytes());
            file.extend_from_slice(&[0; 4]);
            file.extend_from_slice(&(14u32 + 124).to_le_bytes());
            file.extend_from_slice(bytes);
            ("bmp", file)
        }
        _ => ("bin", bytes.to_vec()),
    }
}

fn copy(whole_page: bool) -> Result<(), String> {
    let (s, fragment, labels) = copied(whole_page, false)?;
    let picture = s.clipboard_picture().ok_or("the copy has no picture")?;
    let (item, notes) = copy_item(Some(&fragment), &labels, Some(&picture), Platform::current());
    println!("shapes: {} bytes; labels: {labels:?}; formats: {:?}; notes: {notes:?}", fragment.len(), item.formats());
    let mut desktop = Desktop::system().map_err(|e| e.to_string())?;
    let written = match desktop.put(item, Box::new(|| {})) {
        Put::Done(written) => written,
        Put::Failed(why) => return Err(why),
        Put::Running(mut pending) => {
            let end = Instant::now() + WAIT;
            loop {
                if let Some(answer) = pending.poll() {
                    break answer?;
                }
                if Instant::now() >= end {
                    return Err("the system clipboard did not take the shapes".to_owned());
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    };
    println!("written: {written:?}");
    println!("The clipboard holds the shapes while this runs. Paste elsewhere, then press Enter.");
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).map_err(|e| e.to_string())?;
    Ok(())
}

fn paste(path: Option<&str>) -> Result<(), String> {
    let mut desktop = Desktop::system().map_err(|e| e.to_string())?;
    let mut pending = desktop.read_shapes(false, Box::new(|| {})).ok_or("the host cannot read")?;
    let end = Instant::now() + WAIT;
    let offer = loop {
        if let Some(offer) = pending.poll() {
            break offer;
        }
        if Instant::now() >= end {
            return Err("the system clipboard did not answer".to_owned());
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let bytes = match offer {
        ShapesOffer::Shapes(bytes) => bytes,
        other => return Err(format!("the clipboard holds no shapes: {other:?}")),
    };
    println!("shapes: {} bytes", bytes.len());
    let mut s = Session::new();
    run(&mut s, "file.new", json!({}))?;
    s.receive_clipboard(diacraft_engine::ClipboardOffer::Shapes(&bytes)).map_err(|e| e.to_string())?;
    let answer = run(&mut s, "edit.paste", json!({}))?;
    println!("pasted: {answer}");
    let doc = s.document().ok_or("no drawing")?;
    let page = doc.page(1).ok_or("no page")?;
    let worked = Worked::new(doc);
    for shape in page.shapes.iter() {
        let Some(at) = doc.find_shape(Owner::Page(1), shape.id) else { continue };
        let text: String = shown_parts_with(&worked, &at).iter().filter_map(|p| if let TextPart::Chars(t) = p { Some(&**t) } else { None }).collect();
        println!("shape {}: members {}, label {:?}", shape.id, shape.children.len(), text.trim());
    }
    println!("connections: {}", page.connects.len());
    if let Some(path) = path {
        run(&mut s, "file.save_as", json!({"path": path}))?;
        println!("saved what was pasted to {path}");
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match words.as_slice() {
        ["save", path] => save(path),
        ["copy"] => copy(false),
        ["copy-page"] => copy(true),
        ["pictures", folder] => pictures(folder),
        ["paste"] => paste(None),
        ["paste", path] => paste(Some(path)),
        _ => Err("use: save <file> | copy | copy-page | pictures <folder> | paste [<file>]".to_owned()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("clipboard_fixture: {why}");
            ExitCode::FAILURE
        }
    }
}
