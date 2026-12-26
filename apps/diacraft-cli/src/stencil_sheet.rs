//! `diacraft-cli stencil-sheet`: all the shapes of a stencil, with their names, in one PNG picture.
//!
//! The picture is the engine's (`diacraft_engine::stencil::contact_sheet`), written whole or not at all and never over the stencil. STENCIL is a
//! built-in stencil's id, or a stencil file: a `.vssx`, `.vssm` or `.diacraft-stencil` file is opened as `stencil.open` opens it, and a legacy
//! XML stencil (`.vsx`) is read as `file.open` reads it and handed on as a `.diacraft-stencil` in a folder of its own that is removed.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use clap::ArgMatches;
use craft_atomic::atomic_write;
use diacraft_color::Rgba;
use diacraft_engine::stencil::contact_sheet::{self, MADE_AT, SheetOptions};
use diacraft_engine::stencil::{Units, bundled_rows, find_stencil};
use diacraft_engine::{Session, shown};
use diacraft_render::export::{encode_png, unpremultiply};
use diacraft_render::{Parallel, Renderer, default_threads};
use serde_json::{Value, json};

use crate::args::{FontChoice, bundled_fonts, flag, one, single_file};
use crate::convert::engine_words;
use crate::export::{describe, refuse_the_same_file};
use crate::{Failure, write_answer};

/// The most characters of an argument or a message that is repeated.
const MOST_SHOWN: usize = 300;

/// The extensions that make STENCIL the path of a stencil file.
const EXTENSIONS: [&str; 4] = ["vssx", "vssm", "vsx", "diacraft-stencil"];

/// A new folder of this run's own under the system's temporary one, removed when it is dropped.
struct Scratch(PathBuf);

/// What `stencil-sheet` was asked.
#[derive(Debug, PartialEq)]
pub struct SheetArgs {
    /// The id of a built-in stencil, or the path of a stencil file.
    pub stencil: String,
    /// `--out PATH`: the PNG to write.
    pub out: String,
    pub columns: u32,
    pub tile: u32,
    pub scale: f64,
    pub units: Units,
    pub names: bool,
    pub transparent: bool,
}

impl Scratch {
    fn new() -> Result<Scratch, Failure> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_nanos());
        let name = format!("diacraft-cli-sheet-{}-{}-{nanos}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let path = std::env::temp_dir().join(name);
        // `create_dir` refuses a folder that is there, so nothing another put there is used.
        std::fs::create_dir(&path).map_err(|e| Failure::Message(format!("cannot make a temporary folder: {}", describe(&e))))?;
        Ok(Scratch(path))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // Litter in the temporary folder is harmless.
        std::fs::remove_dir_all(&self.0).ok();
    }
}

/// Reads the words of `stencil-sheet` out of what clap found.
pub fn parse(sub: &ArgMatches, fonts: &mut FontChoice) -> Result<SheetArgs, String> {
    bundled_fonts(sub, fonts)?;
    let stencil = single_file(sub, "`stencil-sheet` takes one stencil: a second was given")?;
    let stencil = stencil.ok_or_else(|| "nothing to draw: give a built-in stencil's id or a stencil file".to_owned())?;
    let out = one(sub, "out")?.ok_or_else(|| "nowhere to write: give --out PATH".to_owned())?;
    // A line that names the stencil as the place to write is refused when it is run, in the words for that.
    if out != stencil && !has_extension(&out, "png") {
        return Err("--out must end in .png: the sheet is a PNG picture".to_owned());
    }
    let columns = whole(sub, "columns", (1, 40), 8)?;
    let tile = whole(sub, "tile", (32, 512), 96)?;
    let scale = match one(sub, "scale")? {
        None => 1.0,
        Some(value) => value.parse::<f64>().ok().filter(|n| (1.0..=4.0).contains(n)).ok_or("--scale must be a number from 1 to 4")?,
    };
    let units = match one(sub, "units")?.as_deref() {
        None | Some("us") => Units::Us,
        Some("metric") => Units::Metric,
        Some(_) => return Err("--units must be `us` or `metric`".to_owned()),
    };
    let (names, transparent) = (!flag(sub, "no-names")?, flag(sub, "transparent")?);
    Ok(SheetArgs { stencil, out, columns, tile, scale, units, names, transparent })
}

/// A whole number of `range` given to `--name`, or `default`.
fn whole(sub: &ArgMatches, name: &str, (least, most): (u32, u32), default: u32) -> Result<u32, String> {
    let Some(value) = one(sub, name)? else { return Ok(default) };
    let number = value.parse::<u32>().ok().filter(|n| (least..=most).contains(n) && value.bytes().all(|b| b.is_ascii_digit()));
    number.ok_or_else(|| format!("--{name} must be a whole number from {least} to {most}"))
}

