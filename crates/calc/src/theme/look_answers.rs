//! The answers of a `THEMEVAL()` with no argument, kept by the look of the sheet that asks (`look.rs`).
//!
//! **The colour of words on a theme of DiaCraft's is asked of the look and then of the sheet** (`readable.rs`): what the lists give is the look's, and the fill and the text block are the sheet's.
//!
//! A shape under a theme holds the call in some forty cells, and each is answered from the same few cells of the shape, at 25 to 60 steps an answer. A page of ten thousand boxes
//! of one style asks the theme the same forty questions for each of them. So a sheet's look is read once, and each question is worked out once for a look.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellAddr, FormulaSlot, Resolved, SheetRef, ValueKind};
use diacraft_formula::Expr;

use crate::eval::reading::cells::is_action_cell;
use crate::eval::values::value::Value;
use crate::eval::{CellAddress, Evaluator};
use crate::functions::color::theme_selected;
use crate::rules::{KEY_BYTES, LOOP_ERROR, MAX_LOOK_ANSWERS};
use crate::theme::look::Look;
use crate::theme::names::{P, host_property, other_host_cell, root_cell};
use crate::theme::readable::{ThemeWords, is_words, ours};

/// What an evaluator keeps of the theme's answers.
#[derive(Debug)]
pub(crate) struct LookAnswers {
    /// The sheet that asked last, and the number of its look: a reader asks for the cells of one shape after another.
    last: Option<(SheetRef, usize)>,
    /// The looks met, each by a number.
    looks: HashMap<Look, usize>,
    answers: HashMap<Question, Value>,
    /// What each look says of the colour of words, for the looks that were asked.
    words: HashMap<usize, Words>,
    /// The most looks and the most answers kept.
    most: usize,
    /// Whether something was not kept for want of room.
    full: bool,
}

/// What a look says of the colour of the words of its shapes.
#[derive(Clone, Debug)]
enum Words {
    /// One colour for them all, as for any other cell: the theme is none of DiaCraft's.
    Alike,
    /// The lists give no plain colour, so each shape is worked out alone.
    Apart,
    /// The lists give this, and the fill and the text block of each shape decide.
    ByGround(Arc<ThemeWords>),
}

/// A question of a look: the number of the look, the cell, and the unit the cell holds (a bare number takes it).
type Question = (usize, CellAddr, Option<Arc<str>>);

impl Evaluator<'_, '_> {
    /// What [`Evaluator::evaluate`] gives for a cell whose formula, its own or inherited, is a `THEMEVAL()` with no argument and nothing else; `None` for any other cell.
    /// **The answer is kept for every sheet of the same look**: it costs one step where a sheet that the theme reads alike has asked for the same cell, and what
    /// `evaluate` costs where none has. The numbers of [`Evaluator::stats`] that count what an evaluation met (the fallbacks) count an answer once.
    pub fn theme_answer(&mut self, at: &CellAddress) -> Option<Value> {
        let (unit, colour) = {
            let found = self.res.resolve(&at.sheet, &at.addr)?;
            if !names_no_property(&found) || is_action_cell(&at.addr) {
                return None;
            }
            let held = found.value.cell.or(found.formula.cell).and_then(|cell| cell.unit.clone());
            (held, found.default.kind == ValueKind::Color)
        };
        let Some(look) = self.number_of_look(&at.sheet) else { return Some(self.evaluate(at)) };
        if !self.steps(1) {
            return Some(Value::Error(LOOP_ERROR));
        }
        if is_words(&at.addr) {
            match self.words_of_look(look, &at.sheet) {
                Words::Alike => {}
                Words::Apart => return Some(self.evaluate(at)),
                Words::ByGround(words) => {
                    let shown = self.words_on(&at.sheet, &words);
                    return Some(if self.exhausted() { Value::Error(LOOP_ERROR) } else { Value::Color(shown) });
                }
            }
        }
        let question = (look, at.addr.clone(), unit);
        if let Some(kept) = self.looks.answers.get(&question) {
            return Some(kept.clone());
        }
        let answer = self.evaluate(at);
        if !self.exhausted() && !(colour && self.root_holds_words(&at.addr)) {
            self.keep_answer(question, &answer);
        }
        Some(answer)
    }

