//! What a job of the recovery copies answers: one of the worker's thread, or one that the page's store was asked for.

use std::fs::File;
use std::path::PathBuf;

use diacraft_engine::recovery::{Recovered, Version};

use super::NotWritten;
use super::store::{Record, Slot};

/// What a job of the recovery copies answers.
pub(super) enum Finished {
    /// A job that found nothing to work on: its copy's folder was not handed to it.
    Nothing,
    Scan(Result<Vec<Record>, String>),
    /// A copy was written, or was not, for the reason in words.
    Write {
        slot: Slot,
        version: Version,
        result: Result<(), NotWritten>,
    },
    /// The drawing or the stencil of a copy, read and locked: boxed, as it holds a whole model. `gone`: the read failed because the copy was no longer there.
    Read {
        record: Record,
        result: Box<Result<(File, Recovered), String>>,
        gone: bool,
    },
    /// The bytes of a copy of the page's store, still to be opened.
    PageRead {
        record: Record,
        result: Result<Vec<u8>, String>,
    },
    Discard {
        path: PathBuf,
        result: Result<(), String>,
    },
    /// The kept versions were taken away, or one was not, for the reason in words.
    KeptRemoved(Result<(), String>),
}
