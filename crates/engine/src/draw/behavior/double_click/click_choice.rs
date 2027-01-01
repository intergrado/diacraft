//! What a shape's double click is set to, read from the call its `EventDblClick` makes (the Behavior dialog's Double-Click tab).
//!
//! The formula is **never worked out**: the tree is looked at for the one call that says what the double click does, and every other formula is custom, which DiaCraft
//! writes nothing over unless a person picks another choice. Only the shape's own
//! cell and its master's count: a shape whose style alone holds one does what a shape with no cell does.

use diacraft_doc::{Cell, CellAddr, FormulaSlot, Resolver, SheetRef, Source};
use diacraft_formula::{Call, Expr, Number};
use diacraft_units::Unit;

use crate::draw::sheet::quoted;

/// The most characters the words of the help box hold.
pub const MOST_HELP: usize = 1_000;

/// What a shape's double click asks for, as far as its `EventDblClick` says.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ClickChoice {
    /// No cell, or `DEFAULTEVENT()`: the default, which edits the text of a shape.
    #[default]
    Default,
    /// A value and no formula, or the formula `0`: nothing happens.
    Nothing,
    /// `OPENTEXTWIN()`: the text is edited.
    EditText,
    /// `OPENSHEETWIN()`: the ShapeSheet of the shape opens.
    Sheet,
    /// `HELP("...")`: help of a file, which DiaCraft opens none of.
    Help(String),
    /// `GOTOPAGE("...")`, `OPENPAGE("...")` which shows the page in another window, or a `HYPERLINK` of this drawing: the page of that name is shown.
    Page { name: String, new_window: bool },
    /// `OPENGROUPWIN()`: the group opens in a window of its own.
    GroupWindow,
    /// `DOOLEVERB(...)`: a verb of another program's object, which DiaCraft starts none of.
    OleVerb,
    /// A macro or an add-on, which DiaCraft runs none of.
    Macro,
    /// Any other formula.
    Custom,
}

impl ClickChoice {
    /// The word `shape.behavior` and `shape.set_behavior` use.
    pub fn word(&self) -> &'static str {
        match self {
            ClickChoice::Default => "default",
            ClickChoice::Nothing => "nothing",
            ClickChoice::EditText => "text",
            ClickChoice::Sheet => "sheet",
            ClickChoice::Help(_) => "help",
            ClickChoice::Page { .. } => "page",
            ClickChoice::GroupWindow => "group_window",
            ClickChoice::OleVerb => "ole_verb",
            ClickChoice::Macro => "macro",
            ClickChoice::Custom => "custom",
        }
    }

    /// The formula that says this choice, `None` for one with no formula to write: nothing, which is a value of 0, and those DiaCraft does not write.
    pub(crate) fn formula(&self) -> Option<String> {
        Some(match self {
            ClickChoice::Default => "DEFAULTEVENT()".to_owned(),
            ClickChoice::EditText => "OPENTEXTWIN()".to_owned(),
            ClickChoice::Sheet => "OPENSHEETWIN()".to_owned(),
            ClickChoice::Help(words) => format!("HELP({})", quoted(words)),
            ClickChoice::Page { name, new_window: false } => format!("GOTOPAGE({})", quoted(name)),
            ClickChoice::Page { name, new_window: true } => format!("OPENPAGE({})", quoted(name)),
            ClickChoice::GroupWindow => "OPENGROUPWIN()".to_owned(),
            ClickChoice::Nothing | ClickChoice::OleVerb | ClickChoice::Macro | ClickChoice::Custom => return None,
        })
    }

    /// What the cell that the search for `EventDblClick` found says, `None` where no sheet on the way holds it.
    pub(crate) fn of_cell(cell: Option<&Cell>) -> ClickChoice {
        match cell.map(|c| (&c.formula, c.value.is_some())) {
            None | Some((FormulaSlot::NoFormula | FormulaSlot::Inherit, _) | (FormulaSlot::Absent, false)) => ClickChoice::Default,
            Some((FormulaSlot::Absent, true)) => ClickChoice::Nothing,
            Some((FormulaSlot::Local(formula), _)) => formula.ast.as_ref().map_or(ClickChoice::Custom, ClickChoice::of_expr),
        }
    }

    /// What the shape at `sheet` is set to.
    pub(crate) fn read(resolver: &Resolver<'_>, sheet: &SheetRef) -> ClickChoice {
        let found = resolver.resolve(sheet, &CellAddr::direct("EventDblClick"));
        let own = found.as_ref().filter(|f| !matches!(f.formula.source, Source::Style { .. }));
        ClickChoice::of_cell(own.and_then(|f| f.formula.cell))
    }

    /// What a parsed formula says. A call of `OPENGROUPWIN` anywhere opens a group's window, whatever stands round it.
    fn of_expr(expr: &Expr) -> ClickChoice {
        if calls_open_group_window(expr) {
            return ClickChoice::GroupWindow;
        }
        let expr = guarded(expr);
        if is_zero(expr) {
            return ClickChoice::Nothing;
        }
        let Some(call) = plain_call(expr) else { return ClickChoice::Custom };
        let name = call.name.strip_prefix('_').unwrap_or(&call.name);
        let is = |wanted: &str| name.eq_ignore_ascii_case(wanted);
        if is("OPENTEXTWIN") {
            ClickChoice::EditText
        } else if is("OPENSHEETWIN") {
            ClickChoice::Sheet
        } else if is("DEFAULTEVENT") {
            ClickChoice::Default
        } else if is("DOOLEVERB") {
            ClickChoice::OleVerb
        } else if ["RUNMACRO", "CALLTHIS", "RUNADDON", "RUNADDONWARGS", "QUEUEMARKEREVENT"].into_iter().any(is) {
            ClickChoice::Macro
        } else if is("HELP") && call.args.len() == 1 {
            text_at(call, 0).map_or(ClickChoice::Custom, ClickChoice::Help)
        } else if (is("GOTOPAGE") || is("OPENPAGE")) && call.args.len() == 1 {
            let new_window = is("OPENPAGE");
            text_at(call, 0).map_or(ClickChoice::Custom, |name| ClickChoice::Page { name, new_window })
        } else if is("HYPERLINK") {
            own_page(call).unwrap_or(ClickChoice::Custom)
        } else {
            ClickChoice::Custom
        }
    }
}

