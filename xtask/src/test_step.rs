//! The gate's `test` step: the workspace's unit and integration tests under cargo-nextest, built on a small machine with the biggest
//! compilers one at a time.

pub mod compiler_gate;
pub mod jobserver;
pub mod turn;

pub use compiler_gate::{CompilerGate, SMALL_MACHINE_ENV};
pub use jobserver::Jobserver;
pub use turn::{ALONE, Turn, turn_of};

use std::process::Command;

use crate::{cargo, has_cargo_tool, require_nextest, run};

/// The targets the tests are in: examples are left out, clippy still checks those.
const TARGETS: [&str; 3] = ["--lib", "--bins", "--tests"];

/// Runs the workspace's tests. nextest runs each test in its own process, in parallel across all test binaries.
pub fn run_tests() -> Result<(), String> {
    require_nextest(has_cargo_tool("nextest"), || {
        let gate = CompilerGate::of_this_machine()?;
        run(test_command(gate.as_ref()), "cargo nextest run --workspace --lib --bins --tests")
    })
}

/// The command of the step. A small machine passes its `gate`, and cargo then starts every compiler through it; with none the command
/// is the same as on a developer's machine, which loses no time.
pub fn test_command(gate: Option<&CompilerGate>) -> Command {
    let mut command = cargo();
    command.args(["nextest", "run", "--workspace"]).args(TARGETS);
    if let Some(gate) = gate {
        gate.set_on(&mut command);
    }
    command
}
