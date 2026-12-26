//! Carries out the edits a pass planned for the shapes of a page: their links, their scheme cells, and the square corners of a part that links the `Theme` style itself.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Family, Owner, ShapeRef, ShapeType, Sheet, SheetRef, Value};

use super::super::masters::{Families, Figures, drop_raw_links, family, family_mut, link, plain_shade_of_instance, read_the_page, square_instance};
use super::super::style::{given, theme_style_id};
use super::{Follow, PagePlan, SELECTORS, ShapeEdit, through_masters};
use crate::draw::{Problem, shape_mut};
use crate::formatting::work_out_readers;

/// Has the shapes of `plan` follow the style `theme`: the masters they can follow through are linked first ([`through_masters`]), and the members of a group among them are worked out last.
pub(super) fn follow(doc: &mut Document, plan: &PagePlan, theme: u32) -> Result<(), Problem> {
    let follows = through_masters(doc, std::slice::from_ref(plan), &[], theme);
    let mut figures = Figures::new(theme);
    link(doc, &follows, &mut figures)?;
    carry_out(doc, plan, Some((&follows, &mut figures)))?;
    work_out_members(doc, plan)
}

/// Works out what the members of the groups of `plan` that the theme reaches read of their group: the shades of the front of a cube, the lines of an electrical symbol, which the style
/// gives now and no write names. A command that works the page out whole needs no such pass.
fn work_out_members(doc: &mut Document, plan: &PagePlan) -> Result<(), Problem> {
    let cells = plan.figures.iter().flat_map(|(path, reached)| {
        let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(plan.page), path: path.clone() });
        let families = [Family::Line, Family::Fill, Family::Text].into_iter().zip(reached).filter(|(_, reached)| **reached);
        families.flat_map(|(family, _)| given(family)).map(move |addr| (sheet.clone(), addr))
    });
    let cells = cells.collect();
    work_out_readers(doc, plan.page, cells)
}

/// Carries out the edits: the links and the scheme cells of each shape. `through` holds the masters' shapes [`through_masters`] has follow the style, which [`link`] linked before, and the figures of
/// the masters; `None` for a command that has no shape follow the style. Returns how many times a shape began to follow the style (through its master or by a link of its own) and how many cells were
/// rewritten.
pub(super) fn carry_out(doc: &mut Document, plan: &PagePlan, mut through: Option<(&Families, &mut Figures)>) -> Result<(usize, usize), Problem> {
    let (mut links, mut cells) = (0_usize, 0_usize);
    // The groups that follow the style by a link of their own, and begin to or lose what Remove Theme wrote.
    let mut groups = Vec::new();
    for edit in &plan.plan {
        let shape = shape_mut(doc, plan.page, &edit.path).ok_or_else(|| Problem::failed("a shape of the page is not there"))?;
        if !edit.takes.is_empty() {
            let mut counted = shape.counted_sheet();
            for name in edit.takes {
                counted.remove_cell(&CellAddr::direct(name));
            }
        }
        let group = shape.kind == ShapeType::Group;
        let sheet = Arc::make_mut(&mut shape.sheet);
        let (mut itself, mut fills_itself) = (false, false);
        if let Some((follows, figures)) = &through {
            links = links.saturating_add(write_links(sheet, edit, figures.theme(), follows));
            itself = sheet.links.line == Some(figures.theme());
            fills_itself = sheet.links.fill == Some(figures.theme());
        }
        cells = cells.saturating_add(write_selectors(sheet, edit)?);
        if group {
            groups.push(ShapeRef { owner: Owner::Page(plan.page), path: edit.path.clone() });
        }
        // An instance that links the style itself is read by that link before its master's cells: a part that meets another holds the 0 itself, and so does a shade.
        if (itself || fills_itself)
            && let Some(at) = &edit.stands
            && let Some((_, figures)) = &mut through
        {
            if itself {
                square_instance(doc, plan.page, &edit.path, at, figures)?;
            }
            if fills_itself {
                plain_shade_of_instance(doc, plan.page, &edit.path, at, figures)?;
            }
        }
    }
    if let Some(theme) = theme_style_id(doc).filter(|theme| *theme != 0 && !groups.is_empty()) {
        read_the_page(doc, groups, theme)?;
    }
    Ok((links, cells))
}

/// Writes the links of one shape. → how many times it began to follow the style `theme`.
fn write_links(sheet: &mut Sheet, edit: &ShapeEdit, theme: u32, follows: &Families) -> usize {
    let (mut links, mut relinked) = (0_usize, false);
    let linked_now = edit.stands.as_ref().and_then(|at| follows.get(at));
    for (f, follow) in edit.families.iter().enumerate() {
        let through = family(edit.theirs, f) == Some(theme) || linked_now.is_some_and(|fs| fs.get(f).copied().unwrap_or(false));
        let (wanted, starts) = match follow {
            Follow::Nothing => continue,
            Follow::Own => (Some(theme), true),
            // The master's shape follows the style: the shape keeps no link of its own.
            Follow::Master { starts } if through => (None, *starts),
            // It cannot: the shape links the style itself, as before, or keeps the link it has.
            Follow::Master { starts: true } => (Some(theme), true),
            Follow::Master { starts: false } => continue,
        };
        let link = family_mut(&mut sheet.links, f);
        if *link != wanted {
            *link = wanted;
            relinked = true;
        }
        if starts {
            links = links.saturating_add(1);
        }
    }
    if relinked {
        drop_raw_links(sheet);
    }
    links
}

/// Writes the scheme cells of one shape. → how many.
fn write_selectors(sheet: &mut Sheet, edit: &ShapeEdit) -> Result<usize, Problem> {
    let mut cells = 0_usize;
    for (place, number) in &edit.selectors {
        let Some(name) = SELECTORS.get(*place) else { continue };
        let Some(mut cell) = sheet.cell(name).cloned() else { continue };
        cell.value = Some(Value::from_text(&number.to_string()));
        sheet.set_cell(&CellAddr::direct(name), cell).map_err(|e| Problem::failed(e.to_string()))?;
        cells = cells.saturating_add(1);
    }
    Ok(cells)
}