/// Whether `expr` is the number 0 with no unit.
fn is_zero(expr: &Expr) -> bool {
    matches!(expr, Expr::Number(Number::Measured { value, unit: Unit::Unitless, .. }) if *value == 0.0)
}

/// `expr` without the `GUARD` that keeps it from a drag.
fn guarded(expr: &Expr) -> &Expr {
    match plain_call(expr) {
        Some(call) if call.is("GUARD") && call.args.len() == 1 => call.args.first().and_then(Option::as_ref).unwrap_or(expr),
        _ => expr,
    }
}

/// The call of `expr`, when it is a call that no sheet qualifies.
fn plain_call(expr: &Expr) -> Option<&Call> {
    match expr {
        Expr::Call(call) if call.qualifiers.is_empty() => Some(call),
        _ => None,
    }
}

/// The string the argument `at` of `call` is written as.
fn text_at(call: &Call, at: usize) -> Option<String> {
    match call.args.get(at)?.as_ref()? {
        Expr::Str(text) => Some(text.to_string()),
        _ => None,
    }
}

/// The page a `HYPERLINK` names when it is a link of this drawing: no address, a sub-address, no extra words and no frame; its fourth argument says whether it
/// opens a new window.
fn own_page(call: &Call) -> Option<ClickChoice> {
    let blank = |at: usize| call.args.get(at).and_then(Option::as_ref).is_none_or(|e| matches!(e, Expr::Str(s) if s.is_empty()));
    if call.args.len() > 5 || !blank(0) || !blank(2) || !blank(4) {
        return None;
    }
    let name = text_at(call, 1).filter(|name| !name.is_empty())?;
    let new_window = match call.args.get(3).and_then(Option::as_ref) {
        None | Some(Expr::Bool(false)) => false,
        Some(Expr::Bool(true)) => true,
        Some(Expr::Number(Number::Measured { value, .. })) => *value != 0.0,
        Some(_) => return None,
    };
    Some(ClickChoice::Page { name, new_window })
}

/// Whether the formula calls `OPENGROUPWIN` (or `_OPENGROUPWIN`) anywhere in it. It walks with a stack of its own, so a tree of any depth the parser makes is
/// looked at without recursion.
fn calls_open_group_window(expr: &Expr) -> bool {
    let mut stack: Vec<&Expr> = vec![expr];
    while let Some(e) = stack.pop() {
        match e {
            Expr::Call(c) => {
                if c.qualifiers.is_empty() && (c.is("OPENGROUPWIN") || c.is("_OPENGROUPWIN")) {
                    return true;
                }
                stack.extend(c.args.iter().flatten());
            }
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => {
                stack.push(a);
                stack.push(b);
            }
            _ => {}
        }
    }
    false
}
