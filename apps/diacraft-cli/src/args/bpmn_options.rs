//! The choices of an export to a BPMN process model: what it leaves out and whether it replaces a fuller file.

use clap::ArgMatches;

use super::{Format, flag};

/// What `--no-simulation`, `--no-details` and `--drop-unread` asked of a `.bpmn` file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BpmnOptions {
    /// `--no-simulation`: the simulation is left out.
    pub no_simulation: bool,
    /// `--no-details`: the Shape Data is left out.
    pub no_details: bool,
    /// `--drop-unread`: a fuller file of the same model is replaced all the same.
    pub drop_unread: bool,
}

impl BpmnOptions {
    /// The choices that `sub` was given.
    pub(super) fn read(sub: &ArgMatches) -> Result<BpmnOptions, String> {
        let (no_simulation, no_details) = (flag(sub, "no-simulation")?, flag(sub, "no-details")?);
        Ok(BpmnOptions { no_simulation, no_details, drop_unread: flag(sub, "drop-unread")? })
    }

    /// `format` with these choices when it is a process model, and the refusal of a choice made for another type.
    pub(super) fn put_on(self, format: Format) -> Result<Format, String> {
        if matches!(format, Format::Bpmn(_)) {
            return Ok(Format::Bpmn(self));
        }
        let given = [("--no-simulation", self.no_simulation), ("--no-details", self.no_details), ("--drop-unread", self.drop_unread)];
        match given.into_iter().find(|(_, given)| *given) {
            Some((option, _)) => Err(format!("{option} is for a .bpmn file")),
            None => Ok(format),
        }
    }
}
