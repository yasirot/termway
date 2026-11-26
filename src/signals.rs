//! Self-pipe signal delivery so signals can be handled in the poll loop.

use rustix::fd::{AsRawFd, OwnedFd};
use rustix::pipe::{pipe_with, PipeFlags};
use std::io;
use std::sync::atomic::{AtomicI32, Ordering};

static WRITE_FD: AtomicI32 = AtomicI32::new(-1);

extern "C" fn on_signal(sig: libc::c_int) {
    notify(WRITE_FD.load(Ordering::Relaxed), sig);
}

/// Writes the signal number to `fd`, leaving `errno` as the interrupted code had it:
/// a failed write here (full pipe) must not change the outcome of a call it interrupted.
fn notify(fd: libc::c_int, sig: libc::c_int) {
    if fd < 0 {
        return;
    }
    // SAFETY: __errno_location returns this thread's errno; reading and writing it and
    // write(2) are async-signal-safe. A full pipe just drops the byte.
    unsafe {
        let errno = libc::__errno_location();
        let saved = *errno;
        let b = sig as u8;
        libc::write(fd, &b as *const u8 as *const libc::c_void, 1);
        *errno = saved;
    }
}

pub struct SignalPipe {
    read: OwnedFd,
    _write: OwnedFd,
}

pub const HANDLED: [libc::c_int; 5] = [libc::SIGWINCH, libc::SIGINT, libc::SIGTERM, libc::SIGHUP, libc::SIGQUIT];

impl SignalPipe {
    pub fn install() -> io::Result<Self> {
        let (read, write) = pipe_with(PipeFlags::CLOEXEC | PipeFlags::NONBLOCK)?;
        WRITE_FD.store(write.as_raw_fd(), Ordering::Relaxed);
        for sig in HANDLED {
            // SAFETY: installing a handler that only calls write(2).
            unsafe {
                let mut sa: libc::sigaction = std::mem::zeroed();
                sa.sa_sigaction = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
                sa.sa_flags = libc::SA_RESTART;
                libc::sigemptyset(&mut sa.sa_mask);
                if libc::sigaction(sig, &sa, std::ptr::null_mut()) != 0 {
                    return Err(io::Error::last_os_error());
                }
            }
        }
        Ok(Self { read, _write: write })
    }

    pub fn fd(&self) -> &OwnedFd {
        &self.read
    }

    /// Signals received since the last call.
    pub fn drain(&self) -> Vec<libc::c_int> {
        let mut buf = [0u8; 64];
        let mut out = Vec::new();
        while let Ok(n) = rustix::io::read(&self.read, &mut buf) {
            if n == 0 {
                break;
            }
            out.extend(buf[..n].iter().map(|&b| b as libc::c_int));
        }
        out
    }
}

impl Drop for SignalPipe {
    fn drop(&mut self) {
        WRITE_FD.store(-1, Ordering::Relaxed);
        for sig in HANDLED {
            // SAFETY: restoring default dispositions.
            unsafe { libc::signal(sig, libc::SIG_DFL) };
        }
    }
}

pub fn name(sig: libc::c_int) -> &'static str {
    match sig {
        libc::SIGWINCH => "SIGWINCH",
        libc::SIGINT => "SIGINT",
        libc::SIGTERM => "SIGTERM",
        libc::SIGHUP => "SIGHUP",
        libc::SIGQUIT => "SIGQUIT",
        _ => "signal",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notify_keeps_errno_even_when_the_pipe_is_full() {
        let (read, write) = pipe_with(PipeFlags::CLOEXEC | PipeFlags::NONBLOCK).unwrap();
        let fd = write.as_raw_fd();
        // Fill the pipe so the next write fails with EAGAIN.
        while rustix::io::write(&write, &[0u8; 4096]).is_ok() {}
        // SAFETY: this thread's errno.
        unsafe { *libc::__errno_location() = libc::EINTR };
        notify(fd, libc::SIGWINCH);
        // SAFETY: as above.
        assert_eq!(unsafe { *libc::__errno_location() }, libc::EINTR);
        drop(read);
    }

    #[test]
    fn notify_delivers_the_signal_number() {
        let (read, write) = pipe_with(PipeFlags::CLOEXEC | PipeFlags::NONBLOCK).unwrap();
        notify(write.as_raw_fd(), libc::SIGINT);
        let mut buf = [0u8; 4];
        assert_eq!(rustix::io::read(&read, &mut buf).unwrap(), 1);
        assert_eq!(buf[0] as libc::c_int, libc::SIGINT);
    }
}
