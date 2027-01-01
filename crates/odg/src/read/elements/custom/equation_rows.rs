//! The equations of a custom shape as `User` rows. Where `drawooo:sub-view-size` gives the path a box of its own, each equation is worked out in both boxes: one that the path uses keeps the value of the
//! path's box, and the others that of the box of the text areas, glue points and handles.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::Row;

use super::super::equations::{self, Compiled, Env, Eval, FrameSize};
use super::super::geometry::ViewBox;
use super::ctx::Ctx;
use super::named_row;
use crate::error::OdgError;
use crate::read::values::cells;
use crate::read::values::names::{Names, Ns};
use crate::read::{Reader, cost};

/// The equations as they stand before the path is read.
pub(super) enum Equations {
    /// One box for all of the geometry: the rows.
    One(Vec<Arc<Row>>),
    /// The path has a box of its own: the equations in it and in the box of the places, and that box.
    Two { path: (Vec<Compiled>, Vec<Eval>), place: (Vec<Compiled>, Vec<Eval>), place_box: (ViewBox, FrameSize) },
}

impl Equations {
    /// The equations of the geometry, whose elements are `elements`, read against the box of `ctx`, and against `place_box` too where the places have another one. From here `ctx` takes note of
    /// the equations that the formulas it compiles name.
    pub(super) fn before_the_path<'t>(
        r: &mut Reader,
        names: &mut Names<'t>,
        elements: &[&'t El],
        ctx: &mut Ctx<'t>,
        place_box: Option<(ViewBox, FrameSize)>,
    ) -> Result<Equations, OdgError> {
        let sources = sources_of(r, names, elements, ctx)?;
        let (vb, log) = (ctx.vb, ctx.log);
        let Some(place_box) = place_box else {
            let compiled = compile(r, ctx, &sources, (vb, log))?;
            ctx.evaluate(&compiled);
            return Ok(Equations::One(rows_of(r, &compiled, &ctx.values)?));
        };
        ctx.track_uses = true;
        let path_compiled = compile(r, ctx, &sources, (vb, log))?;
        let place_compiled = compile(r, ctx, &sources, place_box)?;
        let path_values = evaluate(&path_compiled, ctx, (vb, log));
        let place_values = evaluate(&place_compiled, ctx, place_box);
        ctx.values = path_values.clone();
        Ok(Equations::Two { path: (path_compiled, path_values), place: (place_compiled, place_values), place_box })
    }

    /// The `User` rows, once the path has been read. With two boxes, `ctx` goes on in the box of the places, with the value the path's box gives to each equation the path uses.
    pub(super) fn after_the_path(self, r: &mut Reader, ctx: &mut Ctx<'_>) -> Result<Vec<Arc<Row>>, OdgError> {
        let ((path_compiled, path_values), (compiled, values), (vb, log)) = match self {
            Equations::One(rows) => return Ok(rows),
            Equations::Two { path, place, place_box } => (path, place, place_box),
        };
        let direct = std::mem::take(&mut ctx.uses);
        let is_path = used(&path_compiled, &direct);
        let count = is_path.iter().filter(|is| **is).count();
        let total = compiled.len().saturating_add(count);
        let mut place_index: Vec<u32> = Vec::with_capacity(compiled.len());
        let mut next = u32::try_from(compiled.len()).unwrap_or(u32::MAX);
        for &path in &is_path {
            if path {
                place_index.push(next);
                next = next.saturating_add(1);
            } else {
                let at = u32::try_from(place_index.len()).unwrap_or(u32::MAX);
                place_index.push(at);
            }
        }
        let mut rows: Vec<Compiled> = Vec::with_capacity(total);
        let mut values_out: Vec<Eval> = Vec::with_capacity(total);
        for (at, &path) in is_path.iter().enumerate() {
            if path {
                rows.push(path_compiled.get(at).cloned().unwrap_or_default());
                values_out.push(path_values.get(at).copied().unwrap_or(Eval { value: 0.0, error: None }));
            } else {
                rows.push(compiled.get(at).map_or_else(Compiled::default, |c| place_compiled_row(c, &place_index)));
                values_out.push(values.get(at).copied().unwrap_or(Eval { value: 0.0, error: None }));
            }
        }
        for (at, &path) in is_path.iter().enumerate() {
            if path {
                rows.push(compiled.get(at).map_or_else(Compiled::default, |c| place_compiled_row(c, &place_index)));
                values_out.push(values.get(at).copied().unwrap_or(Eval { value: 0.0, error: None }));
            }
        }
        for index in ctx.by_name.values_mut() {
            *index = place_index.get(*index as usize).copied().unwrap_or(*index);
        }
        ctx.values = values_out;
        ctx.vb = vb;
        ctx.log = log;
        ctx.track_uses = false;
        rows_of(r, &rows, &ctx.values)
    }
}

fn place_compiled_row(compiled: &Compiled, place_index: &[u32]) -> Compiled {
    let mut out = compiled.clone();
    out.text = renumbered_text(&out.text, place_index);
    out
}

