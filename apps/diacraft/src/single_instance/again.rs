//! Starts the program for the files its window had taken and not opened when it ended.

use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Starts this program once for each of `files`. The first start opens a window, and the others find it.
pub(super) fn start_for(files: &[PathBuf]) {
    if !files.is_empty() {
        start_each(files, std::env::current_exe(), |command| command.spawn().map(drop));
    }
}

/// Gives `launch` a command for each of `files` that starts `program` on it. What cannot be started is in the log.
fn start_each(files: &[PathBuf], program: std::io::Result<PathBuf>, mut launch: impl FnMut(&mut Command) -> std::io::Result<()>) {
    let program = match program {
        Ok(program) => program,
        Err(e) => {
            log::error!("{} files that waited for this window were not opened: the program cannot be found: {e}", files.len());
            return;
        }
    };
    for file in files {
        let mut command = Command::new(&program);
        // After the two dashes a name that begins with one is a file's.
        command.arg("--").arg(file).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        match launch(&mut command) {
            Ok(()) => log::info!("a file that waited for this window opens in a new one"),
            Err(e) => log::error!("a file that waited for this window was not opened: {e}"),
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft/src/single_instance/again/tests.rs"]
mod tests;
