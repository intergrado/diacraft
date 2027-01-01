//! What a package holds, in the order that lets each part find the ids it names: first the lists others refer to, then the pools, then what is drawn.

use std::ops::RangeFrom;

use super::front::{Front, SetKind};
use super::given::{GivenPage, GivenSet};
use super::graphics::number;
use super::ids::{Home, Named};
use super::part::Part;
use super::version::Version;
use crate::error::Error;
use crate::limits::{MAX_PROCESSES, MAX_SETS};
use crate::notes::{case, class, xpdl_class};
use crate::raw::RawProcess;

/// Whether the steps of an ad hoc sub-process are taken one after another.
const ORDERINGS: [(&str, bool); 2] = [("Parallel", false), ("Sequential", true)];

impl<'a> Front<'a> {
    /// Reads `package`, written in `version`.
    pub(super) fn read(package: &Part<'a>, version: Version) -> Result<Front<'a>, Error> {
        let mut front = Front::new(version);
        front.header(package, version);
        front.pages(package);
        front.participants(package);
        front.global_activities(package);
        front.processes(package)?;
        front.stores(package)?;
        front.pools(package)?;
        front.contents(package)?;
        front.follow();
        front.check_nesting()?;
        Ok(front)
    }

    /// Reads which version the header names, and the units of the places.
    fn header(&mut self, package: &Part<'a>, version: Version) {
        let header = package.part("PackageHeader");
        let named = header.and_then(|header| header.part("XPDLVersion")).map(|said| said.el.text());
        let named = named.as_deref().map(str::trim).filter(|named| !named.is_empty() && *named != version.number());
        let said = match named {
            Some(named) => format!("{}, header {}", version.number(), named.chars().take(40).collect::<String>()),
            None => version.number().to_owned(),
        };
        self.raw.notes.add(xpdl_class::VERSION_READ, &said);
        if let Some(layout) = header.and_then(|header| header.part("LayoutInfo")) {
            self.given.per_millimeter = number(layout, "PixelsPerMillimeter");
        }
    }

    fn pages(&mut self, package: &Part<'a>) {
        for part in package.listed("Pages", "Page") {
            let id = self.own(part, Named::Page, Home::default(), self.given.pages.len());
            let name = self.text(part, "Name", id);
            self.given.pages.push(GivenPage { id, name });
        }
    }

    /// Reads the names of the participants, those of the package and those of its processes.
    fn participants(&mut self, package: &Part<'a>) {
        let of_processes = package.listed("WorkflowProcesses", "WorkflowProcess").zip(0..).map(|(process, at)| (process, Some(at)));
        for (holder, process) in [(package, None)].into_iter().chain(of_processes) {
            for part in holder.listed("Participants", "Participant") {
                let id = self.own(part, Named::Participant, Home { process, set: None }, self.people.len());
                let name = self.text(part, "Name", id);
                self.people.push(name);
            }
        }
    }

    /// Reads the processes and the sets of steps in each, without what they hold.
    fn processes(&mut self, package: &Part<'a>) -> Result<(), Error> {
        for part in package.listed("WorkflowProcesses", "WorkflowProcess") {
            let at = self.raw.processes.len();
            if at >= MAX_PROCESSES {
                return Err(Error::too_large(format!("the file has more than {MAX_PROCESSES} processes")));
            }
            let id = self.own(part, Named::Process, Home::default(), at);
            let name = self.text(part, "Name", id);
            let documentation = self.documentation(part, id);
            self.raw.processes.push(RawProcess { id, name, documentation, lanes: Vec::new(), is_public: None, settings: Vec::new() });
            for set in part.listed("ActivitySets", "ActivitySet") {
                self.set(set, at)?;
            }
        }
        Ok(())
    }

    fn set(&mut self, part: &Part<'a>, process: usize) -> Result<(), Error> {
        let at = self.given.sets.len();
        if at >= MAX_SETS {
            return Err(Error::too_large(format!("the file has more than {MAX_SETS} activity sets")));
        }
        let id = self.own(part, Named::Set, Home { process: Some(process), set: None }, at);
        if !self.documentation(part, id).is_empty() {
            self.raw.notes.add(class::NOT_CARRIED, &case(id, "Documentation"));
        }
        let in_sequence = self.choose(part, "AdHocOrdering", &ORDERINGS).unwrap_or(false);
        self.kinds.push(SetKind { ad_hoc: part.flag("AdHoc", false).then_some(in_sequence), is_event: part.flag("TriggeredByEvent", false) });
        self.given.sets.push(GivenSet { id, nodes: Vec::new() });
        Ok(())
    }

    /// Reads what is drawn, in the order of the file.
    fn contents(&mut self, package: &Part<'a>) -> Result<(), Error> {
        let (mut processes, mut sets) = (0_usize.., 0_usize..);
        for part in &package.parts {
            match part.name() {
                "WorkflowProcesses" => {
                    for process in part.all("WorkflowProcess") {
                        let home = Home { process: processes.next(), set: None };
                        self.list(process, home, &mut sets)?;
                    }
                }
                "MessageFlows" => part.all("MessageFlow").try_for_each(|flow| self.message_flow(flow))?,
                _ => self.items(part, Home::default())?,
            }
        }
        Ok(())
    }

    /// Reads what the process or the set `part` holds, which is what stands in `home`. `sets` counts the sets of the file.
    fn list(&mut self, part: &Part<'a>, home: Home, sets: &mut RangeFrom<usize>) -> Result<(), Error> {
        for list in &part.parts {
            match list.name() {
                "ActivitySets" if home.set.is_none() => {
                    for set in list.all("ActivitySet") {
                        self.list(set, Home { set: sets.next(), ..home }, sets)?;
                    }
                }
                "Activities" => list.all("Activity").try_for_each(|step| self.step(step, home))?,
                "Transitions" => list.all("Transition").try_for_each(|flow| self.transition(flow, home))?,
                "DataObjects" => list.all("DataObject").try_for_each(|data| self.data(data, home))?,
                "DataStoreReferences" => list.all("DataStoreReference").try_for_each(|store| self.store_reference(store, home))?,
                "DataInputOutputs" => {
                    let mut data = list.parts.iter().filter(|part| matches!(part.name(), "DataInput" | "DataOutput"));
                    data.try_for_each(|data| self.data(data, home))?;
                }
                "DataAssociations" => list.all("DataAssociation").try_for_each(|flow| self.data_association(flow, home))?,
                _ => self.items(list, home)?,
            }
        }
        Ok(())
    }

    /// Reads a list that the package, a process and a set may all hold.
    fn items(&mut self, list: &Part<'a>, home: Home) -> Result<(), Error> {
        match list.name() {
            "Artifacts" => list.all("Artifact").try_for_each(|artifact| self.artifact(artifact, home)),
            "Associations" => list.all("Association").try_for_each(|flow| self.association(flow, home)),
            _ => Ok(()),
        }
    }
}