fn renumbered_text(text: &str, place_index: &[u32]) -> String {
    const PREFIX: &str = "User.ODFEq";
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(PREFIX) {
        let (before, from) = rest.split_at(at + PREFIX.len());
        out.push_str(before);
        let digits = from.bytes().take_while(|b| b.is_ascii_digit()).count();
        let old = from.get(..digits).and_then(|d| d.parse::<usize>().ok());
        let new = old.and_then(|at| place_index.get(at).copied());
        if let Some(new) = new {
            out.push_str(&new.to_string());
        } else if let Some(head) = from.get(..digits) {
            out.push_str(head);
        }
        rest = from.get(digits..).unwrap_or("");
    }
    out.push_str(rest);
    out
}

/// The equations' names and formulas, and the names they give.
fn sources_of<'t>(r: &mut Reader, names: &mut Names<'t>, elements: &[&'t El], ctx: &mut Ctx<'t>) -> Result<Vec<(&'t str, &'t str)>, OdgError> {
    let mut sources: Vec<(&'t str, &'t str)> = Vec::with_capacity(elements.len());
    for el in elements {
        let mark = names.enter(el);
        let attrs = names.attrs(el);
        r.saw_attrs(attrs.len());
        sources.push((attrs.peek(Ns::Draw, "name").unwrap_or(""), attrs.peek(Ns::Draw, "formula").unwrap_or("")));
        names.leave(mark);
    }
    for (i, (name, _)) in sources.iter().enumerate() {
        if !name.is_empty() {
            ctx.by_name.entry(name).or_insert(u32::try_from(i).unwrap_or(u32::MAX));
        }
    }
    Ok(sources)
}

/// The equations compiled in the box `vb` and with `log` for the frame's sides.
fn compile<'t>(
    r: &mut Reader,
    ctx: &mut Ctx<'t>,
    sources: &[(&'t str, &'t str)],
    (vb, log): (ViewBox, FrameSize),
) -> Result<Vec<Compiled>, OdgError> {
    let mut compiled: Vec<Compiled> = Vec::with_capacity(sources.len());
    for (_, formula) in sources {
        r.path_units(1);
        ctx.work.compiled = ctx.work.compiled.saturating_add(formula.len() as u64);
        let env = Env { vb, stretch: ctx.stretch, log, has_fill: ctx.has_fill, has_stroke: ctx.has_stroke, mods: &ctx.mods };
        let c = equations::compile(formula, &ctx.by_name, &env);
        // What the compiled formula holds (its operations, names and translation) is held with the others of the shape until they are
        // evaluated: charged before the next is read. The cell's tree is charged by its nodes when the cell is made.
        r.take_model_bytes(c.bytes())?;
        for n in &c.mods {
            ctx.named_mods.insert(*n);
        }
        compiled.push(c);
    }
    Ok(compiled)
}

/// The equations of `compiled` evaluated once each in dependency order in the box `vb` and with `log` for the frame's sides.
fn evaluate(compiled: &[Compiled], ctx: &mut Ctx<'_>, (vb, log): (ViewBox, FrameSize)) -> Vec<Eval> {
    let Ctx { stretch, has_fill, has_stroke, mods, work, .. } = ctx;
    let env = Env { vb, stretch: *stretch, log, has_fill: *has_fill, has_stroke: *has_stroke, mods: mods.as_slice() };
    equations::evaluate_all(compiled, &env, &mut *work)
}

/// Which equations the formulas of a path use, directly or through another equation.
fn used(compiled: &[Compiled], direct: &BTreeSet<u32>) -> Vec<bool> {
    let mut used = vec![false; compiled.len()];
    let mut stack: Vec<u32> = direct.iter().copied().collect();
    while let Some(at) = stack.pop() {
        let Some(slot) = used.get_mut(at as usize) else { continue };
        if *slot {
            continue;
        }
        *slot = true;
        if let Some(c) = compiled.get(at as usize) {
            stack.extend(c.deps.iter().copied());
        }
    }
    used
}

/// The `User` rows of `compiled` with the values `values`, each made into cells and charged as it goes.
fn rows_of(r: &mut Reader, compiled: &[Compiled], values: &[Eval]) -> Result<Vec<Arc<Row>>, OdgError> {
    let mut rows = Vec::with_capacity(compiled.len());
    for (i, c) in compiled.iter().enumerate() {
        let value = values.get(i).copied().unwrap_or(Eval { value: 0.0, error: None });
        let mut cell = match (&c.error, c.text.is_empty()) {
            (None, false) => r.forms.cell(&c.text, value.value, None),
            _ => cells::plain(0.0),
        };
        if let Some(code) = value.error {
            cell.error = Some(Arc::from(code));
            if c.error.is_some() {
                r.warn("equation_unreadable", || "an equation cannot be read; its cell is an error".to_owned());
            }
        }
        r.take_items(cost::ROW)?;
        r.take_cells(1)?;
        rows.push(named_row(&format!("ODFEq{i}"), vec![("Value", cell)]));
    }
    Ok(rows)
}
