//! The hand that draws a finished BPMN process on its page: one command after the other, each the one a person's own work runs.

use diacraft_doc::check_given_page_name;
use diacraft_i18n::Lang;
use serde_json::{Value, json};

use super::super::catalogue::{POOL_LEFT, POOL_SEED, POOL_WIDTH};
use super::super::variants::id_of;
use super::super::words;
use super::{ElementRow, End, FlowRow, PoolRow};
use crate::Session;
use crate::error::{Result, internal};
use crate::stencil::find_master;

/// The stencil of every master of the processes.
const STENCIL: &str = "bpmn";

/// Where a flow is dropped before its ends are glued: under every pool, where it lies in no lane. Glued, it is a member of what holds both its shapes.
const CLEAR_OF_POOLS: (f64, f64) = (5.5, 0.6);

/// A process being drawn on the page `page` of the drawing `session` holds. Every place of a table is moved by `shift`, right and up, and every text of the template `id` is looked up in `lang`.
pub(super) struct Drafting<'s> {
    cmd: &'s str,
    session: &'s mut Session,
    page: u32,
    shift: (f64, f64),
    id: &'static str,
    lang: Lang,
}

impl<'s> Drafting<'s> {
    pub(super) fn new(cmd: &'s str, session: &'s mut Session, page: u32, shift: (f64, f64), id: &'static str, lang: Lang) -> Drafting<'s> {
        Drafting { cmd, session, page, shift, id, lang }
    }

    /// `text` of the template as the drawing says it.
    pub(super) fn words<'t>(&self, text: &'t str) -> &'t str {
        words::content(self.lang, self.id, text)
    }

    /// Runs `command` on the page.
    fn run(&mut self, command: &str, mut params: Value) -> Result<Value> {
        params["page"] = json!(self.page);
        self.session.execute(command, &params)
    }

    /// Drops the master `master` with its middle at the place `at` of a table. → the `ID` of the shape made.
    fn drop_at(&mut self, master: &str, at: (f64, f64)) -> Result<u64> {
        let (x, y) = (at.0 + self.shift.0, at.1 + self.shift.1);
        let dropped = self.run("shape.drop", json!({"master": master, "stencil": STENCIL, "x": x, "y": y}))?;
        id_of(self.cmd, &dropped, "id")
    }

    fn set_text(&mut self, id: u64, text: &str) -> Result<()> {
        self.run("shape.set_text", json!({"id": id, "text": text})).map(drop)
    }

    fn set_title(&mut self, id: u64, title: &str) -> Result<()> {
        self.run("shape.alt_text", json!({"id": id, "title": title})).map(drop)
    }

    /// The pool `row`: the Pool master dropped with its top left corner in place, made as long as every pool is and given its lanes. → the `ID` of its frame.
    pub(super) fn pool(&mut self, row: &PoolRow) -> Result<u64> {
        let master = find_master(POOL_SEED).ok_or_else(|| internal(self.cmd, "the Pool master is missing"))?;
        let top = row.lanes.iter().fold(row.bottom, |top, (_, thickness)| top + thickness);
        let frame = self.drop_at(master.id, (POOL_LEFT + master.width / 2.0, top - master.height / 2.0))?;
        let (list, first, strip) = self.parts_of(frame)?;
        self.run("swimlane.resize", json!({"id": frame, "length": POOL_WIDTH - strip}))?;
        let mut lanes = vec![first];
        // Every lane is there before one is made thicker, so that the pool never reaches past the page and makes it grow.
        for (label, _) in row.lanes.iter().skip(1) {
            let added = self.run("swimlane.insert", json!({"lane": lanes.last(), "where": "after", "label": self.words(label)}))?;
            lanes.push(id_of(self.cmd, &added, "id")?);
        }
        for (lane, (_, thickness)) in lanes.iter().zip(row.lanes) {
            self.run("swimlane.resize", json!({"id": lane, "size": thickness}))?;
            self.set_title(*lane, "Lane")?;
        }
        self.set_text(frame, self.words(row.name))?;
        self.set_text(first, self.words(row.lanes.first().map_or("", |(label, _)| *label)))?;
        self.set_title(frame, "Pool")?;
        self.set_title(list, "Lanes")?;
        Ok(frame)
    }

    /// The `ID`s of the list of lanes and of the one lane of the new pool whose frame is `frame`, and how wide the strip of the pool's name is, left of the lane.
    fn parts_of(&mut self, frame: u64) -> Result<(u64, u64, f64)> {
        let info = self.run("swimlane.info", json!({}))?;
        let structures = info.get("structures").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
        let made = structures
            .iter()
            .find(|structure| structure.get("frame").and_then(Value::as_u64) == Some(frame))
            .ok_or_else(|| internal(self.cmd, "the pool made is no structure of lanes"))?;
        let lane = made.pointer("/lanes/0").ok_or_else(|| internal(self.cmd, "the pool made has no lane"))?;
        let left = |part: &Value| {
            let edge = part.pointer("/rect/0").and_then(Value::as_f64);
            edge.ok_or_else(|| internal(self.cmd, "a part of the pool made has no box"))
        };
        Ok((id_of(self.cmd, made, "lane_list")?, id_of(self.cmd, lane, "id")?, left(lane)? - left(made)?))
    }

    /// The element `row`, a member of the lane it is dropped in. → its `ID`.
    pub(super) fn element(&mut self, row: &ElementRow) -> Result<u64> {
        let id = self.drop_at(row.master, row.at)?;
        if let Some((width, height)) = row.size {
            self.run("shape.size", json!({"ids": [id], "width": width, "height": height}))?;
        }
        for (field, value) in row.data {
            self.run("shapedata.set", json!({"id": id, "row": field, "value": value}))?;
        }
        if !row.text.is_empty() {
            self.set_text(id, self.words(row.text))?;
        }
        self.set_title(id, row.title)?;
        Ok(id)
    }

    /// Attaches the event `id` where it stands to the side `edge` of the element number `on` of the table, from 1.
    pub(super) fn attach(&mut self, id: u64, (on, edge): (usize, &str), elements: &[u64]) -> Result<()> {
        let on = on.checked_sub(1).and_then(|at| elements.get(at)).ok_or_else(|| internal(self.cmd, "an event of the process names no task"))?;
        self.run("container.attach_edge", json!({"id": id, "container": on, "edge": edge})).map(drop)
    }

    /// The flow `row`, both its ends glued to the points it names. `pools` and `elements` are the `ID`s of the shapes made of the two tables, in their order. Its path is the router's.
    pub(super) fn flow(&mut self, row: &FlowRow, pools: &[u64], elements: &[u64]) -> Result<()> {
        let id = self.drop_at(row.master, CLEAR_OF_POOLS)?;
        for (end, to) in [("begin", row.from), ("end", row.to)] {
            let (shape, point) = match to {
                End::Pool(at, point) => (pools.get(at), point),
                End::Element(number, point) => (number.checked_sub(1).and_then(|at| elements.get(at)), point),
            };
            let shape = shape.ok_or_else(|| internal(self.cmd, "a flow of the process names no shape"))?;
            self.run("connector.reconnect", json!({"id": id, "end": end, "target": {"id": shape, "point": point}}))?;
        }
        if row.text.is_empty() { Ok(()) } else { self.set_text(id, self.words(row.text)) }
    }

    /// Names the page `name`, when it is a name a page can be given: one that is not stays as the template made it.
    pub(super) fn name_page(&mut self, name: &str) -> Result<()> {
        if check_given_page_name(name).is_err() {
            return Ok(());
        }
        self.session.execute("page.rename", &json!({"id": self.page, "name": name})).map(drop)
    }

    /// Gives the page its alternative text.
    pub(super) fn describe_page(&mut self, title: &str, description: &str) -> Result<()> {
        self.run("page.alt_text", json!({"title": title, "description": description})).map(drop)
    }
}
