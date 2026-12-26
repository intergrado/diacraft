//! Where the window listens for later starts: the loopback on Windows, a socket of the person's own on Linux, and nowhere else.

use std::net::{Ipv4Addr, TcpListener};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, PermissionsExt};
#[cfg(unix)]
use std::os::unix::net::UnixListener;
#[cfg(unix)]
use std::path::Path;

use super::Transport;
use super::endpoint::At;
use super::stream::Stream;

/// The name of a window's socket: this, the number of its process, and [`SOCKET_END`].
#[cfg(unix)]
const SOCKET: &str = "instance-";

/// The end of the name.
#[cfg(unix)]
const SOCKET_END: &str = ".sock";

/// What the window listens on. Dropped, it is closed.
pub(super) enum Listener {
    Tcp(TcpListener),
    #[cfg(unix)]
    Unix(UnixListener),
}

impl Listener {
    /// Begins to listen. → the listener, and where it is reached.
    pub(super) fn bind(transport: &Transport) -> Result<(Listener, At), String> {
        match transport {
            Transport::Loopback => {
                let words = |e: std::io::Error| format!("the loopback cannot be listened on: {e}");
                // Port 0: the system picks a free one.
                let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(words)?;
                let port = listener.local_addr().map_err(words)?.port();
                Ok((Listener::Tcp(listener), At::Port(port)))
            }
            #[cfg(unix)]
            Transport::Socket(folder) => {
                let words = |e: std::io::Error| format!("no socket can be made in {}: {e}", folder.display());
                make_private(folder).map_err(words)?;
                // The process's own name: a window that ends never takes away the socket of the next one.
                let path = folder.join(format!("{SOCKET}{}{SOCKET_END}", std::process::id()));
                // What an earlier process of this number left. The common case is that there is nothing.
                let _ = std::fs::remove_file(&path);
                let listener = UnixListener::bind(&path).map_err(words)?;
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).map_err(words)?;
                Ok((Listener::Unix(listener), At::Socket(path)))
            }
        }
    }

    /// Waits for the next start.
    pub(super) fn accept(&self) -> std::io::Result<Stream> {
        match self {
            Listener::Tcp(tcp) => tcp.accept().map(|(stream, _)| Stream::Tcp(stream)),
            #[cfg(unix)]
            Listener::Unix(unix) => unix.accept().map(|(stream, _)| Stream::Unix(stream)),
        }
    }
}

/// Makes `folder` the person's alone. One that is somebody else's, or a link, is refused.
#[cfg(unix)]
fn make_private(folder: &Path) -> std::io::Result<()> {
    match std::fs::DirBuilder::new().mode(0o700).create(folder) {
        Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => return Err(e),
        _ => {}
    }
    if !std::fs::symlink_metadata(folder)?.is_dir() {
        return Err(std::io::Error::new(std::io::ErrorKind::NotADirectory, "it is not a folder"));
    }
    // Only the owner of a folder may change its mode, so a folder of another person ends here.
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700))
}

/// Whether `path` is a socket that a window made ([`Listener::bind`]): what a file says is one is not taken away on its word.
#[cfg(unix)]
pub(super) fn names_a_socket(path: &Path) -> bool {
    let named = path.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with(SOCKET) && name.ends_with(SOCKET_END));
    named && std::fs::symlink_metadata(path).is_ok_and(|found| found.file_type().is_socket())
}