    /// Keeps at most `most` looks and `most` answers from now on (a share of a walk has its part of what the walk keeps).
    pub fn keep_theme_answers(&mut self, most: usize) {
        self.looks.most = most;
    }

    /// Whether a look or an answer was not kept because the table was full: a reader that kept more could have spent fewer steps.
    pub fn theme_answers_full(&self) -> bool {
        self.looks.full
    }

    /// The number of the sheet's look, or `None` when the steps ran out or there is no room for another look.
    fn number_of_look(&mut self, sheet: &SheetRef) -> Option<usize> {
        if let Some((last, number)) = &self.looks.last
            && last == sheet
        {
            return Some(*number);
        }
        let look = self.look_of(sheet);
        if self.exhausted() {
            return None;
        }
        let number = match self.looks.looks.get(&look) {
            Some(number) => *number,
            None => {
                let number = self.looks.looks.len();
                if !self.has_room(number) {
                    return None;
                }
                self.looks.looks.insert(look, number);
                number
            }
        };
        self.looks.last = Some((sheet.clone(), number));
        Some(number)
    }

    /// What the look numbered `look`, which `sheet` has, says of the colour of words: found once for the look.
    fn words_of_look(&mut self, look: usize, sheet: &SheetRef) -> Words {
        if let Some(known) = self.looks.words.get(&look) {
            return known.clone();
        }
        let found = self.find_words(sheet);
        if self.exhausted() {
            return Words::Apart;
        }
        if self.has_room(self.looks.words.len()) {
            self.looks.words.insert(look, found.clone());
        }
        found
    }

    fn find_words(&mut self, sheet: &SheetRef) -> Words {
        let cells = self.scheme_cells(sheet);
        if !theme_selected(cells) {
            return Words::Alike;
        }
        let Ok(sel) = self.select(sheet, cells) else { return Words::Alike };
        // A scheme of 0 for the lists is no list.
        if !ours(&sel) || cells[if sel.connector { 3 } else { 2 }] == 0.0 {
            return Words::Alike;
        }
        match self.stepped(&sel, P::TextColour) {
            Ok(Value::Color(own)) => Words::ByGround(Arc::new(self.theme_words(&sel, own))),
            _ => Words::Apart,
        }
    }

    fn keep_answer(&mut self, question: Question, answer: &Value) {
        if self.has_room(self.looks.answers.len()) && self.ctx.hold_bytes(answer.heap_bytes()) {
            self.looks.answers.insert(question, answer.clone());
        }
    }

    /// Whether a table of `len` entries takes another: the entry is held memory, accounted.
    fn has_room(&mut self, len: usize) -> bool {
        if len >= self.looks.most {
            self.looks.full = true;
            return false;
        }
        self.ctx.hold_bytes(KEY_BYTES)
    }

    /// Whether the root style holds words in the cell that stands for the colour cell `addr` where the theme has no answer. Words in a colour cell are read as a formula **on
    /// the sheet that asks**, so what they give is that sheet's alone.
    fn root_holds_words(&mut self, addr: &CellAddr) -> bool {
        let root = match host_property(addr) {
            Some(P::Other) => other_host_cell(addr),
            Some(property) => root_cell(property).unwrap_or_else(|| addr.clone()),
            None => addr.clone(),
        };
        matches!(self.read_cell(&SheetRef::Style(0), &root).view, Value::Text(_))
    }
}

impl Default for LookAnswers {
    fn default() -> LookAnswers {
        LookAnswers { last: None, looks: HashMap::new(), answers: HashMap::new(), words: HashMap::new(), most: MAX_LOOK_ANSWERS, full: false }
    }
}

/// Whether the formula found is a `THEMEVAL()` that names no property and gives no default: the cell shows what the theme gives a cell of its name, and nothing that a person chose.
pub fn names_no_property(found: &Resolved<'_>) -> bool {
    let Some(FormulaSlot::Local(formula)) = found.formula.cell.map(|cell| &cell.formula) else { return false };
    matches!(&formula.ast, Ok(Expr::Call(call)) if call.is("THEMEVAL") && call.qualifiers.is_empty() && call.args.is_empty())
}
