//! Cargo's jobserver as a compiler wrapper sees it: a pipe with a byte for every compiler that may still start, and for every thread one
//! may still take.

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};

/// The two ends of the pipe cargo names in `CARGO_MAKEFLAGS`.
#[derive(Debug)]
pub struct Jobserver {
    read: File,
    write: File,
}

impl Jobserver {
    /// The jobserver that `flags`, the value of `CARGO_MAKEFLAGS`, names: `--jobserver-auth=R,W`, the descriptors cargo hands down,
    /// or `--jobserver-auth=fifo:PATH`. `None` when none is named, it cannot be opened or what is there is no pipe.
    pub fn named(flags: &str) -> Option<Self> {
        let auth = flags.split_whitespace().rev().find_map(|flag| flag.strip_prefix("--jobserver-auth="))?;
        if let Some(path) = auth.strip_prefix("fifo:") {
            // Opened for both at once: a fifo opened for one end waits for the other.
            let read = OpenOptions::new().read(true).write(true).open(path).ok()?;
            let write = read.try_clone().ok()?;
            return is_pipe(&read).then_some(Jobserver { read, write });
        }
        let (read, write) = auth.split_once(',')?;
        // A descriptor handed down is opened again by its name in /proc, which needs no unsafe code. Make writes -2 for no jobserver.
        let path = |number: &str| number.parse::<u32>().ok().map(|number| format!("/proc/self/fd/{number}"));
        let read = File::open(path(read)?).ok()?;
        let write = OpenOptions::new().write(true).open(path(write)?).ok()?;
        (is_pipe(&read) && is_pipe(&write)).then_some(Jobserver { read, write })
    }

    /// Puts this process's token into the pipe, so that cargo may start another compiler while this one waits.
    pub fn give(&self) -> std::io::Result<()> {
        (&self.write).write_all(b"|")
    }

    /// Takes a token out of the pipe, waiting until there is one.
    pub fn take(&self) -> std::io::Result<()> {
        (&self.read).read_exact(&mut [0])
    }
}

/// Whether `file` is a pipe: a number that names something else, after a parent that did not hand its pipe down, is never written to.
#[cfg(unix)]
fn is_pipe(file: &File) -> bool {
    use std::os::unix::fs::FileTypeExt;
    file.metadata().is_ok_and(|meta| meta.file_type().is_fifo())
}

/// Elsewhere cargo names no pipe.
#[cfg(not(unix))]
fn is_pipe(_file: &File) -> bool {
    false
}
