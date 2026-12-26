//! The things of a recipe that have a line: sequence flows, message flows, associations and data associations.

use diacraft_bpmn::write::model::{Artifact, DataFlow, Direction, Expression, Key, MessageFlow, Sequence, Text};

use super::{Recipe, Thing, What, words};

const DIRECTIONS: [Direction; 3] = [Direction::None, Direction::One, Direction::Both];

impl Recipe<'_> {
    /// Adds a sequence flow between two flow nodes of one page, whatever holds them.
    pub(super) fn add_sequence(&mut self) -> Option<()> {
        let from = self.pick(|thing| thing.what.node().is_some())?;
        let source = self.thing(from)?;
        let page = source.page;
        let to = self.pick(|thing| thing.page == page && thing.what.node().is_some())?;
        let target = self.thing(to)?.key;
        let key = self.key(page)?;
        let common = self.common(key)?;
        let condition = if self.bytes.flag()? { Some(Expression { text: self.word()?, language: self.word()? }) } else { None };
        let line = self.line(key)?;
        let (home, _) = source.what.node()?;
        self.homes.get_mut(home)?.content.flows.push(Sequence { common, source: source.key, target, condition });
        self.things.push(Thing { key, page, what: What::Sequence { from, to } });
        self.trace(page, line)
    }

    /// Makes a sequence flow the one that its source takes when no other is, where the source can have one.
    pub(super) fn set_default(&mut self) -> Option<()> {
        let flow = self.pick(|thing| matches!(thing.what, What::Sequence { .. }))?;
        let Thing { key, what: What::Sequence { from, .. }, .. } = self.thing(flow)? else { return None };
        let may_have_default = match self.thing(from)?.what {
            What::Activity { .. } => true,
            What::Gateway { may_have_default, .. } => may_have_default,
            _ => false,
        };
        if may_have_default {
            self.node(from)?.default = Some(key);
        }
        Some(())
    }

    /// Adds a message flow on a page with pools, which may show the envelope of a message.
    pub(super) fn add_message_flow(&mut self) -> Option<()> {
        let with_pools: Vec<bool> = self.file.pages.iter().map(|page| page.collaboration.is_some()).collect();
        let is_end = |thing: &Thing| matches!(thing.what, What::Pool | What::Activity { .. } | What::Event { .. });
        let from = self.pick(|thing| is_end(thing) && with_pools.get(thing.page) == Some(&true))?;
        let Thing { key: source, page, .. } = self.thing(from)?;
        let to = self.pick(|thing| is_end(thing) && thing.page == page)?;
        let target = self.thing(to)?.key;
        let key = self.key(page)?;
        let (common, mut line, says) = (self.common(key)?, self.line(key)?, self.bytes.byte()?);
        line.is_initiating = (says & 1 != 0).then_some(says & 2 != 0);
        let message = match says >> 6 {
            // Its message is one that has a shape.
            1 => self.pick(|thing| matches!(thing.what, What::Message)).and_then(|at| self.thing(at)).map(|message| message.key),
            // It is one that has none.
            2 => {
                let key = self.key(page)?;
                let common = self.common(key)?;
                self.file.messages.push(common);
                Some(key)
            }
            _ => None,
        };
        self.collaboration(page)?.flows.push(MessageFlow { common, source, target, message });
        self.things.push(Thing { key, page, what: What::Other });
        self.trace(page, line)
    }

    /// Adds an association between any two things of a page, lines among them.
    pub(super) fn add_association(&mut self) -> Option<()> {
        let from = self.pick(|_| true)?;
        let Thing { key: source, page, .. } = self.thing(from)?;
        let to = self.pick(|thing| thing.page == page)?;
        let target = self.thing(to)?.key;
        let key = self.key(page)?;
        let (common, mut line, says) = (self.common(key)?, self.line(key)?, self.bytes.byte()?);
        let (name, direction) = (self.word()?, self.bytes.one_of(&DIRECTIONS)?);
        line.name = name;
        line.from = (says & 1 != 0).then_some(source);
        line.to = (says & 2 != 0).then_some(target);
        let association = Artifact::Association { common, source, target, direction };
        if self.file.pages.get(page)?.collaboration.is_some() {
            self.collaboration(page)?.artifacts.push(association);
        } else {
            self.homes.iter_mut().find(|home| home.page == page)?.content.artifacts.push(association);
        }
        self.things.push(Thing { key, page, what: What::Other });
        self.trace(page, line)
    }

    /// Adds data that goes into an activity or an event, or comes out of it.
    pub(super) fn add_data_flow(&mut self) -> Option<()> {
        let step = self.pick(|thing| matches!(thing.what, What::Activity { .. } | What::Event { .. }))?;
        let Thing { page, what, .. } = self.thing(step)?;
        let data = self.pick(|thing| thing.page == page && matches!(thing.what, What::Data))?;
        let data = self.thing(data)?.key;
        // An event that catches gives data, and one that throws takes it.
        let is_input = if let What::Event { catches, .. } = what { !catches } else { self.bytes.flag()? };
        let key = self.key(page)?;
        let (common, mut line, name) = (self.common(key)?, self.line(key)?, self.word()?);
        line.name = name;
        let flow = DataFlow { common, data, is_half: false };
        let node = self.node(step)?;
        if is_input {
            node.inputs.push(flow)
        } else {
            node.outputs.push(flow)
        }
        self.things.push(Thing { key, page, what: What::Other });
        self.trace(page, line)
    }

    /// Adds data that goes along a sequence flow between two activities: it comes out of the one and goes into the other, and one line stands for both.
    pub(super) fn add_data_on_a_flow(&mut self) -> Option<()> {
        let flow = self.pick(|thing| matches!(thing.what, What::Sequence { .. }))?;
        let Thing { key: on, page, what: What::Sequence { from, to } } = self.thing(flow)? else { return None };
        if !self.thing(from)?.what.is_activity() || !self.thing(to)?.what.is_activity() {
            return None;
        }
        let data = self.pick(|thing| thing.page == page && matches!(thing.what, What::Data))?;
        let data = self.thing(data)?.key;
        let key: Key = self.key(page)?;
        let (mut line, name, is_from_data) = (self.line(key)?, self.word()?, self.bytes.flag()?);
        line.names_element = false;
        line.name = Text::clone(&name);
        let (one, other) = if is_from_data { (data, on) } else { (on, data) };
        (line.from, line.to) = (Some(one), Some(other));
        let half = DataFlow { common: words::plain(key), data, is_half: true };
        self.node(from)?.outputs.push(half.clone());
        self.node(to)?.inputs.push(half);
        self.trace(page, line)
    }
}
