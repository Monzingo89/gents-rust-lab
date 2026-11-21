//! Owned child process groups and parent-death cleanup for macOS SDK runners.
//! The launching runner still supplies the sandbox, resource limits and PGID.
use anyhow::{ensure, Result};

// A separate trusted watchdog owns only a pipe and the child PGID. EOF on
// server termination/cancellation kills that group even when Rust Drop
// cannot run. The child has already entered its new session before fork.
pub(crate) struct Watchdog {
    write: i32,
    pid: i32,
}
impl Watchdog {
    pub(crate) fn new(group: i32) -> Result<Self> {
        let mut fds = [-1; 2];
        // SAFETY: pipe/fcntl/fork; the child branch uses only async-signal-safe libc.
        unsafe {
            ensure!(libc::pipe(fds.as_mut_ptr()) == 0, "watchdog pipe failed");
            for fd in fds {
                if libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) != 0 {
                    libc::close(fds[0]);
                    libc::close(fds[1]);
                    anyhow::bail!("watchdog close-on-exec failed");
                }
            }
            let descriptor_ceiling = libc::getdtablesize();
            let pid = libc::fork();
            if pid < 0 {
                libc::close(fds[0]);
                libc::close(fds[1]);
                anyhow::bail!("watchdog fork failed");
            }
            if pid == 0 {
                libc::close(fds[1]);
                // Close inherited DB, transport and output descriptors. Retain
                // only the pipe read endpoint; never keep the MCP session alive.
                for fd in 0..descriptor_ceiling {
                    if fd != fds[0] {
                        libc::close(fd);
                    }
                }
                let mut byte = 0u8;
                loop {
                    let n = libc::read(fds[0], (&mut byte as *mut u8).cast(), 1);
                    if n >= 0 {
                        break;
                    }
                    if *libc::__error() != libc::EINTR {
                        break;
                    }
                }
                libc::kill(-group, libc::SIGKILL);
                libc::_exit(0);
            }
            libc::close(fds[0]);
            Ok(Self { write: fds[1], pid })
        }
    }
}
impl Drop for Watchdog {
    fn drop(&mut self) {
        unsafe {
            libc::close(self.write);
            libc::waitpid(self.pid, std::ptr::null_mut(), 0);
        }
    }
}
pub(crate) struct Process(pub(crate) std::process::Child);
impl Drop for Process {
    fn drop(&mut self) {
        unsafe {
            libc::kill(-(self.0.id() as i32), libc::SIGKILL);
        }
        let _ = self.0.wait();
    }
}
