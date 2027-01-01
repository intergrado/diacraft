//! How a system's starts reach the window that runs.

#[cfg(unix)]
use std::path::PathBuf;

use super::Surroundings;

/// The folder of DiaCraft in the person's runtime folder.
#[cfg(unix)]
const FOLDER: &str = "diacraft";

/// How the window listens for later starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Transport {
    /// A port of this computer that the system picks (Windows). Every program on the computer reaches it, so only the token lets one through.
    Loopback,
    /// A socket in this folder, which is the person's alone (Linux).
    #[cfg(unix)]
    Socket(PathBuf),
}

impl Transport {
    /// A socket in `XDG_RUNTIME_DIR`. Without that folder there is no place that is the person's alone, and no start hands anything over.
    #[cfg(unix)]
    pub(super) fn of_system(around: &Surroundings<'_>) -> Result<Transport, String> {
        let runtime = (around.env)("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|dir| dir.is_absolute());
        runtime.map(|dir| Transport::Socket(dir.join(FOLDER))).ok_or_else(|| "XDG_RUNTIME_DIR names no folder".to_owned())
    }

    /// The loopback.
    #[cfg(not(unix))]
    pub(super) fn of_system(_: &Surroundings<'_>) -> Result<Transport, String> {
        Ok(Transport::Loopback)
    }
}
