//! The pools of a package and what each shows.

use std::collections::HashSet;
use std::sync::Arc;

use super::front::Front;
use super::given::{Given, GivenPool};
use super::ids::{Home, Named};
use super::part::Part;
use crate::error::Error;
use crate::notes::class;
use crate::raw::{Owner, Participant, Raw, RawProcess, Ref};

/// How a pool's lanes stand: whether it is upright.
const ORIENTATIONS: [(&str, bool); 2] = [("HORIZONTAL", false), ("VERTICAL", true)];

impl<'a> Front<'a> {
    pub(super) fn pools(&mut self, package: &Part<'a>) -> Result<(), Error> {
        let mut shown = HashSet::new();
        for part in package.listed("Pools", "Pool") {
            self.pool(part, &mut shown)?;
        }
        Ok(())
    }

    /// Reads a pool with its lanes. `shown` are the processes that a pool before it shows.
    fn pool(&mut self, part: &Part<'a>, shown: &mut HashSet<usize>) -> Result<(), Error> {
        let at = self.raw.participants.len();
        let id = self.own(part, Named::Pool, Home::default(), at);
        let process = self.shown_process(part, id, shown);
        let name = self.pool_name(part, id, process.or_else(|| self.ids.anywhere(Named::Process, part.word("Process")?)));
        let documentation = self.documentation(part, id);
        let is_vertical = self.choose(part, "Orientation", &ORIENTATIONS).unwrap_or(false);
        let entries = self.node_entries(part, id, false);
        self.given.pools.push(GivenPool { process, is_vertical, lanes: Vec::new(), entries });
        self.raw.participants.push(Participant {
            id,
            name,
            documentation,
            rows: Arc::default(),
            process: None,
            many: part.flag("MultiInstance", false),
            is_vertical,
            is_left_out: false,
            settings: Vec::new(),
        });
        let lanes = self.lanes(part, at, process)?;
        // The lanes of a pool are those of its process. A pool with lanes and no process of its own gets one that holds nothing else.
        let holder = match process {
            None if !lanes.is_empty() => {
                let nothing: Arc<str> = Arc::from("");
                self.raw.processes.push(RawProcess {
                    id: "",
                    name: Arc::clone(&nothing),
                    documentation: nothing,
                    lanes: Vec::new(),
                    is_public: None,
                    settings: Vec::new(),
                });
                self.raw.processes.len().checked_sub(1)
            }
            process => process,
        };
        if let Some(holder) = holder {
            for lane in &lanes {
                if let Some(lane) = self.raw.lanes.get_mut(*lane) {
                    lane.process = holder;
                }
            }
            if let Some(process) = self.raw.processes.get_mut(holder) {
                process.lanes = lanes;
            }
        }
        if let Some(one) = self.raw.participants.get_mut(at) {
            one.process = holder.map(|process| Ref { id: None, found: Some(Owner::Process(process)), attribute: "Process" });
        }
        if !part.flag("BoundaryVisible", true) {
            drop_frame(&mut self.raw, &self.given, at);
        }
        Ok(())
    }

    /// The process the pool `part`, called `id`, shows. A process is shown by the first pool that names it.
    fn shown_process(&mut self, part: &Part<'a>, id: &str, shown: &mut HashSet<usize>) -> Option<usize> {
        let named = part.word("Process")?;
        let Some(process) = self.ids.anywhere(Named::Process, named) else {
            self.unresolved(id, "Process");
            return None;
        };
        if !shown.insert(process) {
            self.raw.notes.add(class::DEPICTED_TWICE, named);
            return None;
        }
        Some(process)
    }

    /// The name of a pool: its own, else that of its participant, else that of the process it names.
    fn pool_name(&mut self, part: &Part<'a>, id: &str, process: Option<usize>) -> Arc<str> {
        let own = self.text(part, "Name", id);
        let participant = part.word("Participant").map(|named| self.ids.anywhere(Named::Participant, named));
        if participant == Some(None) {
            self.unresolved(id, "Participant");
        }
        if !own.trim().is_empty() {
            return own;
        }
        let person = participant.flatten().and_then(|at| self.people.get(at)).filter(|name| !name.trim().is_empty());
        let process = process.and_then(|at| self.raw.processes.get(at)).map(|process| &process.name);
        person.or(process).map_or(own, Arc::clone)
    }
}

/// Takes away the frame of the pool at `pool`, which the file asks for none of: unless it has two lanes or more, or one with a name, neither it nor its lane is drawn, and its steps are.
pub(super) fn drop_frame(raw: &mut Raw<'_>, given: &Given<'_>, pool: usize) {
    let lanes = given.pools.get(pool).map_or(&[][..], |pool| pool.lanes.as_slice());
    let drawn: Vec<usize> = lanes.iter().filter_map(|lane| given.lanes.get(*lane)?.drawn).collect();
    let has_name = drawn.iter().any(|lane| raw.lanes.get(*lane).is_some_and(|lane| !lane.name.trim().is_empty()));
    if lanes.len() > 1 || has_name {
        return;
    }
    let Some(one) = raw.participants.get_mut(pool) else { return };
    one.is_left_out = true;
    if let Some(Owner::Process(process)) = one.process.and_then(|process| process.found)
        && let Some(process) = raw.processes.get_mut(process)
    {
        process.lanes = Vec::new();
    }
    for lane in drawn {
        if let Some(lane) = raw.lanes.get_mut(lane) {
            lane.is_left_out = true;
        }
    }
}