fn has_extension(path: &str, extension: &str) -> bool {
    Path::new(path).extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case(extension))
}

pub fn run(args: SheetArgs) -> Result<(), Failure> {
    let is_file = EXTENSIONS.iter().any(|extension| has_extension(&args.stencil, extension));
    if is_file {
        refuse_the_same_file(&args.stencil, &args.out, "--out is the stencil itself: it would be written over")?;
    }
    let mut session = crate::new_session();
    // A calendar or a timeline takes today's date from the clock: the same sheet every day.
    session.pin_clock(Some(MADE_AT));
    let id = if is_file { open_file(&mut session, &args.stencil)? } else { built_in(&args.stencil)?.to_owned() };
    let options = SheetOptions {
        columns: args.columns,
        tile: args.tile,
        names: args.names,
        scale: args.scale,
        units: args.units,
        paper: (!args.transparent).then_some(Rgba::WHITE),
    };
    // The faces `main` read once for the run, as `export` draws in them.
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    renderer.set_parallel(Parallel::with_threads(default_threads()));
    let sheet = contact_sheet::draw(&mut session, &id, &mut renderer, &options)
        .map_err(|problem| Failure::Message(format!("cannot make the sheet: {}", shown(&problem.message, MOST_SHOWN))))?;
    let picture = &sheet.picture;
    let bytes = encode_png(picture.width, picture.height, &unpremultiply(&picture.rgba_premul), Some(96.0 * args.scale))
        .map_err(|e| Failure::Message(e.to_string()))?;
    diacraft_engine::prefs::written(atomic_write(Path::new(&args.out), &bytes))
        .map_err(|e| Failure::Message(format!("cannot write the file: {}", describe(&e))))?;
    let skipped: Vec<Value> =
        sheet.skipped.iter().map(|s| json!({"master": s.master, "name": shown(&s.name, MOST_SHOWN), "why": shown(&s.why, MOST_SHOWN)})).collect();
    write_answer(&json!({
        "out": args.out,
        "stencil": args.stencil,
        "masters": sheet.tiles.len(),
        "width": picture.width,
        "height": picture.height,
        "bytes": bytes.len(),
        "skipped": skipped,
    }))
}

/// The id of the built-in stencil `word` names, or what it may have meant.
fn built_in(word: &str) -> Result<&'static str, Failure> {
    let found = find_stencil(word).map(|stencil| stencil.id).or_else(|| bundled_rows::find(word).map(|row| row.id));
    found.ok_or_else(|| {
        let nearest = contact_sheet::nearest_ids(word).join("`, `");
        let extensions = EXTENSIONS.map(|extension| format!(".{extension}")).join(", ");
        Failure::Message(format!("unknown stencil `{}`: the nearest ids are `{nearest}` (a stencil file ends in {extensions})", shown(word, 64)))
    })
}

/// The id of the stencil that the file `path` holds, opened in `session`.
fn open_file(session: &mut Session, path: &str) -> Result<String, Failure> {
    let cannot = |e: &diacraft_engine::error::EngineError| Failure::Message(format!("cannot open the stencil: {}", engine_words(e)));
    if has_extension(path, "vsx") {
        return open_legacy(session, path, cannot);
    }
    let opened = session.execute("stencil.open", &json!({ "path": path })).map_err(|e| cannot(&e))?;
    opened_id(&opened)
}

/// A legacy XML stencil, which `stencil.open` does not read: opened as a file, written as DiaCraft's own stencil and opened as that.
fn open_legacy(session: &mut Session, path: &str, cannot: impl Fn(&diacraft_engine::error::EngineError) -> Failure) -> Result<String, Failure> {
    let folder = Scratch::new()?;
    let held = folder.0.join("stencil.diacraft-stencil");
    session.execute("file.open", &json!({ "path": path, "edit_template": true })).map_err(|e| cannot(&e))?;
    session.execute("file.save_as", &json!({ "path": held.to_string_lossy() })).map_err(|e| cannot(&e))?;
    let opened = session.execute("stencil.open", &json!({ "path": held.to_string_lossy() })).map_err(|e| cannot(&e))?;
    opened_id(&opened)
}

fn opened_id(opened: &Value) -> Result<String, Failure> {
    let id = opened.get("id").and_then(Value::as_str);
    id.map(str::to_owned).ok_or_else(|| Failure::Message("cannot open the stencil: it has no id (please report this bug)".to_owned()))
}
