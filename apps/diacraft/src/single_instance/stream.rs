//! One connection between two starts, on either transport.

use std::io::{BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use diacraft_container::line_read::{Next, read_line};

use super::deadline::Deadline;
use super::endpoint::At;

/// One connection between two starts.
pub(super) enum Stream {
    Tcp(TcpStream),
    #[cfg(unix)]
    Unix(UnixStream),
}

impl Stream {
    /// Connects to the window that listens at `at`. `left` bounds the loopback's wait; a socket answers at once.
    pub(super) fn connect(at: &At, left: Duration) -> std::io::Result<Stream> {
        match at {
            // A wait of zero is refused by the standard library, in words.
            At::Port(port) => TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, *port)), left).map(Stream::Tcp),
            #[cfg(unix)]
            At::Socket(path) => UnixStream::connect(path).map(Stream::Unix),
        }
    }

    /// Reads one whole line of at most `most` bytes, without its end, if it comes before `until`.
    pub(super) fn read_line(&self, until: Instant, most: usize) -> Option<Vec<u8>> {
        let mut line = Vec::new();
        match read_line(&mut BufReader::new(Deadline { stream: self, until }), &mut line, most) {
            Ok(Next::Line { ended: true }) => Some(line),
            _ => None,
        }
    }

    /// Writes `line` and its end before `until`.
    pub(super) fn write_line(&self, line: &[u8], until: Instant) -> std::io::Result<()> {
        let mut out = Deadline { stream: self, until };
        out.write_all(line)?;
        out.write_all(b"\n")
    }

    /// One read that waits for `left` at most.
    pub(super) fn read_within(&self, buf: &mut [u8], left: Duration) -> std::io::Result<usize> {
        match self {
            Stream::Tcp(tcp) => {
                tcp.set_read_timeout(Some(left))?;
                let mut tcp = tcp;
                tcp.read(buf)
            }
            #[cfg(unix)]
            Stream::Unix(unix) => {
                unix.set_read_timeout(Some(left))?;
                let mut unix = unix;
                unix.read(buf)
            }
        }
    }

    /// One write that waits for `left` at most.
    pub(super) fn write_within(&self, buf: &[u8], left: Duration) -> std::io::Result<usize> {
        match self {
            Stream::Tcp(tcp) => {
                tcp.set_write_timeout(Some(left))?;
                let mut tcp = tcp;
                tcp.write(buf)
            }
            #[cfg(unix)]
            Stream::Unix(unix) => {
                unix.set_write_timeout(Some(left))?;
                let mut unix = unix;
                unix.write(buf)
            }
        }
    }
}
