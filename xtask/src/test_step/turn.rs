//! Which compiler may run beside others: the biggest compiles have the machine to themselves.

use std::ffi::OsString;

/// The compiles that run alone, as (package, crate name, whether it is the test program or the library itself): the biggest, measured.
/// Each takes several GB, and two of them at once pass the memory of the gate's runner.
pub const ALONE: [(&str, &str, bool); 6] = [
    ("diacraft-engine", "it", true),
    ("diacraft-engine", "diacraft_engine", true),
    ("diacraft-engine", "diacraft_engine", false),
    ("diacraft-ui-egui", "it", true),
    ("diacraft-ui-egui", "diacraft_ui_egui", true),
    ("diacraft-ui-egui", "diacraft_ui_egui", false),
];

/// What a compile may share the machine with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    /// No other compiler runs beside it.
    Alone,
    /// Others run beside it, though never one that runs alone.
    Together,
}

/// The turn of the compiler call with these arguments for the package `package` (cargo's `CARGO_PKG_NAME`). `None` for a call that
/// compiles no crate, such as `-vV`: it takes no turn.
pub fn turn_of(package: &str, args: &[OsString]) -> Option<Turn> {
    let name = args.iter().position(|arg| arg == "--crate-name").and_then(|at| args.get(at.checked_add(1)?))?;
    let tests = args.iter().any(|arg| arg == "--test");
    let big = ALONE.iter().any(|&(of, crate_name, test)| of == package && name == crate_name && test == tests);
    Some(if big { Turn::Alone } else { Turn::Together })
}
