//! `diacraft-stencil-gen sheets --out <DIR> [--only <ID>[,<ID>...]]`: a picture of the shapes of every stencil that shows a master, for the pages of
//! the website about the stencils. Run by `cargo xtask stencils --sheets <DIR>`.
//!
//! Each picture is `<DIR>/<stencil id>.png`: a grid of the shapes in the order the Shapes window lists them, each with its name under it, on a
//! transparent ground, at most [`MAX_BYTES`] ([`fit`]). The same stencils give the same bytes on every run and machine: the shapes are built
//! from the program's own tables and drawn in its own fonts.

mod draw;
mod fit;

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use diacraft_engine::stencil::index;
use diacraft_engine::stencil::store::{Provider, with_provider};
use diacraft_help::sheet::{MAX_BYTES, STEPS, first_step};
use diacraft_render::Renderer;

use crate::previews::{pngs_in, write};
use draw::Drawing;

const USAGE: &str = "usage: diacraft-stencil-gen sheets --out <DIR> [--only <ID>[,<ID>...]]";

/// The most bytes all the pictures may take together.
pub const MAX_TOTAL_BYTES: usize = 8_000_000;

/// What the arguments ask for.
#[derive(Debug, PartialEq, Eq)]
struct Args {
    out: PathBuf,
    /// The stencils to draw; every one when `None`.
    only: Option<Vec<String>>,
}

/// One stencil's picture as made.
struct Made {
    stencil: String,
    png: Vec<u8>,
    /// How many tiles it has.
    shapes: usize,
    /// Whether it is drawn with smaller tiles than its number of shapes asks for, to stay within its limit.
    smaller: bool,
    /// The masters whose tile is an empty frame, and why.
    skipped: Vec<(String, String)>,
}

/// Draws the pictures the arguments ask for and writes them; what it says on success.
pub fn run(args: &[OsString]) -> Result<String, String> {
    let args = parse_args(args)?;
    let all = index::write::ids();
    let ids = chosen(&all, args.only.as_deref())?;
    let made = made(&ids, args.only.is_some())?;
    within_cap(&made, MAX_TOTAL_BYTES)?;
    put(&args.out, &made, args.only.is_none())?;
    Ok(report(&made, &args.out))
}

fn parse_args(args: &[OsString]) -> Result<Args, String> {
    let (mut out, mut only) = (None, None);
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it.next().filter(|v| !v.is_empty()).ok_or(USAGE)?;
        let slot = match flag.to_str() {
            Some("--out") => &mut out,
            Some("--only") => &mut only,
            _ => return Err(USAGE.to_owned()),
        };
        if slot.replace(value.clone()).is_some() {
            return Err(USAGE.to_owned());
        }
    }
    let Some(out) = out else { return Err(USAGE.to_owned()) };
    let only = only.map(|ids| ids.to_string_lossy().split(',').map(str::to_owned).filter(|id| !id.is_empty()).collect());
    Ok(Args { out: out.into(), only })
}

/// The stencils to draw, in the order of the catalogue: those of `only`, each of which the program must hold, or every one.
fn chosen<'a>(all: &[&'a str], only: Option<&[String]>) -> Result<Vec<&'a str>, String> {
    let Some(only) = only else { return Ok(all.to_vec()) };
    if let Some(missing) = only.iter().find(|id| !all.contains(&id.as_str())) {
        return Err(format!("no stencil `{missing}`"));
    }
    Ok(all.iter().filter(|id| only.iter().any(|wanted| wanted == *id)).copied().collect())
}

/// The pictures of the stencils `ids`, in their order. A stencil that shows no master has none, and is refused when it was asked for by name
/// (`named`).
fn made(ids: &[&str], named: bool) -> Result<Vec<Made>, String> {
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::use_bundled_fonts());
    with_provider(&Provider::Tables, || {
        let mut out = Vec::new();
        for &id in ids {
            let shapes = draw::shapes(id)?;
            if shapes == 0 {
                if named {
                    return Err(format!("the stencil `{id}` shows no shape"));
                }
                continue;
            }
            let fitted = fit::within(shapes, MAX_BYTES, |step| draw::drawing(id, step, &mut renderer)).map_err(|e| format!("{id}: {e}"))?;
            let smaller = STEPS.get(first_step(shapes)) != Some(&fitted.step);
            let Drawing { tiles, skipped, .. } = fitted.drawing;
            out.push(Made { stencil: id.to_owned(), png: fitted.png, shapes: tiles.len(), smaller, skipped });
        }
        Ok(out)
    })
}

fn total(made: &[Made]) -> usize {
    made.iter().map(|m| m.png.len()).sum()
}

/// The largest of the pictures, as words.
fn largest(made: &[Made]) -> String {
    made.iter().max_by_key(|m| m.png.len()).map(|m| format!("{}, {} bytes", m.stencil, m.png.len())).unwrap_or_default()
}

/// Fails when the pictures together pass `most` bytes, naming the largest.
fn within_cap(made: &[Made], most: usize) -> Result<(), String> {
    let all = total(made);
    if all <= most {
        return Ok(());
    }
    Err(format!("the pictures take {all} bytes together, past the cap of {most} (the largest: {})", largest(made)))
}

/// Makes `out` hold the pictures of `made`; with `all`, takes away the other pictures there.
fn put(out: &Path, made: &[Made], all: bool) -> Result<(), String> {
    fs::create_dir_all(out).map_err(|e| format!("making {}: {e}", out.display()))?;
    if all {
        for name in pngs_in(out)? {
            if !made.iter().any(|m| format!("{}.png", m.stencil) == name) {
                let path = out.join(&name);
                fs::remove_file(&path).map_err(|e| format!("removing {}: {e}", path.display()))?;
            }
        }
    }
    made.iter().try_for_each(|m| write(&out.join(format!("{}.png", m.stencil)), &m.png))
}

/// What a run says: the count and the bytes, the largest picture, and each master that left an empty frame.
fn report(made: &[Made], out: &Path) -> String {
    let shapes: usize = made.iter().map(|m| m.shapes).sum();
    let smaller = made.iter().filter(|m| m.smaller).count();
    let mut said = format!(
        "{} pictures of {shapes} shapes, {} bytes in all (the largest: {}; {smaller} with smaller tiles than their shapes ask), in {}",
        made.len(),
        total(made),
        largest(made),
        out.display()
    );
    for m in made {
        for (master, why) in &m.skipped {
            said.push_str(&format!("\n{}: no shape drawn for {master}: {why}", m.stencil));
        }
    }
    said
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-stencil-gen/src/sheets/tests.rs"]
mod tests;
