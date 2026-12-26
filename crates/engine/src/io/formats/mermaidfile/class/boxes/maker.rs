//! The shape of each class and of each of its items, as they are made, from back to front.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, RowKey, Section, Shape, ShapeType, Sheet, Text, TextPart, Value};
use diacraft_mermaid::{Class, Member};

use super::super::kinds::Kind;
use super::super::sizes::{self, Lengths, MEMBER_HEIGHT};
use super::{Boxed, Item};
use crate::draw::ties::{IN_LIST, LIST_MEMBERS, Ties};
use crate::graphpage::cells::put;
use crate::graphpage::instances::{Instances, Unmade};
use crate::graphpage::lettering::{Letters, Ruler, paragraphs};
use crate::graphpage::node;
use crate::graphpage::{Meter, NoMemory};
use crate::stencil::{length, plain, text_row};

/// What the model holds for a class with its parts, and for each of its items, beside their texts, and how often it holds each text.
const CLASS_BYTES: usize = 163_840;
const ITEM_BYTES: usize = 32_768;
const TEXT_COPIES: usize = 4;

/// The sizes of the letters of a class's name and of its other texts, in points.
const NAME_POINTS: f64 = 12.0;
const TEXT_POINTS: f64 = 10.0;

/// The margins beside a class's name, and before a member, in inches: a text that comes this close to them may wrap, and the evaluator says how high it is.
const NAME_MARGINS: f64 = 8.0 / 72.0;
const MEMBER_MARGIN: f64 = 8.5 / 72.0;
const NEARLY: f64 = 0.02;

/// What the shapes are made with.
pub(super) struct Maker<'a> {
    page: u32,
    given: &'a mut Instances,
    meter: &'a mut Meter,
    ruler: &'a mut Ruler,
    /// The names that classes have.
    names: HashSet<Arc<str>>,
    /// The shapes made, from back to front.
    shapes: Vec<Arc<Shape>>,
}

