//! A process, the sub-processes in it and its lanes.

use diacraft_container::xml::El;

use super::{Documentation, Reader};
use crate::error::Error;
use crate::limits::{MAX_LANE_SET_DEPTH, MAX_SUB_PROCESS_DEPTH};
use crate::model::{Condition, Of};
use crate::notes::class;
use crate::raw::{Inside, Owner, RawLane, RawProcess, Sort};

impl<'a> Reader<'a> {
    pub(super) fn process(&mut self, el: &'a El) -> Result<(), Error> {
        let at = self.raw.processes.len();
        let id = self.own(el, Owner::Process(at));
        let own = self.foreign(el, id)?;
        self.keep_page_rows(id, own.page_rows);
        let settings = self.kept(el, Of::Process, id)?.into_iter().collect();
        let name = self.words(el, "name", id);
        let is_public = match el.attr("processType").map(str::trim) {
            Some("Public") => Some(true),
            Some("Private") => Some(false),
            _ => None,
        };
        self.raw.processes.push(RawProcess { id, name, documentation: "".into(), lanes: Vec::new(), is_public, settings });
        let inside = Inside { process: Some(at), ..Inside::default() };
        let mut documentation = Documentation::new();
        let mut has_lanes = false;
        self.parts(el, |reader, child| {
            match child.local() {
                "laneSet" if !has_lanes => {
                    has_lanes = true;
                    let place = reader.kept(child, Of::Lanes, id)?;
                    let first = reader.raw.lanes.len();
                    reader.lane_set(child, at, 1)?;
                    let lanes = (first..reader.raw.lanes.len()).collect();
                    if let Some(process) = reader.raw.processes.get_mut(at) {
                        process.lanes = lanes;
                        process.settings.extend(place);
                    }
                }
                "laneSet" => reader.spare_lanes(child, id),
                "ioSpecification" => reader.process_data(child, inside)?,
                _ => {
                    if !reader.flow_element(child, inside)? {
                        reader.other("process", child, &mut documentation);
                    }
                }
            }
            Ok(())
        })?;
        let documentation = self.finish(documentation.gathered, id);
        if let Some(process) = self.raw.processes.get_mut(at) {
            process.documentation = documentation;
        }
        Ok(())
    }

    /// Reads an element a process or a sub-process holds. → whether `el` was one.
    fn flow_element(&mut self, el: &'a El, inside: Inside) -> Result<bool, Error> {
        if el.local() == "sequenceFlow" {
            self.flow(el, Sort::Sequence(Condition::None), inside)?;
            return Ok(true);
        }
        Ok(self.step(el, inside)? || self.artifact(el, inside)?)
    }

    /// Reads an element of the sub-process at `at`, whose content is `within` it. → whether `el` was one.
    pub(super) fn process_part(&mut self, el: &'a El, within: Inside, at: usize) -> Result<bool, Error> {
        if el.local() == "laneSet" {
            // A sub-process is no pool: its lanes have no place.
            self.spare_lanes(el, self.id_of(at));
            return Ok(true);
        }
        if within.depth > MAX_SUB_PROCESS_DEPTH {
            return Err(Error::too_large(format!("sub-processes are nested more than {MAX_SUB_PROCESS_DEPTH} levels deep")));
        }
        self.flow_element(el, within)
    }

    /// Counts a lane set that no pool takes, of the process or sub-process called `id`. What names its lanes is not told again.
    fn spare_lanes(&mut self, el: &'a El, id: &str) {
        self.raw.notes.add(class::LANE_SETS_EXTRA, id);
        self.drop_ids(el);
    }

    fn drop_ids(&mut self, el: &'a El) {
        self.own(el, Owner::Dropped);
        for child in el.elements().filter(|child| ["lane", "childLaneSet"].contains(&child.local())) {
            self.drop_ids(child);
        }
    }

    /// Reads the lanes of a set at `depth`, the innermost ones alone: DiaCraft's pool has one level of them.
    fn lane_set(&mut self, el: &'a El, process: usize, depth: usize) -> Result<(), Error> {
        if depth > MAX_LANE_SET_DEPTH {
            return Err(Error::too_large(format!("lanes are nested more than {MAX_LANE_SET_DEPTH} levels deep")));
        }
        self.own(el, Owner::Other);
        if depth > 1 {
            self.pass_over(el, "laneSet")?;
        }
        let mut documentation = Documentation::new();
        self.parts(el, |reader, child| {
            if child.local() == "lane" {
                return reader.lane(child, process, depth);
            }
            reader.other("laneSet", child, &mut documentation);
            Ok(())
        })
    }

    /// Whether `lane` holds lanes of its own. One that holds an empty lane set does not.
    fn holds_lanes(&mut self, lane: &'a El) -> Result<bool, Error> {
        let mut holds = false;
        self.parts(lane, |reader, child| {
            if child.local() == "childLaneSet" && !holds {
                reader.parts(child, |_, inner| {
                    holds |= inner.local() == "lane";
                    Ok(())
                })?;
            }
            Ok(())
        })?;
        Ok(holds)
    }

    fn lane(&mut self, el: &'a El, process: usize, depth: usize) -> Result<(), Error> {
        let is_outer = self.holds_lanes(el)?;
        let id = self.own(el, if is_outer { Owner::Dropped } else { Owner::Lane(self.raw.lanes.len()) });
        let rows = self.foreign(el, id)?.rows;
        // A lane of lanes has no figure, so nothing holds what stands on it.
        let settings = if is_outer { None } else { self.kept(el, Of::Element, id)? };
        if is_outer {
            self.pass_over(el, "lane")?;
        }
        let name = self.words(el, "name", id);
        if is_outer {
            self.raw.notes.add(class::LANE_NESTING_FLATTENED, if name.trim().is_empty() { id } else { &name });
        }
        let mut members = Vec::new();
        let mut documentation = Documentation::new();
        self.parts(el, |reader, child| {
            match child.local() {
                "flowNodeRef" => {
                    let member = reader.text_reference(child, "flowNodeRef");
                    members.push(member);
                }
                "childLaneSet" if is_outer => reader.lane_set(child, process, depth.saturating_add(1))?,
                "childLaneSet" => {
                    reader.own(child, Owner::Other);
                }
                _ => reader.other("lane", child, &mut documentation),
            }
            Ok(())
        })?;
        if is_outer {
            self.unplaced(documentation, id);
        } else {
            let documentation = self.finish(documentation.gathered, id);
            let settings = settings.into_iter().collect();
            self.raw.lanes.push(RawLane { id, name, documentation, rows, process, members, is_left_out: false, settings });
        }
        Ok(())
    }
}
