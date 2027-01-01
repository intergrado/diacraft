//! The reference that lets a link's sub-address follow the page it names.
//!
//! A link of this drawing has no address, and its `SubAddress` names a page, or a shape of a page after a slash. The cell of such a link holds the formula
//! `Pages[<NameU of the page>]!ThePage!PAGENAME()`, with `&"/<shape>"` after it for a shape, and the text as its value: a rename of the page changes the text.
//! The cell stays plain text when the link has an address (the sub-address is then a fragment), when the text names no page of the drawing, when the text has blanks at its
//! ends, and when no reference finds the page by the name it is written with.
//!
//! A formula a person wrote is theirs: a command that writes the reference anew leaves it as it is ([`reads_ours`]), and it follows by itself what it names.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, FormulaSlot, Resolver, SheetRef, Value};
use diacraft_formula::{BinaryOp, Expr, Formula, Qualifier, page_index, page_index_text};

use crate::draw::links::{PageNamed, page_in};

/// The edit that writes the `SubAddress` of a link whose `Address` is `address`: the formula that names the page when `sub_address` names one of this drawing, else the text alone.
/// The value is `sub_address` either way.
pub(in crate::draw) fn sub_address_edit(doc: &Document, address: &str, sub_address: &str) -> CellEdit {
    let value = Value::from_text(sub_address);
    match reference(doc, address, sub_address) {
        Some(formula) => CellEdit::Formula { formula: Arc::new(formula), value: Some(value) },
        None => CellEdit::Value(value),
    }
}

/// The formula that reads the name of the page `sub_address` names, and a shape's name after it; `None` when the cell is to hold the text alone.
fn reference(doc: &Document, address: &str, sub_address: &str) -> Option<Formula> {
    if !address.trim().is_empty() || sub_address.is_empty() || sub_address.trim() != sub_address {
        return None;
    }
    let PageNamed { page, shape, .. } = page_in(doc, sub_address)?;
    let page = doc.page(page)?;
    // A reference finds a page by its `NameU` before a `Name`: the name written is one that finds this page.
    let finds = |name: &str| doc.page_an_index_finds(&page_index(name)).is_some_and(|p| p.id == page.id);
    let index = [page.name_u.as_deref(), Some(&*page.name)].into_iter().flatten().find(|name| finds(name))?;
    let mut source = format!("Pages{}!ThePage!PAGENAME()", page_index_text(index));
    if let Some(shape) = shape {
        source.push_str("&\"/");
        source.push_str(&shape.replace('"', "\"\""));
        source.push('"');
    }
    let formula = diacraft_formula::parse(&source);
    formula.is_parsed().then_some(formula)
}

/// Whether the cell that `addr` reads on `sheet`, its master's included, is one a command may write over ([`is_ours`]); a cell that holds no formula at all is.
pub(in crate::draw) fn reads_ours(res: &Resolver<'_>, sheet: &SheetRef, addr: &CellAddr) -> bool {
    res.resolve(sheet, addr).and_then(|found| found.formula.cell).is_none_or(is_ours)
}

/// Whether the cell holds no formula of its own, a text, or a reference of the form [`reference`] writes, alone or inside `GUARD`.
fn is_ours(cell: &Cell) -> bool {
    let FormulaSlot::Local(formula) = &cell.formula else { return true };
    formula.ast.as_ref().is_ok_and(|expr| match unguarded(expr) {
        Expr::Str(_) => true,
        Expr::Binary(BinaryOp::Cat, page, shape) => matches!(&**shape, Expr::Str(text) if text.starts_with('/')) && is_page_name(page),
        other => is_page_name(other),
    })
}

/// What `GUARD` holds, else `expr` itself: a guard says that the cell is not to be written, not what it names, and the write is then refused in words.
fn unguarded(expr: &Expr) -> &Expr {
    let Expr::Call(call) = expr else { return expr };
    match call.args.as_slice() {
        [Some(inner)] if call.is("GUARD") && call.qualifiers.is_empty() => inner,
        _ => expr,
    }
}

/// Whether `expr` is `Pages[<name>]!ThePage!PAGENAME()`, in any letter case. A name of digits is read as a number.
fn is_page_name(expr: &Expr) -> bool {
    let Expr::Call(call) = expr else { return false };
    let [Qualifier::Path(pages), Qualifier::Path(page)] = call.qualifiers.as_slice() else { return false };
    let ([pages], [page]) = (pages.as_slice(), page.as_slice()) else { return false };
    call.is("PAGENAME")
        && call.args.is_empty()
        && pages.name.eq_ignore_ascii_case("Pages")
        && pages.index.is_some()
        && page.name.eq_ignore_ascii_case("ThePage")
        && page.index.is_none()
}
