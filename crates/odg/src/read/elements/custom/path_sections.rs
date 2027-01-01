//! The subpaths of a custom shape's outline, from the text of its path.

mod unfilled;

pub(crate) use unfilled::unfilled;

use super::builder::{Builder, Sec};
use super::ctx::Ctx;
use super::faces::letter_shade;
use super::path_fault::PathFault;
use super::q::Q;
use super::space::Space;
use super::subpath::Subpath;
use super::{Axis, Parts, Tok, arity, tokens};
use crate::read::Reader;
use crate::read::elements::geometry::Budget;

/// The subpaths of the `draw:enhanced-path` `path`, or the fault that makes it a path drawn as its box.
pub(super) fn path_sections(r: &mut Reader, ctx: &mut Ctx<'_>, budget: &mut Budget, space: Space, path: &str) -> Result<Parts, PathFault> {
    let toks = tokens(path);
    let mut b = Builder {
        r,
        ctx,
        budget,
        space,
        done: Vec::new(),
        cur: None,
        set_from: 0,
        set_no_fill: false,
        set_no_line: false,
        set_shade: None,
        pen: (Q::num(0.0), Q::num(0.0)),
    };
    let mut at = 0usize;
    while let Some(tok) = toks.get(at) {
        at += 1;
        let Tok::Cmd(mut command) = *tok else { return Err(PathFault::Malformed) };
        let Some(n) = arity(command) else { return Err(PathFault::Malformed) };
        if n == 0 {
            b.budget.take(1)?;
            match command {
                'Z' => {
                    if let Some(start) = b.cur.as_ref().map(|s| s.start.clone()) {
                        if !b.at(&start) {
                            b.line_to(&start)?;
                        }
                        b.pen = start;
                    }
                }
                'N' => b.end_set()?,
                'F' => b.set_no_fill = true,
                'S' => b.set_no_line = true,
                letter => b.set_shade = letter_shade(letter),
            }
            continue;
        }
        // One or more groups of parameters: after the first, the command repeats; pairs after an `M` are lines, and `X` and `Y` alternate.
        let mut groups = 0usize;
        while let Some(group) = toks.get(at..at + n) {
            if !group.iter().all(|t| matches!(t, Tok::Param(_))) {
                break;
            }
            b.budget.take(1)?;
            let mut args: Vec<Q> = Vec::with_capacity(n);
            for (i, t) in group.iter().enumerate() {
                if let Tok::Param(text) = t {
                    let far = b.space.far_literal(axis_of(command, i), text);
                    args.push(far.or_else(|| b.ctx.param_strict(text)).ok_or(PathFault::Malformed)?);
                }
            }
            // What the group's expressions cost to read, before the group is made into rows (it may make none).
            b.ctx.charge(b.r)?;
            at += n;
            b.group(command, &args)?;
            groups += 1;
            command = match command {
                'M' => 'L',
                'X' => 'Y',
                'Y' => 'X',
                other => other,
            };
        }
        // The command ended before its first group was whole, or its parameters were not parameters.
        if groups == 0 {
            return Err(PathFault::Malformed);
        }
    }
    b.end_set()?;
    let subpath =
        |sec: Sec| Subpath { rows: sec.rows, no_fill: sec.no_fill, no_line: sec.no_line, is_covered: false, set: sec.set, shade: sec.shade };
    Ok(b.done.into_iter().map(subpath).collect())
}

/// The axis the `i`-th parameter of a group of `command` is along, when it is a coordinate or a half-axis that goes out with the far side (item 3): the half-axes of `G` and the angles are
/// not.
fn axis_of(command: char, i: usize) -> Option<Axis> {
    match command {
        'G' => None,
        'T' | 'U' if i >= 4 => None,
        _ => Some(if i.is_multiple_of(2) { Axis::X } else { Axis::Y }),
    }
}
