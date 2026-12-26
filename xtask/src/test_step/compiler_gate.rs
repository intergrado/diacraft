//! The wrapper cargo starts every compiler through (`RUSTC_WRAPPER`): it waits for the compiler's turn and then runs it.
//!
//! The turn is a lock on one file: a compiler that runs alone takes it exclusively, every other shares it, and the kernel lets go when
//! the wrapper ends. Cargo cannot do this itself: a build of chosen packages (`-p`) resolves other features than the build of the
//! workspace and compiles every crate again, so the biggest programs cannot be built ahead on their own. A wrapper that waits gives
//! its job token back to cargo's [`Jobserver`], so that the compiler that runs has every thread.

use std::ffi::{OsStr, OsString};
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use super::jobserver::Jobserver;
use super::turn::{Turn, turn_of};

/// The switch `ci.yml` sets for its runner: with `1`, the tests are built through the gate.
pub const SMALL_MACHINE_ENV: &str = "DIACRAFT_SMALL_MACHINE";
/// This program's own file on Linux, whatever has been written over its path since it started.
const OWN_PROGRAM: &str = "/proc/self/exe";
/// The program's file name as a wrapper: a copy of xtask under this name is the wrapper, and nothing else is.
const NAME: &str = "xtask-compiler-gate";
/// Set for the compiler a turn was taken for: a compiler it starts itself takes none, and so never waits for its own parent.
const HELD_ENV: &str = "DIACRAFT_COMPILER_GATE_HELD";

/// A copy of xtask that cargo runs in place of the compiler.
#[derive(Debug, Clone)]
pub struct CompilerGate {
    program: PathBuf,
}

impl CompilerGate {
    /// The gate this process is, when it was started under the gate's name.
    pub fn running() -> Option<Self> {
        let program = std::env::current_exe().ok()?;
        (program.file_stem()? == NAME).then_some(CompilerGate { program })
    }

    /// Whether a value of [`SMALL_MACHINE_ENV`] switches the gate on.
    pub fn switched_on(value: Option<&OsStr>) -> bool {
        value.is_some_and(|value| value == "1")
    }

    /// The gate of this machine: none on a machine with memory enough, so that it loses no time.
    pub fn of_this_machine() -> Result<Option<Self>, String> {
        if !Self::switched_on(std::env::var_os(SMALL_MACHINE_ENV).as_deref()) {
            return Ok(None);
        }
        Self::install().map(Some)
    }

    /// Copies the running xtask beside itself under the gate's name. A copy, because the build that the gate serves writes xtask anew,
    /// and an earlier step's build may have done so already.
    pub fn install() -> Result<Self, String> {
        let path = std::env::current_exe().map_err(|e| format!("compiler gate: where xtask is: {e}"))?;
        let own = Path::new(OWN_PROGRAM);
        Self::copy_of(if own.exists() { own } else { &path }, path.parent().unwrap_or(Path::new(".")))
    }

    /// A copy of `xtask` in the folder `into`, under the gate's name.
    pub fn copy_of(xtask: &Path, into: &Path) -> Result<Self, String> {
        let program = into.join(NAME).with_extension(std::env::consts::EXE_EXTENSION);
        match std::fs::remove_file(&program) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("compiler gate: {}: {e}", program.display())),
            _ => {}
        }
        std::fs::copy(xtask, &program).map_err(|e| format!("compiler gate: copying to {}: {e}", program.display()))?;
        Ok(CompilerGate { program })
    }

    /// The wrapper's program.
    pub fn program(&self) -> &Path {
        &self.program
    }

    /// The file whose lock the turns are.
    pub fn lock_path(&self) -> PathBuf {
        self.program.with_extension("lock")
    }

    /// Makes cargo, run by `command`, start every compiler through this gate.
    pub fn set_on(&self, command: &mut Command) {
        command.env("RUSTC_WRAPPER", &self.program);
    }

    /// Runs as the wrapper: `call` is the compiler's path and its arguments, `package` the package cargo compiles.
    pub fn compile(&self, package: &str, call: &[OsString]) -> ExitCode {
        match self.compile_in_turn(package, call) {
            Ok(code) => code,
            Err(error) => {
                eprintln!("compiler gate: {error}");
                ExitCode::FAILURE
            }
        }
    }

    /// Waits for the turn of the call, runs the compiler and gives its exit code. The turn ends when this returns.
    fn compile_in_turn(&self, package: &str, call: &[OsString]) -> Result<ExitCode, String> {
        let (compiler, args) = call.split_first().ok_or("no compiler was named")?;
        let turn = turn_of(package, args).filter(|_| std::env::var_os(HELD_ENV).is_none());
        let jobs = std::env::var("CARGO_MAKEFLAGS").ok().and_then(|flags| Jobserver::named(&flags));
        let held = turn.map(|turn| self.take(turn, jobs.as_ref())).transpose()?;
        let mut command = Command::new(compiler);
        command.args(args);
        if held.is_some() {
            command.env(HELD_ENV, "1");
        }
        let status = command.status().map_err(|e| format!("starting {}: {e}", compiler.to_string_lossy()))?;
        drop(held);
        match status.code().map(u8::try_from) {
            Some(Ok(code)) => Ok(ExitCode::from(code)),
            _ => Err(format!("the compiler was ended: {status}")),
        }
    }

    /// Takes the lock for `turn`, waiting as long as it takes. It is held as long as the file is open. A wait is passed without a job
    /// token: this one's goes to `jobs` first, and one is taken back when the turn has come.
    fn take(&self, turn: Turn, jobs: Option<&Jobserver>) -> Result<File, String> {
        let path = self.lock_path();
        let report = |e: std::io::Error| format!("the lock {}: {e}", path.display());
        let file = OpenOptions::new().create(true).truncate(false).write(true).open(&path).map_err(report)?;
        let at_once = match turn {
            Turn::Alone => file.try_lock(),
            Turn::Together => file.try_lock_shared(),
        };
        match at_once {
            Ok(()) => return Ok(file),
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(e)) => return Err(report(e)),
        }
        let given = jobs.filter(|jobs| jobs.give().is_ok());
        match turn {
            Turn::Alone => file.lock(),
            Turn::Together => file.lock_shared(),
        }
        .map_err(report)?;
        if let Some(jobs) = given {
            jobs.take().map_err(|e| format!("taking a job token back: {e}"))?;
        }
        Ok(file)
    }
}
