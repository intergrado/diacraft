//! The file that says where the window that runs is reached, and with which token.

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;

use serde_json::{Value, json};

#[cfg(unix)]
use super::listener;
use super::token;

/// The file in the settings folder, beside the lock.
const FILE: &str = "instance.json";

/// The most bytes read of it.
const MOST_BYTES: u64 = 16 * 1024;

/// Where the window that runs is reached, by whom, and on which screen it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Endpoint {
    pub(super) at: At,
    pub(super) token: String,
    /// The screen of the window: a file opened on another one would open where the person does not see it.
    pub(super) screen: String,
}

/// What a start connects to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum At {
    /// A port of the loopback.
    Port(u16),
    /// A socket of the person's runtime folder.
    #[cfg(unix)]
    Socket(PathBuf),
}

impl Endpoint {
    /// Writes the file in `folder`, whole or not at all. On Unix it is the person's alone: who reads the token could have this window open any file. On Windows it has the rights of the
    /// person's settings folder.
    pub(super) fn write(&self, folder: &Path) -> Result<(), String> {
        let (path, making) = (folder.join(FILE), folder.join(format!("{FILE}.{}.new", std::process::id())));
        let (key, at) = match &self.at {
            At::Port(port) => ("port", json!(port)),
            #[cfg(unix)]
            At::Socket(socket) => ("socket", json!(socket.to_str().ok_or("the socket's place is not valid Unicode")?)),
        };
        let text = json!({key: at, "token": self.token, "screen": self.screen}).to_string();
        // One that a crash left could be open to others: the mode counts only for a file that is made.
        let _ = std::fs::remove_file(&making);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);
        let written = options.open(&making).and_then(|mut file| file.write_all(text.as_bytes())).and_then(|()| std::fs::rename(&making, &path));
        written.map_err(|e| {
            // Half made, it is of no use to anyone.
            let _ = std::fs::remove_file(&making);
            format!("{} cannot be written: {e}", path.display())
        })
    }

    /// What the file in `folder` says, if it is there and is one of DiaCraft's.
    pub(super) fn read(folder: &Path) -> Option<Endpoint> {
        let mut bytes = Vec::new();
        File::open(folder.join(FILE)).ok()?.take(MOST_BYTES).read_to_end(&mut bytes).ok()?;
        let said: Value = serde_json::from_slice(&bytes).ok()?;
        let text = |key: &str| said.get(key).and_then(Value::as_str);
        let token = text("token").filter(|token| token::is_one(token))?.to_owned();
        let screen = text("screen")?.to_owned();
        #[cfg(unix)]
        if let Some(socket) = text("socket") {
            return Some(Endpoint { at: At::Socket(PathBuf::from(socket)), token, screen });
        }
        let port = u16::try_from(said.get("port")?.as_u64()?).ok()?;
        Some(Endpoint { at: At::Port(port), token, screen })
    }

    /// Takes away the file in `folder` and the socket it names. Only the holder of the lock calls it.
    pub(super) fn clear(folder: &Path) {
        #[cfg(unix)]
        if let Some(Endpoint { at: At::Socket(socket), .. }) = Endpoint::read(folder)
            && listener::names_a_socket(&socket)
        {
            // One that cannot be removed is in nobody's way: the next window has a name of its own.
            let _ = std::fs::remove_file(socket);
        }
        // The next window writes over it.
        let _ = std::fs::remove_file(folder.join(FILE));
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft/src/single_instance/endpoint/tests.rs"]
mod tests;