impl<'a> Maker<'a> {
    /// A maker of the shapes of the page `page`, which holds nothing.
    pub(super) fn new(page: u32, given: &'a mut Instances, meter: &'a mut Meter, ruler: &'a mut Ruler) -> Maker<'a> {
        Maker { page, given, meter, ruler, names: HashSet::new(), shapes: Vec::new() }
    }

    /// The shapes made, from back to front.
    pub(super) fn into_shapes(self) -> Vec<Arc<Shape>> {
        self.shapes
    }

    /// The shape of `class` and after it those of its items.
    pub(super) fn class(&mut self, doc: &mut Document, class: &Class) -> Result<Boxed, Unmade> {
        let kind = Kind::of(class);
        self.charge(CLASS_BYTES, &class.label)?;
        let mut shape = Shape { kind: ShapeType::Shape, ..Shape::new(self.given.next_id()?) };
        let master = self.given.become_one(doc, self.meter, &mut shape, kind.master)?;
        let units = self.given.units();
        let widest = self.widest(class, &kind);
        let width = sizes::width(master.size_in(units).0, widest);
        let lengths = Lengths::of(kind.master, units);
        self.letter_class(&mut shape, class, &kind, width)?;
        let id = shape.id;
        let mut made = self.given.with_members(doc, self.page, shape, master)?;
        if let Some(words) = &kind.written {
            let line = Arc::make_mut(&mut made).children.get_mut(2).ok_or(NoMemory)?;
            Arc::make_mut(line).text = Some(plain_text(words));
        }
        let place = self.shapes.len();
        self.shapes.push(made);
        let may_wrap = self.may_wrap(&class.label, NAME_POINTS, 0, width - NAME_MARGINS);
        let mut boxed =
            Boxed { id, place, size: (width, 0.0), header: 0.0, lengths, is_keyword_shown: kind.shown.is_some(), may_wrap, items: Vec::new() };
        self.items(doc, class, &mut boxed, width)?;
        Ok(boxed)
    }

    /// The widest of the texts of `class`: its name, its keyword line and its members.
    fn widest(&mut self, class: &Class, kind: &Kind) -> f64 {
        let mut widest = self.width_of(&class.label, NAME_POINTS, 0);
        if let Some(words) = &kind.shown {
            widest = widest.max(self.width_of(words, TEXT_POINTS, 0));
        }
        for member in class.attributes.iter().chain(&class.methods) {
            widest = widest.max(self.width_of(&member.text, TEXT_POINTS, style_of(member)));
        }
        widest
    }

    fn width_of(&mut self, text: &str, points: f64, style: u8) -> f64 {
        self.ruler.size(&paragraphs(text), &Letters { size: points, style, ..Letters::USUAL }).0
    }

    fn may_wrap(&mut self, text: &str, points: f64, style: u8, room: f64) -> bool {
        text.contains('\n') || self.width_of(text, points, style) > room - NEARLY
    }

    fn charge(&mut self, bytes: usize, text: &str) -> Result<(), NoMemory> {
        self.meter.charge(bytes.saturating_add(text.len().saturating_mul(TEXT_COPIES)))
    }

    /// The text, width, keyword line and name of the shape of `class`.
    fn letter_class(&mut self, shape: &mut Shape, class: &Class, kind: &Kind, width: f64) -> Result<(), Unmade> {
        shape.text = Some(plain_text(&class.label));
        let sheet = Arc::make_mut(&mut shape.sheet);
        put(sheet, "Width", length(width));
        if kind.shows_keyword_itself() {
            let row = CellAddr::in_row("User", None, RowKey::name("StereoType"), "Value");
            sheet.set_cell(&row, Cell::constant(Value::from_text("1")).with_unit("BOOL")).map_err(|error| Unmade::Master(error.into()))?;
        }
        if let Some(name) = node::shape_name(&class.name) {
            let name = if self.names.insert(Arc::clone(&name)) { name } else { crate::draw::names::numbered(&name, shape.id) };
            crate::draw::names::set_name(shape, name);
        }
        Ok(())
    }

    /// The members of `class` and the separator between its attributes and methods, tied to it, after its shape.
    fn items(&mut self, doc: &mut Document, class: &Class, boxed: &mut Boxed, width: f64) -> Result<(), Unmade> {
        let inside = boxed.lengths.inside(width);
        let mut ties = Ties::default();
        for member in &class.attributes {
            self.member(doc, boxed, member, inside, &mut ties)?;
        }
        if !class.attributes.is_empty() && !class.methods.is_empty() {
            self.separator(doc, boxed, inside, &mut ties)?;
        }
        for member in &class.methods {
            self.member(doc, boxed, member, inside, &mut ties)?;
        }
        if !boxed.items.is_empty() {
            let shape = self.shapes.get_mut(boxed.place).ok_or(NoMemory)?;
            tie(Arc::make_mut(&mut Arc::make_mut(shape).sheet), &ties);
        }
        Ok(())
    }

    fn member(&mut self, doc: &mut Document, boxed: &mut Boxed, member: &Member, inside: f64, ties: &mut Ties) -> Result<(), Unmade> {
        self.charge(ITEM_BYTES, &member.text)?;
        let mut shape = self.item(doc, boxed.id, "uml-class.member", inside)?;
        shape.text = Some(plain_text(&member.text));
        let style = style_of(member);
        if style != 0 {
            let mut characters = Section::new("Character", None);
            characters.rows.push(text_row("Character", 0, vec![("Style", plain(f64::from(style)))]));
            Arc::make_mut(&mut shape.sheet).push_section(Arc::new(characters));
        }
        let may_wrap = self.may_wrap(&member.text, TEXT_POINTS, style, inside - MEMBER_MARGIN);
        boxed.items.push(Item { height: MEMBER_HEIGHT, may_wrap, is_separator: false });
        ties.add(LIST_MEMBERS, shape.id);
        self.shapes.push(Arc::new(shape));
        Ok(())
    }

    fn separator(&mut self, doc: &mut Document, boxed: &mut Boxed, inside: f64, ties: &mut Ties) -> Result<(), Unmade> {
        self.charge(ITEM_BYTES, "")?;
        let mut shape = self.item(doc, boxed.id, "uml-class.separator", inside)?;
        if boxed.lengths.is_us_class {
            put(Arc::make_mut(&mut shape.sheet), "Height", length(boxed.lengths.separator));
        }
        boxed.items.push(Item { height: boxed.lengths.separator, may_wrap: false, is_separator: true });
        ties.add(LIST_MEMBERS, shape.id);
        self.shapes.push(Arc::new(shape));
        Ok(())
    }

    /// An instance of `master` that is an item of the class `class`, `inside` wide.
    fn item(&mut self, doc: &mut Document, class: u32, master: &str, inside: f64) -> Result<Shape, Unmade> {
        let mut shape = Shape { kind: ShapeType::Shape, ..Shape::new(self.given.next_id()?) };
        self.given.become_one(doc, self.meter, &mut shape, master)?;
        let sheet = Arc::make_mut(&mut shape.sheet);
        put(sheet, "Width", length(inside));
        let mut ties = Ties::default();
        ties.add(IN_LIST, class);
        tie(sheet, &ties);
        Ok(shape)
    }
}

/// How the letters of `member` are set: a static one is underlined, an abstract one italic.
fn style_of(member: &Member) -> u8 {
    u8::from(member.is_static) * 4 + u8::from(member.is_abstract) * 2
}

fn plain_text(text: &str) -> Arc<Text> {
    Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Text::default() })
}

fn tie(sheet: &mut Sheet, ties: &Ties) {
    put(sheet, "Relationships", Cell::with_formula(&ties.print(), Some(Value::from_text("0"))));
}
